/// If subtitles.auto_download_on_import is enabled, spawn a background subtitle search.
fn maybe_trigger_subtitle_search(app: &AppUseCase, title_id: &str, media_file_id: &str) {
    let app = app.clone();
    let title_id = title_id.to_string();
    let media_file_id = media_file_id.to_string();
    app.restore_coordinator().clone().spawn_task(async move {
        let auto = app
            .subtitle_settings()
            .await
            .ok()
            .map_or_default(|settings| settings.auto_download_on_import);
        if auto {
            crate::spawn_subtitle_search_for_file(
                app,
                title_id,
                media_file_id,
                crate::SubtitleFileSearchTrigger::Import,
            );
        }
    });
}

/// Which sidecar one landed video file gets.
///
/// One enum rather than one write block per import path: every site that lands
/// a media file goes through the same gate, the same renderers and the same
/// never-overwrite write, so the behaviour cannot drift between the automatic,
/// wanted, and manual paths the way five copies of it did.
pub(crate) enum ImportedSidecar<'a> {
    /// A video file carrying one or more episodes of a series.
    Episodes(&'a [scryer_domain::Episode]),
    /// A movie file in a movie library.
    Movie,
    /// A movie that belongs to a series, landed as a season 0 special.
    SeriesMovie {
        movie: &'a scryer_domain::MovieEntity,
        season_episode: &'a str,
        after_season: Option<i32>,
    },
}

/// Write the `.nfo` sidecar for one imported video file.
///
/// Gated by the facet setting with the library's override applied; `enabled`
/// carries that answer when the caller already resolved it for the run, so a
/// season pack resolves it once rather than once per file. An existing sidecar
/// is never replaced, and nothing here can fail the import.
pub(crate) async fn write_imported_media_nfo(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    dest_path: &Path,
    media_file_id: Option<&str>,
    sidecar: ImportedSidecar<'_>,
    enabled: Option<bool>,
) {
    let enabled = match enabled {
        Some(enabled) => enabled,
        None => match app
            .resolve_nfo_write_on_import(Some(&title.library_id), &title.facet)
            .await
        {
            Ok(enabled) => enabled,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    title_id = %title.id,
                    "failed to resolve the NFO sidecar setting; no sidecar written"
                );
                return;
            }
        },
    };
    if !enabled {
        return;
    }

    let nfo_path = dest_path.with_extension("nfo");
    // Nothing below is worth doing for a sidecar that will not be written, and
    // the check is a single stat against several repository reads.
    if Disk::process().follow(&nfo_path).await.exists() == Some(true) {
        tracing::debug!(
            path = %nfo_path.display(),
            "NFO sidecar already exists; leaving it as it is"
        );
        return;
    }

    let ratings = app
        .services
        .catalog
        .titles
        .get_title_ratings(&title.id)
        .await
        .unwrap_or_default();
    // Credits ship dark, so an empty list is the normal answer and the
    // renderers omit the actor/director elements entirely.
    let credits = app
        .services
        .catalog
        .titles
        .get_title_credits(&title.id)
        .await
        .unwrap_or_default();
    let media_file = match media_file_id {
        Some(media_file_id) => app
            .services
            .library
            .media_files
            .get_media_file_by_id(media_file_id)
            .await
            .ok()
            .flatten(),
        None => None,
    };

    let context = crate::nfo::NfoContext {
        ratings: &ratings.external_ratings,
        credits: &credits,
        media_file: media_file.as_ref(),
        date_added: Some(Utc::now()),
    };
    let content = match sidecar {
        ImportedSidecar::Episodes(episodes) => {
            crate::nfo::render_episodes_nfo(title, episodes, &context)
        }
        ImportedSidecar::Movie => crate::nfo::render_movie_nfo(title, &context),
        ImportedSidecar::SeriesMovie {
            movie,
            season_episode,
            after_season,
        } => crate::nfo::render_series_movie_episode_nfo(
            movie,
            season_episode,
            after_season,
            Some(title.name.as_str()),
            &context,
        ),
    };

    crate::nfo::write_nfo_if_absent(&nfo_path, &content).await;
}

fn completed_download_identity(completed: &CompletedDownload) -> ClientJobLocator {
    ClientJobLocator::new(
        Some(completed.client_id.as_str()),
        &completed.client_type,
        &completed.download_client_item_id,
    )
}
fn additional_import_dest_path(
    canonical_dest_path: &Path,
    parsed: &ParsedReleaseMetadata,
) -> PathBuf {
    let parent = canonical_dest_path
        .parent()
        .unwrap_or_else(|| Path::new("."));
    let stem = canonical_dest_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("additional");
    let extension = canonical_dest_path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("mkv");
    let raw_label = parsed
        .edition
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(parsed.raw_title.as_str());
    let sanitized_label = sanitize_filesystem_component(raw_label)
        .trim()
        .chars()
        .take(48)
        .collect::<String>();
    let label = if sanitized_label.is_empty() {
        "additional".to_string()
    } else {
        sanitized_label
    };
    let hash = blake3::hash(parsed.raw_title.as_bytes()).to_hex();
    let hash = &hash.as_str()[..8];
    let base_name = sanitize_filesystem_component(&format!("{stem} - {label} {hash}.{extension}"));
    let mut candidate = parent.join(&base_name);
    if Disk::process().follow_blocking(&candidate).exists() != Some(true) {
        return candidate;
    }

    for suffix in 2..=999 {
        let name = sanitize_filesystem_component(&format!(
            "{stem} - {label} {hash} ({suffix}).{extension}"
        ));
        candidate = parent.join(name);
        if Disk::process().follow_blocking(&candidate).exists() != Some(true) {
            return candidate;
        }
    }

    parent.join(sanitize_filesystem_component(&format!(
        "{stem} - {label} {hash} {}.{extension}",
        Id::new().0
    )))
}
const SCRYER_TITLE_ID_PARAM: &str = "*scryer_title_id";
const SCRYER_FACET_PARAM: &str = "*scryer_facet";
const SCRYER_COLLECTION_ID_PARAM: &str = "*scryer_collection_id";
const SCRYER_SERIES_MOVIE_LINK_ID_PARAM: &str = "*scryer_series_movie_link_id";

/// The pure "stamp" step of provenance resolution: a completed download whose
/// live submission is a Scryer grab carries that grab's identity parameters
/// (authoritative over whatever the client echoed) and its persisted indexer
/// release title as `release_name`. A submission recorded without a release
/// title must not blank a real client-reported name; the completed download
/// keeps it.
fn stamp_scryer_submission_origin(
    completed: &CompletedDownload,
    submission: &DownloadSubmission,
) -> CompletedDownload {
    let mut resolved = completed.clone();
    resolved.parameters = authoritative_scryer_origin_parameters(&completed.parameters, submission);
    resolved.release_name =
        submission_source_title(submission).or_else(|| completed_observed_release_name(completed));
    resolved
}

fn authoritative_scryer_origin_parameters(
    parameters: &[(String, String)],
    submission: &DownloadSubmission,
) -> Vec<(String, String)> {
    let mut resolved = parameters
        .iter()
        .filter(|(key, _)| {
            !matches!(
                key.as_str(),
                SCRYER_TITLE_ID_PARAM
                    | SCRYER_FACET_PARAM
                    | SCRYER_COLLECTION_ID_PARAM
                    | SCRYER_SERIES_MOVIE_LINK_ID_PARAM
            )
        })
        .cloned()
        .collect::<Vec<_>>();

    if !submission.title_id.trim().is_empty() {
        resolved.push((
            SCRYER_TITLE_ID_PARAM.to_string(),
            submission.title_id.clone(),
        ));
    }
    if !submission.facet.trim().is_empty() {
        resolved.push((SCRYER_FACET_PARAM.to_string(), submission.facet.clone()));
    }
    match &submission.scope {
        SubmissionScope::Collection { collection_id } => {
            resolved.push((
                SCRYER_COLLECTION_ID_PARAM.to_string(),
                collection_id.clone(),
            ));
        }
        SubmissionScope::SeriesMovie {
            series_movie_link_id,
        } => {
            resolved.push((
                SCRYER_SERIES_MOVIE_LINK_ID_PARAM.to_string(),
                series_movie_link_id.clone(),
            ));
        }
        SubmissionScope::Episode { .. }
        | SubmissionScope::EpisodeSet { .. }
        | SubmissionScope::Title
        | SubmissionScope::Orphan => {}
    }
    resolved
}
async fn terminal_download_item_is_still_visible(
    app: &AppUseCase,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    is_history: bool,
) -> bool {
    let locator =
        crate::ClientJobLocator::new(Some(client_id), client_type, download_client_item_id);
    let lookup = app
        .services
        .integrations
        .download_client
        .observe_download(&locator, 0)
        .await;

    match lookup {
        Ok(crate::DownloadClientObservation::Absent) => false,
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(
                error = %error,
                client_id,
                client_type,
                download_client_item_id,
                is_history,
                "failed to confirm download item visibility after delete error"
            );
            true
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TerminalDownloadCleanupOutcome {
    NotConfigured,
    Removed,
    AlreadyGone,
    RetryableFailure,
    /// The torrent is imported but has not discharged its seeding obligation.
    /// The tracked download stays visible in `ImportedSeeding` and re-enters
    /// the gate on the next poll.
    HeldForSeeding,
    /// The seeding obligation is discharged but the profile (or the client's
    /// own nature, as with `torrent-blackhole`) says the entry stays. Nothing
    /// further to reconcile.
    SeedingEntryKept,
    /// The profile's post-import tracking is `HandOff`: the download settles
    /// with the client entry untouched and Scryer stops managing the torrent.
    /// Kept distinct from `SeedingEntryKept` so logs, tests and the history
    /// event can tell "the goal was met and the profile keeps the entry" from
    /// "the operator opted out of management".
    HandedOff,
    /// A torrent that stalled before it finished stays in the client with its
    /// data, because its profile never removes or the client reports it as
    /// private. Nothing further to reconcile.
    StalledEntryKept,
}
/// What the gate actually did with a client entry it released.
///
/// Distinct from `SeedGoalMetAction`, which is the profile's *intent*: a
/// `StopSeeding` profile on a client that cannot pause degrades to `Kept`, and
/// the history has to say what happened, not what was wanted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SeedingReleaseAction {
    Removed,
    Paused,
    Kept,
    /// The entry was already gone from the client when the gate looked.
    Vanished,
    /// The entry was left exactly as it is and Scryer stopped managing the
    /// torrent, per the profile's post-import tracking.
    HandedOff,
}

impl SeedingReleaseAction {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Removed => "removed",
            Self::Paused => "paused",
            Self::Kept => "kept",
            Self::Vanished => "vanished",
            Self::HandedOff => "handed_off",
        }
    }
}

/// The seeding gate's verdict for one terminal cleanup, carried back for the
/// seeding history events. Absent when the gate never ran (usenet, or removal
/// disabled), in which case no seeding history is recorded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SeedingGateReport {
    /// The gate's reason constant, verbatim — the same string the queue
    /// projection derives its badge from.
    pub reason: &'static str,
    /// What happened to the entry; `None` while it is still held.
    pub action: Option<SeedingReleaseAction>,
    /// Observed at the moment of the decision, when the client reports it.
    pub seed_ratio: Option<f64>,
    pub seed_time_seconds: Option<i64>,
}

/// A terminal cleanup's outcome plus, when the seeding gate ran, its verdict.
///
/// Compares equal to a bare `TerminalDownloadCleanupOutcome` so every existing
/// call site and assertion reads as before while the seeding detail rides
/// along for the history events.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TerminalDownloadCleanup {
    pub outcome: TerminalDownloadCleanupOutcome,
    pub seeding: Option<SeedingGateReport>,
    /// What the host deletion found. `None` when no payload removal was
    /// requested, or the client reported no payload location to inspect.
    pub payload: Option<HostPayloadDisposition>,
    /// Whether this cleanup removed the payload along with the entry.
    pub payload_requested: bool,
    /// Whether the client was asked to delete its own files, and its answer.
    pub client_payload: ClientPayloadDeletion,
    /// The client refused the delete because it is still finishing an
    /// earlier delete of the same entry. Only meaningful with
    /// `RetryableFailure`.
    pub client_delete_in_progress: bool,
}

impl TerminalDownloadCleanup {
    fn bare(outcome: TerminalDownloadCleanupOutcome) -> Self {
        Self {
            outcome,
            seeding: None,
            payload: None,
            payload_requested: false,
            client_payload: ClientPayloadDeletion::NotRequested,
            client_delete_in_progress: false,
        }
    }

    fn gated(outcome: TerminalDownloadCleanupOutcome, seeding: SeedingGateReport) -> Self {
        Self {
            seeding: Some(seeding),
            ..Self::bare(outcome)
        }
    }

    /// The settled outcome of a cleanup that removed the client entry.
    fn removed_settlement(&self) -> CleanupSettlement {
        if !self.payload_requested {
            return CleanupSettlement::EntryRemoved;
        }
        match (self.payload, self.client_payload) {
            (Some(HostPayloadDisposition::Removed), _) => CleanupSettlement::PayloadAndEntryRemoved,
            (Some(HostPayloadDisposition::PartiallyRetained), _) => {
                CleanupSettlement::EntryRemovedPayloadPartiallyRetained
            }
            (_, ClientPayloadDeletion::Requested) => {
                CleanupSettlement::EntryAndPayloadRemovedByClient
            }
            _ => CleanupSettlement::EntryRemovedPayloadUnverified,
        }
    }
}

/// Whether terminal cleanup asked the client to delete its own files. The
/// strings are stored on the cleanup row's payload checkpoint: never rename
/// one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClientPayloadDeletion {
    /// The client was asked for the entry only.
    NotRequested,
    /// The client was asked to delete its files with the entry.
    Requested,
}

impl ClientPayloadDeletion {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::NotRequested => "not_requested",
            Self::Requested => "requested",
        }
    }
}

/// How a durable terminal cleanup attempt ended, as stored on its cleanup
/// row. The stored strings are the row format: never rename one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CleanupSettlement {
    PolicyRetained,
    HandedOff,
    SeedingEntryKept,
    SeedingHold,
    /// The host deletion verified the payload gone, and the entry was removed.
    PayloadAndEntryRemoved,
    /// Only the entry was removed; no payload removal was requested.
    EntryRemoved,
    /// The client was asked to delete its files and removed the entry; the
    /// host deletion had nothing it could verify.
    EntryAndPayloadRemovedByClient,
    EntryRemovedPayloadPartiallyRetained,
    EntryRemovedPayloadUnverified,
    EntryAbsent,
    PayloadRemovedEntryAbsent,
    NativeRemovalRecovered,
    EntryAbsentPayloadUnverified,
    ClientRemoved,
    ClientUnresolved,
    CleanupAbandoned,
    CleanupDeferred,
    CleanupFailed,
    ObservationUnknown,
    /// The client is still finishing an earlier delete of the entry; the
    /// next attempt only looks again, after a long wait.
    ClientDeleteInProgress,
    /// Written by the store when a hold on the download deferred the claim
    /// itself; never chosen here.
    ClaimDeferred,
    /// A torrent that stalled before it finished was left in the client.
    StalledEntryKept,
}

impl CleanupSettlement {
    pub(crate) const ALL: [Self; 22] = [
        Self::PolicyRetained,
        Self::HandedOff,
        Self::SeedingEntryKept,
        Self::SeedingHold,
        Self::PayloadAndEntryRemoved,
        Self::EntryRemoved,
        Self::EntryAndPayloadRemovedByClient,
        Self::EntryRemovedPayloadPartiallyRetained,
        Self::EntryRemovedPayloadUnverified,
        Self::EntryAbsent,
        Self::PayloadRemovedEntryAbsent,
        Self::NativeRemovalRecovered,
        Self::EntryAbsentPayloadUnverified,
        Self::ClientRemoved,
        Self::ClientUnresolved,
        Self::CleanupAbandoned,
        Self::CleanupDeferred,
        Self::CleanupFailed,
        Self::ObservationUnknown,
        Self::ClientDeleteInProgress,
        Self::ClaimDeferred,
        Self::StalledEntryKept,
    ];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::PolicyRetained => "policy_retained",
            Self::HandedOff => "handed_off",
            Self::SeedingEntryKept => "seeding_entry_kept",
            Self::SeedingHold => "seeding_hold",
            Self::PayloadAndEntryRemoved => "payload_and_entry_removed",
            Self::EntryRemoved => "entry_removed",
            Self::EntryAndPayloadRemovedByClient => "entry_and_payload_removed_by_client",
            Self::EntryRemovedPayloadPartiallyRetained => {
                "entry_removed_payload_partially_retained"
            }
            Self::EntryRemovedPayloadUnverified => "entry_removed_payload_unverified",
            Self::EntryAbsent => "entry_absent",
            Self::PayloadRemovedEntryAbsent => "payload_removed_entry_absent",
            Self::NativeRemovalRecovered => "native_removal_recovered",
            Self::EntryAbsentPayloadUnverified => "entry_absent_payload_unverified",
            Self::ClientRemoved => "client_removed",
            Self::ClientUnresolved => "client_unresolved",
            Self::CleanupAbandoned => "cleanup_abandoned",
            Self::CleanupDeferred => "cleanup_deferred",
            Self::CleanupFailed => "cleanup_failed",
            Self::ObservationUnknown => "observation_unknown",
            Self::ClientDeleteInProgress => "client_delete_in_progress",
            Self::ClaimDeferred => "claim_deferred",
            Self::StalledEntryKept => "stalled_entry_kept",
        }
    }

    /// Reads a stored outcome, including rows written before this enum.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|settlement| settlement.as_str() == value)
    }

    /// The cleanup outcome a settled row reports to the reconcile tick.
    fn settled_outcome(self) -> TerminalDownloadCleanupOutcome {
        match self {
            Self::PolicyRetained => TerminalDownloadCleanupOutcome::NotConfigured,
            Self::HandedOff => TerminalDownloadCleanupOutcome::HandedOff,
            Self::SeedingEntryKept => TerminalDownloadCleanupOutcome::SeedingEntryKept,
            Self::StalledEntryKept => TerminalDownloadCleanupOutcome::StalledEntryKept,
            Self::PayloadAndEntryRemoved
            | Self::EntryRemoved
            | Self::EntryAndPayloadRemovedByClient
            | Self::EntryRemovedPayloadPartiallyRetained
            | Self::EntryRemovedPayloadUnverified => TerminalDownloadCleanupOutcome::Removed,
            Self::EntryAbsent
            | Self::PayloadRemovedEntryAbsent
            | Self::NativeRemovalRecovered
            | Self::EntryAbsentPayloadUnverified => TerminalDownloadCleanupOutcome::AlreadyGone,
            // Nothing left for Scryer to do: the client is gone, the row
            // could never be attributed, or the operator must finish by
            // hand. The scope is released either way.
            Self::ClientRemoved | Self::ClientUnresolved | Self::CleanupAbandoned => {
                TerminalDownloadCleanupOutcome::NotConfigured
            }
            Self::SeedingHold
            | Self::CleanupDeferred
            | Self::CleanupFailed
            | Self::ObservationUnknown
            | Self::ClientDeleteInProgress
            | Self::ClaimDeferred => TerminalDownloadCleanupOutcome::RetryableFailure,
        }
    }

    /// Whether the entry is gone with payload Scryer could not account for.
    fn leaves_payload_for_operator(self) -> bool {
        matches!(
            self,
            Self::EntryRemovedPayloadPartiallyRetained | Self::EntryRemovedPayloadUnverified
        )
    }
}

impl PartialEq<TerminalDownloadCleanupOutcome> for TerminalDownloadCleanup {
    fn eq(&self, other: &TerminalDownloadCleanupOutcome) -> bool {
        self.outcome == *other
    }
}

pub(crate) fn terminal_download_cleanup_is_complete(
    outcome: TerminalDownloadCleanupOutcome,
) -> bool {
    matches!(
        outcome,
        TerminalDownloadCleanupOutcome::NotConfigured
            | TerminalDownloadCleanupOutcome::Removed
            | TerminalDownloadCleanupOutcome::AlreadyGone
            | TerminalDownloadCleanupOutcome::SeedingEntryKept
            | TerminalDownloadCleanupOutcome::StalledEntryKept
            | TerminalDownloadCleanupOutcome::HandedOff
    )
}

/// Of the complete outcomes, the ones that deliberately leave the client entry
/// where it is.
///
/// `Removed` and `AlreadyGone` say the entry is gone, so nothing more will ever
/// be heard about it. The rest say Scryer finished with the download and left
/// the client holding it — the operator removing it later is the only thing
/// that ends its binding, and only a row still in the tracker can notice that.
pub(crate) fn terminal_download_cleanup_leaves_entry_in_client(
    outcome: TerminalDownloadCleanupOutcome,
) -> bool {
    matches!(
        outcome,
        TerminalDownloadCleanupOutcome::NotConfigured
            | TerminalDownloadCleanupOutcome::SeedingEntryKept
            | TerminalDownloadCleanupOutcome::StalledEntryKept
            | TerminalDownloadCleanupOutcome::HandedOff
    )
}
pub(crate) async fn cleanup_routing_scope_for_title_id(
    app: &AppUseCase,
    title_id: Option<&str>,
) -> (Option<String>, Option<MediaFacet>) {
    let Some(title_id) = title_id.map(str::trim).filter(|value| !value.is_empty()) else {
        return (None, None);
    };

    match app.services.catalog.titles.get_by_id(title_id).await {
        Ok(Some(title)) => (Some(title.library_id), Some(title.facet)),
        Ok(None) | Err(_) => (None, None),
    }
}

/// Library and facet a terminal cleanup routes by, resolved from its title.
type CleanupRoutingScope = (Option<String>, Option<MediaFacet>);

/// What `should_remove_completed_download` actually depends on: routing scope
/// plus the client key the entry would be removed from.
type RemovalPolicyKey = (Option<String>, MediaFacet, String);

/// The reads every settled tracked row in one reconcile tick would otherwise
/// repeat for itself.
///
/// `reconcile_terminal_tracked_downloads` re-offers *every* settled row to the
/// removal gate on every poll — that re-offering is what eventually releases a
/// held torrent — so the per-row cost is paid once per row per tick, forever,
/// for as long as a torrent is held. Without this each row runs its own
/// seed-goal query, its own title lookup and its own routing-entry read, and
/// rows of the same title (a season pack) or the same client repeat those
/// answers verbatim.
///
/// Deliberately scoped to one tick and never reused across ticks: routing
/// configuration and persisted goals can change between polls, and acting on a
/// stale `remove_completed` or a stale goal is exactly the class of mistake
/// that removes a torrent still under obligation.
pub(crate) struct TerminalCleanupTickCache {
    goals: crate::seeding_gate::SeedGoalBatch,
    routing_scopes: std::sync::Mutex<HashMap<String, CleanupRoutingScope>>,
    remove_completed: std::sync::Mutex<HashMap<RemovalPolicyKey, bool>>,
    /// Reads that actually reached a repository, so a test can pin the hoist
    /// itself rather than only the shape of the key.
    routing_scope_reads: std::sync::atomic::AtomicUsize,
    remove_completed_reads: std::sync::atomic::AtomicUsize,
}

impl TerminalCleanupTickCache {
    /// Prefetch the seed goals for every settled row in this tick in one query.
    /// The memoized caches start empty and fill as rows are reconciled.
    pub(crate) async fn prefetch(app: &AppUseCase, identities: &[ClientJobLocator]) -> Self {
        Self {
            goals: crate::seeding_gate::SeedGoalBatch::prefetch(app, identities).await,
            routing_scopes: std::sync::Mutex::new(HashMap::new()),
            remove_completed: std::sync::Mutex::new(HashMap::new()),
            routing_scope_reads: std::sync::atomic::AtomicUsize::new(0),
            remove_completed_reads: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub(crate) fn goal_batch(&self) -> &crate::seeding_gate::SeedGoalBatch {
        &self.goals
    }

    /// `(routing-scope reads, remove-completed reads)` that missed the memo.
    #[cfg(test)]
    pub(crate) fn memo_reads(&self) -> (usize, usize) {
        use std::sync::atomic::Ordering;
        (
            self.routing_scope_reads.load(Ordering::Relaxed),
            self.remove_completed_reads.load(Ordering::Relaxed),
        )
    }
}

/// Whether an import still holds `download_id`'s sources, and whether one
/// found its file is the library file, read on its own, or why the store
/// could not tell.
pub(crate) async fn sources_held_by_import(
    app: &AppUseCase,
    download_id: &scryer_domain::download_identity::DownloadId,
) -> Result<crate::DownloadImportSources, String> {
    app.services
        .workflow
        .imports
        .download_import_sources(download_id)
        .await
        .map_err(|error| error.to_string())
}

/// [`sources_held_by_import`] for a download Scryer holds no canonical id
/// for, read from the imports of its client entry. An import whose payload
/// does not read holds the sources.
pub(crate) async fn sources_held_by_import_for_entry(
    app: &AppUseCase,
    locator: &crate::ClientJobLocator,
) -> Result<crate::DownloadImportSources, String> {
    let records = app
        .services
        .workflow
        .imports
        .list_imports_for_identities(std::slice::from_ref(locator))
        .await
        .map_err(|error| error.to_string())?;
    let mut answer = crate::DownloadImportSources::default();
    for record in records {
        let Ok(payload) = serde_json::from_str::<serde_json::Value>(&record.payload_json) else {
            answer.held = true;
            continue;
        };
        answer.held |= payload["archive_processing_pending"].as_bool() == Some(true)
            || crate::disc_download_held(&payload);
        answer.library_holds_payload |=
            payload[crate::LIBRARY_HOLDS_PAYLOAD_KEY].as_bool() == Some(true);
        for file in crate::UnsettledLibraryFile::from_payload(&payload) {
            if !answer.library_file_unsettled.contains(&file) {
                answer.library_file_unsettled.push(file);
            }
        }
    }
    Ok(answer)
}

/// `cleanup_routing_scope_for_title_id`, answering from the tick cache when the
/// same title has already been resolved in this tick.
async fn cleanup_routing_scope_for_title_id_cached(
    app: &AppUseCase,
    title_id: Option<&str>,
    cache: Option<&TerminalCleanupTickCache>,
) -> CleanupRoutingScope {
    let Some(cache) = cache else {
        return cleanup_routing_scope_for_title_id(app, title_id).await;
    };
    let Some(key) = title_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
    else {
        return (None, None);
    };

    if let Ok(scopes) = cache.routing_scopes.lock()
        && let Some(hit) = scopes.get(&key)
    {
        return hit.clone();
    }
    cache
        .routing_scope_reads
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let resolved = cleanup_routing_scope_for_title_id(app, Some(key.as_str())).await;
    if let Ok(mut scopes) = cache.routing_scopes.lock() {
        scopes.insert(key, resolved.clone());
    }
    resolved
}

/// `AppUseCase::should_remove_completed_download`, memoized per tick on the
/// `(library_id, facet, routing_key)` tuple it actually depends on.
async fn should_remove_completed_download_cached(
    app: &AppUseCase,
    library_id: Option<&str>,
    facet: &MediaFacet,
    routing_key: &str,
    cache: Option<&TerminalCleanupTickCache>,
) -> bool {
    let Some(cache) = cache else {
        return app
            .should_remove_completed_download(library_id, facet, routing_key)
            .await;
    };
    let key = (
        library_id.map(str::to_string),
        facet.clone(),
        routing_key.to_string(),
    );
    if let Ok(policies) = cache.remove_completed.lock()
        && let Some(hit) = policies.get(&key).copied()
    {
        return hit;
    }
    cache
        .remove_completed_reads
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let resolved = app
        .should_remove_completed_download(library_id, facet, routing_key)
        .await;
    if let Ok(mut policies) = cache.remove_completed.lock() {
        policies.insert(key, resolved);
    }
    resolved
}

/// How a torrent the stall clock failed is cleaned up.
///
/// The clock only fails a torrent it watches downloading, so one with all of
/// its data finished afterwards. The client's own report, read again for this
/// cleanup, says which it is.
fn stalled_failure_origin(
    tracked: &crate::tracked_downloads::TrackedDownload,
) -> TerminalFailureOrigin {
    if tracked.completed_source.is_some()
        || crate::seeding_gate::item_has_finished_downloading(&tracked.client_item)
    {
        TerminalFailureOrigin::StalledFinished
    } else {
        TerminalFailureOrigin::StalledUnfinished
    }
}

async fn terminal_failure_origin_for_tracked(
    app: &AppUseCase,
    tracked: &crate::tracked_downloads::TrackedDownload,
    state: TrackedDownloadState,
) -> TerminalFailureOrigin {
    if state == TrackedDownloadState::Failed && tracked.manual_failure_cleanup {
        return TerminalFailureOrigin::ManualBlocklist;
    }
    if tracked.burned_by_import_gate {
        return TerminalFailureOrigin::ImportGate;
    }
    if state != TrackedDownloadState::Failed {
        return TerminalFailureOrigin::ClientFailure;
    }
    if tracked.burned_by_import_gate {
        return TerminalFailureOrigin::ImportGate;
    }
    if crate::integration::stall_clock::failed_by_stall(tracked) {
        return stalled_failure_origin(tracked);
    }

    let identity = crate::tracked_downloads::observed_queue_item_identity(&tracked.client_item);
    if crate::download_submission_identity_is_empty(&identity) {
        return TerminalFailureOrigin::ClientFailure;
    }
    let source_identity = ClientJobLocator::new(
        Some(tracked.client_id.as_str()),
        &tracked.client_type,
        &tracked.client_item.download_client_item_id,
    );
    let reason = app
        .services
        .workflow
        .download_submissions
        .get_identity_tracked_state_reason(&identity, Some(&source_identity))
        .await
        .ok()
        .flatten();
    match reason.as_deref() {
        Some(
            crate::tracked_downloads::IMPORT_GATE_REJECTED_TRACKED_STATE_REASON
            | crate::tracked_downloads::WARNING_TIMEOUT_TRACKED_STATE_REASON,
        ) => TerminalFailureOrigin::ImportGate,
        Some(crate::tracked_downloads::DOWNLOAD_STALLED_TRACKED_STATE_REASON) => {
            stalled_failure_origin(tracked)
        }
        _ => TerminalFailureOrigin::ClientFailure,
    }
}

pub(crate) async fn reconcile_terminal_download_cleanup_for_tracked(
    app: &AppUseCase,
    tracked: &crate::tracked_downloads::TrackedDownload,
    state: TrackedDownloadState,
    cache: Option<&TerminalCleanupTickCache>,
) -> TerminalDownloadCleanup {
    match app
        .services
        .workflow
        .download_submissions
        .claim_download_cleanup(&tracked.download_id)
        .await
    {
        Ok(crate::DownloadCleanupClaim::Unmanaged) => {
            reconcile_unclaimed_terminal_cleanup(app, tracked, state, cache, None).await
        }
        Ok(crate::DownloadCleanupClaim::Claimed(record)) => {
            run_claimed_download_cleanup(app, *record, cache)
                .await
                .map(|(_, _, cleanup)| cleanup)
                .unwrap_or_else(|| {
                    TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::RetryableFailure)
                })
        }
        Ok(crate::DownloadCleanupClaim::Deferred) => {
            TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::RetryableFailure)
        }
        Ok(crate::DownloadCleanupClaim::Settled { outcome }) => {
            TerminalDownloadCleanup::bare(CleanupSettlement::parse(&outcome).map_or(
                TerminalDownloadCleanupOutcome::RetryableFailure,
                CleanupSettlement::settled_outcome,
            ))
        }
        Err(error) => {
            tracing::warn!(download_id = %tracked.download_id, error = %error, "failed to claim terminal cleanup");
            TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::RetryableFailure)
        }
    }
}

async fn reconcile_unclaimed_terminal_cleanup(
    app: &AppUseCase,
    tracked: &crate::tracked_downloads::TrackedDownload,
    state: TrackedDownloadState,
    cache: Option<&TerminalCleanupTickCache>,
    record: Option<&crate::DownloadCleanupRecord>,
) -> TerminalDownloadCleanup {
    let (library_id, resolved_facet) =
        cleanup_routing_scope_for_title_id_cached(app, tracked.title_id.as_deref(), cache).await;
    let facet = resolved_facet.or_else(|| facet_from_tracked_label(tracked.facet.as_deref()));
    let precomputed_should_remove = if rejected_torrent_goes_to_seeding_gate(app, tracked, state) {
        // The seeding gate decides, not "Remove failed".
        Some(true)
    } else if state == TrackedDownloadState::Failed
        && !tracked.burned_by_import_gate
        && !tracked.manual_failure_cleanup
    {
        let should_remove = crate::import_workflow::should_remove_terminal_download(
            app,
            &tracked.client_id,
            &tracked.client_type,
            library_id.as_deref(),
            facet.as_ref(),
            state,
            cache,
        )
        .await;
        if !should_remove {
            return TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::NotConfigured);
        }
        Some(should_remove)
    } else {
        None
    };
    let failure_origin = terminal_failure_origin_for_tracked(app, tracked, state).await;
    reconcile_terminal_download_cleanup(
        app,
        tracked.canonical_download_id(),
        &tracked.client_id,
        &tracked.client_type,
        &tracked.client_item.download_client_item_id,
        tracked.job_protocol,
        library_id.as_deref(),
        facet.as_ref(),
        state,
        failure_origin,
        precomputed_should_remove,
        // The tracker already answers "is this still in the client?": a row
        // absent from the client's snapshot past the grace window is marked
        // untrackable. Reusing that avoids a per-item listing call every tick.
        tracked.is_trackable,
        // The live tracked row was refreshed from the client earlier in this
        // same tick, so its observation is fresher than the published snapshot
        // (which is only republished *after* reconcile runs). Passing it in is
        // what makes each cycle re-evaluate against current ratio/seed time
        // rather than the answer that first parked the row.
        Some(
            crate::seeding_gate::observation_from_queue_item(&tracked.client_item)
                .unwrap_or_default(),
        ),
        cache,
        record,
        record.is_some_and(|record| record.library_holds_payload),
        record.map_or(&[], |record| record.library_file_unsettled.as_slice()),
    )
    .await
}

pub(crate) async fn run_claimed_download_cleanup(
    app: &AppUseCase,
    mut record: crate::DownloadCleanupRecord,
    cache: Option<&TerminalCleanupTickCache>,
) -> Option<(
    scryer_domain::download_identity::DownloadId,
    Option<crate::tracked_downloads::TrackedDownload>,
    TerminalDownloadCleanup,
)> {
    let locator = crate::ClientJobLocator::new(
        Some(&record.client_id),
        &record.client_type,
        &record.item_id,
    );
    let result = async {
        let sources = app.services.workflow.imports.download_import_sources(&record.download_id).await?;
        record.library_holds_payload = sources.library_holds_payload;
        record.library_file_unsettled = sources.library_file_unsettled;
        if sources.held {
            finish_cleanup_attempt(app, &record, CleanupSettlement::CleanupDeferred, false, record.history_offset,
                Some("archive or subtitle delivery is pending; sources preserved")).await;
            return Ok(None);
        }
        let persisted = app.services.workflow.download_submissions
            .get_identity_tracked_state_for_download(
                Some(&record.download_id), &crate::DownloadSubmissionIdentity::default(), Some(&locator),
            ).await?;
        if persisted.as_deref().is_some_and(|state| {
            !matches!(state, "imported" | "imported_seeding" | "failed" | "ignored")
        }) {
            // A genuine deferral, not a failure: the job re-entered the import
            // pipeline and the state transition will re-enqueue cleanup once
            // it settles again.
            finish_cleanup_attempt(app, &record, CleanupSettlement::CleanupDeferred, false, record.history_offset,
                Some("import is no longer settled; cleanup deferred")).await;
            return Ok(None);
        }
        // A cleanup whose client no longer exists (or, for a legacy row, could
        // never be attributed to one client) has nothing left to act on.
        let client_config = if record.client_id.trim().is_empty() {
            None
        } else {
            app.services.integrations.download_client_configs.get_by_id(&record.client_id).await?
        };
        if client_config.is_none() {
            let outcome = if record.client_id.trim().is_empty() {
                CleanupSettlement::ClientUnresolved
            } else {
                CleanupSettlement::ClientRemoved
            };
            if !finish_cleanup_attempt(app, &record, outcome, true, 0,
                Some("download client is no longer configured; nothing to clean up")).await {
                return Ok(None);
            }
            if outcome == CleanupSettlement::ClientRemoved {
                tracing::info!(download_id = %record.download_id, client_id = %record.client_id,
                    client_type = %record.client_type, item_id = %record.item_id, outcome = outcome.as_str(),
                    "terminal download cleanup settled without a client; any client entry or payload is left as-is");
            } else {
                tracing::debug!(download_id = %record.download_id, client_type = %record.client_type,
                    item_id = %record.item_id, outcome = outcome.as_str(),
                    "terminal download cleanup settled without a client; any client entry or payload is left as-is");
            }
            return Ok(Some((record.download_id, None,
                TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::NotConfigured))));
        }
        let Some(state) = TrackedDownloadState::from_str_opt(&record.tracked_state) else {
            return Err(AppError::validation_refused(crate::error_reasons::import::CLEANUP_STATE_INVALID, CLEANUP_INVALID_STATE));
        };
        let title = match record.title_id.as_deref() {
            Some(id) => app.services.catalog.titles.get_by_id(id).await?,
            None => None,
        };
        let library_id = title.as_ref().map(|title| title.library_id.as_str());
        let facet = title.as_ref().map(|title| title.facet.clone())
            .or_else(|| facet_from_tracked_label(record.facet.as_deref()));
        let failure_reason = if state == TrackedDownloadState::Failed {
            app.services.workflow.download_submissions.get_identity_tracked_state_reason_for_download(
                Some(&record.download_id), &crate::DownloadSubmissionIdentity::default(), Some(&locator),
            ).await?
        } else {
            None
        };
        let manual_cleanup = matches!(
            failure_reason.as_deref(),
            Some(crate::tracked_downloads::MANUAL_FAILURE_CLEANUP_REASON
                | crate::tracked_downloads::MANUAL_FAILURE_NO_REACQUIRE_REASON)
        );
        let import_rejected = failure_reason.as_deref()
            == Some(crate::tracked_downloads::IMPORT_GATE_REJECTED_TRACKED_STATE_REASON);
        // A torrent whose import was refused goes to the seeding gate whatever
        // "Remove failed" says, the same as on the live path.
        let rejected_torrent = import_rejected
            && crate::seeding_gate::download_job_is_torrent(
                app,
                &record.client_type,
                crate::seeding_gate::DownloadJobProtocol::Unknown,
            );
        // An ignored download keeps its client entry and its data: ignoring
        // only stops Scryer tracking it, so its cleanup settles as retained.
        let remove = if state == TrackedDownloadState::Ignored {
            false
        } else if manual_cleanup || rejected_torrent {
            true
        } else {
            let facet = facet.as_ref().ok_or_else(|| AppError::validation_refused(crate::error_reasons::import::CLEANUP_ATTRIBUTION_MISSING, CLEANUP_UNATTRIBUTED))?;
            let policy = app.read_download_client_routing_entry(
                library_id, facet, &record.client_id,
            ).await?.unwrap_or_else(crate::catalog_helpers::default_download_client_routing_entry);
            if state.counts_as_imported() { policy.remove_completed } else { policy.remove_failed }
        };
        if !remove {
            if !finish_cleanup_attempt(app, &record, CleanupSettlement::PolicyRetained, true, 0, None).await {
                return Ok(None);
            }
            tracing::debug!(download_id = %record.download_id, "terminal download retained by removal policy");
            return Ok(Some((record.download_id, None,
                TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::NotConfigured))));
        }
        let item = match app.services.integrations.download_client
            .observe_download(&locator, record.history_offset).await? {
            crate::DownloadClientObservation::Present(item) => *item,
            crate::DownloadClientObservation::Absent => {
                let checkpoint = record.payload_checkpoint.as_deref()
                    .and_then(|checkpoint| serde_json::from_str::<serde_json::Value>(checkpoint).ok());
                let payload_removed = checkpoint.as_ref()
                    .is_some_and(|checkpoint| checkpoint.get("payload_removed").and_then(|v| v.as_bool()) == Some(true));
                let checkpoint_matches = checkpoint.as_ref().is_some_and(|checkpoint| {
                    checkpoint.get("download_id").and_then(|v| v.as_str()) == Some(record.download_id.to_string().as_str())
                        && checkpoint.get("client_id").and_then(|v| v.as_str()) == Some(record.client_id.as_str())
                        && checkpoint.get("client_type").and_then(|v| v.as_str()) == Some(record.client_type.as_str())
                        && checkpoint.get("item_id").and_then(|v| v.as_str()) == Some(record.item_id.as_str())
                });
                // Intent is checkpointed before the request; only a request
                // that was actually sent (marker written after the client
                // answered) lets absence count as a completed native deletion.
                let native_requested = checkpoint_matches && checkpoint.as_ref().is_some_and(|checkpoint|
                    checkpoint.get("native_remove_requested").and_then(|v| v.as_bool()) == Some(true)
                        && checkpoint.get(NATIVE_REMOVE_ATTEMPTED_KEY).and_then(|v| v.as_bool()) == Some(true));
                let entry_only_requested = checkpoint_matches
                    && matches!(state, TrackedDownloadState::Failed | TrackedDownloadState::Ignored)
                    && checkpoint.as_ref().is_some_and(|checkpoint|
                        checkpoint.get("entry_only_remove_requested").and_then(|v| v.as_bool()) == Some(true));
                // The entry vanished while a host payload deletion was in
                // flight (the plan and inventory are checkpointed): finish the
                // verified deletion from that checkpoint, then settle.
                let host_payload_in_flight = !payload_removed
                    && checkpoint.as_ref().is_some_and(|checkpoint| checkpoint.get("completed").is_some());
                let payload_removed = if host_payload_in_flight {
                    match remove_host_payload(
                        app, Some(&record.download_id), &record.client_id, &record.client_type,
                        &record.item_id, Some(&record), None, None,
                    ).await {
                        Ok(Some(report)) => {
                            if let Some(marker) = report.filesystem_checkpoint.as_deref()
                                && let Err(error) = clear_host_payload_cleanup_checkpoint(marker).await
                            {
                                tracing::warn!(download_id = %record.download_id, error = %error,
                                    "failed to clear payload cleanup checkpoint after entry absence");
                            }
                            // Retained files (content that changed since the
                            // inventory) do not count as a removed payload.
                            report.disposition == HostPayloadDisposition::Removed
                        }
                        // Unreachable while the checkpoint names the payload;
                        // settled below as unverified all the same.
                        Ok(None) => false,
                        Err(error) => {
                            tracing::warn!(download_id = %record.download_id, client_id = %record.client_id,
                                attempts = record.attempts, error = %error,
                                "entry absent; host payload cleanup from checkpoint failed");
                            false
                        }
                    }
                } else {
                    payload_removed
                };
                if payload_removed || native_requested || entry_only_requested || state == TrackedDownloadState::Ignored {
                    if state == TrackedDownloadState::ImportedSeeding {
                        app.services.workflow.download_submissions.record_identity_tracked_state_for_download(
                            Some(&record.download_id), &crate::DownloadSubmissionIdentity::default(),
                            Some(&locator), "imported", Some("seeding_complete"), None,
                        ).await?;
                        // A completion event, not a per-tick write: the store
                        // may have rebound this download.
                        app.runtime
                            .acquisition
                            .invalidate_download_registry_observations();
                    }
                    let outcome = if payload_removed { CleanupSettlement::PayloadRemovedEntryAbsent }
                        else if native_requested { CleanupSettlement::NativeRemovalRecovered }
                        else { CleanupSettlement::EntryAbsent };
                    if !finish_cleanup_attempt(app, &record, outcome, true, 0, None).await {
                        return Ok(None);
                    }
                    tracing::debug!(download_id = %record.download_id, client_id = %record.client_id,
                        outcome = outcome.as_str(), "cleanup recovered after authoritative entry absence");
                    return Ok(Some((record.download_id, None,
                        TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::AlreadyGone))));
                }
                // The entry is gone and Scryer cannot prove what happened to
                // the payload. Absence is the adapter's authoritative answer,
                // so retrying cannot change it: settle now so the scope is
                // released. Rows backfilled from before durable cleanup
                // existed (no checkpoint) land here in bulk on upgrade and are
                // routine; a row whose host cleanup was actually planned gets
                // one warning.
                if !finish_cleanup_attempt(app, &record, CleanupSettlement::EntryAbsentPayloadUnverified, true, 0,
                    Some("client entry vanished before Scryer verified payload cleanup; payload may remain on disk")).await {
                    return Ok(None);
                }
                if checkpoint.is_some() {
                    tracing::warn!(download_id = %record.download_id, client_id = %record.client_id,
                        item_id = %record.item_id,
                        "client entry vanished before Scryer verified payload cleanup; payload may remain on disk");
                } else {
                    tracing::debug!(download_id = %record.download_id, client_id = %record.client_id,
                        item_id = %record.item_id,
                        "client entry absent before any payload cleanup was planned; settling as gone");
                }
                return Ok(Some((record.download_id, None,
                    TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::AlreadyGone))));
            }
            crate::DownloadClientObservation::Unknown { reason, next_history_offset } => {
                finish_cleanup_attempt(app, &record, CleanupSettlement::ObservationUnknown, false,
                    next_history_offset, Some(&reason)).await;
                return Ok(None);
            }
        };
        let active = app.services.workflow.download_registry
            .find_active_binding_by_locator(&locator).await?;
        let token = item.download_id.as_deref()
            .and_then(scryer_domain::download_identity::DownloadId::from_wire);
        // Hash-addressed torrent clients report the torrent's internal name,
        // which need not equal the indexer's release title. Compare content
        // identity with the original submission, while still requiring its
        // active binding when no canonical token is available. A submission
        // recorded without a content hash (the indexer gave none and the hash
        // the client accepted was not kept) still names the client's own item
        // id, which a hash-addressed client sets to the torrent hash. Item ids
        // that are not a hash (a numeric id) leave identity to the name check.
        // On a client carrying both protocols, a submission recorded as usenet
        // has no torrent identity to compare, so it too is left to the name
        // check.
        let torrent_hash_matches = if crate::seeding_gate::client_type_is_torrent(app, &record.client_type)
            && let Some(observed) = crate::normalize_torrent_info_hash(Some(&item.download_client_item_id))
        {
            app.services.workflow.download_submissions
                .find_by_canonical_download_id(&record.download_id).await?
                .filter(|submission| crate::seeding_gate::download_job_is_torrent(
                    app,
                    &record.client_type,
                    crate::seeding_gate::DownloadJobProtocol::from_submission(submission),
                ))
                .and_then(|submission| crate::normalize_torrent_info_hash(submission.info_hash.as_deref())
                    .or_else(|| crate::normalize_torrent_info_hash(Some(&submission.download_client_item_id))))
                .map(|expected| expected == observed)
        } else { None };
        if crate::ClientJobLocator::new(Some(&item.client_id), &item.client_type,
            &item.download_client_item_id) != locator
            || token.is_some_and(|id| id != record.download_id)
            || active.as_ref().is_some_and(|binding| binding.download_id != record.download_id)
            || torrent_hash_matches == Some(false)
            || (token != Some(record.download_id)
                && !(active.as_ref().is_some_and(|binding| binding.download_id == record.download_id)
                    && (torrent_hash_matches == Some(true)
                        || record.source_title.as_deref().is_some_and(|name|
                            cleanup_names_match_for_client(&record.client_type, name, &item.title_name)))))
        {
            return Err(AppError::validation_refused(crate::error_reasons::import::CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS, "cleanup locator is reused or identity is ambiguous"));
        }
        // Derived with the poller's own function, from the poller's own input.
        // A rebuilt entry that lands in an empty cache after a restart is the
        // entry the next poll will find by canonical id, and the prune that
        // follows checks ids, not canonical ids. Deriving the id any other way
        // (the short `"{client_id}:{item_id}"` form this used to build) left a
        // restored entry unnamed by that poll's `seen_ids`, and the
        // authoritative-client prune has no grace window: a torrent still held
        // for seeding was dropped from the queue and ignored.
        let tracked_id = crate::tracked_downloads::tracked_download_id_for_item(&item);
        let mut tracked = crate::tracked_downloads::TrackedDownloadService::build_new_tracked_download(
            app, record.download_id, tracked_id, item,
        ).await;
        tracked.title_id = record.title_id.clone();
        tracked.facet = record.facet.clone();
        tracked.source_title = record.source_title.clone();
        tracked.state = state;
        tracked.manual_failure_cleanup = manual_cleanup;
        tracked.burned_by_import_gate = import_rejected;
        let cleanup = reconcile_unclaimed_terminal_cleanup(app, &tracked, state, cache, Some(&record)).await;
        let complete = terminal_download_cleanup_is_complete(cleanup.outcome);
        let outcome = match cleanup.outcome {
            TerminalDownloadCleanupOutcome::Removed => cleanup.removed_settlement(),
            TerminalDownloadCleanupOutcome::AlreadyGone => CleanupSettlement::EntryAbsent,
            TerminalDownloadCleanupOutcome::NotConfigured => CleanupSettlement::PolicyRetained,
            TerminalDownloadCleanupOutcome::HeldForSeeding => CleanupSettlement::SeedingHold,
            TerminalDownloadCleanupOutcome::SeedingEntryKept => CleanupSettlement::SeedingEntryKept,
            TerminalDownloadCleanupOutcome::HandedOff => CleanupSettlement::HandedOff,
            TerminalDownloadCleanupOutcome::StalledEntryKept => CleanupSettlement::StalledEntryKept,
            TerminalDownloadCleanupOutcome::RetryableFailure if cleanup.client_delete_in_progress => {
                CleanupSettlement::ClientDeleteInProgress
            }
            TerminalDownloadCleanupOutcome::RetryableFailure => CleanupSettlement::CleanupFailed,
        };
        let error = match outcome {
            CleanupSettlement::ClientDeleteInProgress => {
                Some("the download client is still finishing an earlier delete of this entry")
            }
            CleanupSettlement::CleanupFailed => {
                Some("required payload or entry operation failed; see client cleanup log")
            }
            _ => None,
        };
        if !finish_cleanup_attempt(app, &record, outcome, complete, 0, error).await {
            return Ok(None);
        }
        if complete {
            if outcome.leaves_payload_for_operator() {
                tracing::warn!(download_id = %record.download_id, client_id = %record.client_id,
                    item_id = %record.item_id, outcome = outcome.as_str(),
                    "terminal download cleanup completed with payload left on disk for the operator");
            } else {
                tracing::info!(download_id = %record.download_id, client_id = %record.client_id,
                    item_id = %record.item_id, outcome = outcome.as_str(),
                    "terminal download cleanup completed");
            }
        }
        Ok(Some((record.download_id, Some(tracked), cleanup)))
    }.await;
    match result {
        Ok(result) => result,
        Err(error) => {
            // Validation errors describe a row that cannot be reconciled as
            // recorded (ambiguous identity, missing attribution). They do not
            // heal with time, so after the retry budget the row settles as
            // abandoned and the scope is released; the client entry stays.
            let permanent = cleanup_error_is_permanent(&error);
            // A locator that names another download, or one whose identity
            // cannot be confirmed, is refused before anything is sent to the
            // client. Waiting does not make the identity provable, so the row
            // is abandoned at the first such refusal with the entry left as is.
            let ambiguous = error.validation_reason()
                == Some(crate::error_reasons::import::CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS);
            let abandon = permanent
                || ambiguous
                || (matches!(
                    error,
                    AppError::Validation(_)
                        | AppError::ValidationRefused { .. }
                        | AppError::ValidationRefusedWithCount { .. }
                ) && record.attempts >= HOST_PAYLOAD_CLEANUP_ATTEMPTS_BEFORE_ENTRY_REMOVAL);
            if abandon {
                // A row that can never be attributed is a legacy artefact, not
                // an incident: it holds no title scope and thousands of them
                // arrive at once on upgrade. The tick summary carries the count.
                if permanent {
                    tracing::debug!(download_id = %record.download_id, client_id = %record.client_id,
                        item_id = %record.item_id, attempts = record.attempts, error = %error,
                        "terminal cleanup abandoned; the client entry is left for the operator");
                } else {
                    tracing::warn!(download_id = %record.download_id, client_id = %record.client_id,
                        item_id = %record.item_id, attempts = record.attempts, error = %error,
                        "terminal cleanup abandoned; the client entry is left for the operator");
                }
                finish_cleanup_attempt(
                    app,
                    &record,
                    CleanupSettlement::CleanupAbandoned,
                    true,
                    0,
                    Some(&error.to_string()),
                )
                .await;
                return Some((
                    record.download_id,
                    None,
                    TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::NotConfigured),
                ));
            }
            // Keep the log useful: the first failure and then one line per
            // hour of backoff, not one every attempt forever.
            if record.attempts <= 1 || record.attempts.is_multiple_of(12) {
                tracing::warn!(download_id = %record.download_id, client_id = %record.client_id,
                    attempts = record.attempts, error = %error, "terminal cleanup remains pending");
            } else {
                tracing::debug!(download_id = %record.download_id, client_id = %record.client_id,
                    attempts = record.attempts, error = %error, "terminal cleanup remains pending");
            }
            finish_cleanup_attempt(
                app,
                &record,
                CleanupSettlement::CleanupFailed,
                false,
                record.history_offset,
                Some(&error.to_string()),
            )
            .await;
            None
        }
    }
}

/// Validation failures that no retry can heal: the row's recorded state is
/// unreadable, or it carries no title/facet to route a removal policy by.
/// Manual import re-attributes such a row and reopens it (see the store's
/// attribution update), so abandoning it at once loses nothing.
/// Whether a client's job name still names the submitted release. Clients
/// rewrite the display name they hand back (SABnzbd's replace-spaces and
/// replace-dots options, sorters, user renames) while the job stays the same,
/// so compare word runs: case-folded, with spaces, dots, underscores and
/// dashes as interchangeable separators and a trailing `.nzb`/`.par2` ignored.
pub(crate) fn cleanup_job_names_match(source_title: &str, job_name: &str) -> bool {
    fn words(value: &str) -> Vec<String> {
        let trimmed = value.trim();
        let trimmed = ["nzb", "par2"]
            .iter()
            .find_map(|extension| {
                let suffix = format!(".{extension}");
                trimmed
                    .len()
                    .checked_sub(suffix.len())
                    .filter(|&at| trimmed.is_char_boundary(at))
                    .filter(|&at| trimmed[at..].eq_ignore_ascii_case(&suffix))
                    .map(|at| &trimmed[..at])
            })
            .unwrap_or(trimmed);
        trimmed
            .split(|c: char| c.is_whitespace() || matches!(c, '.' | '_' | '-'))
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    }
    let source = words(source_title);
    !source.is_empty() && source == words(job_name)
}

/// Whether `job_name`, as a client of `client_type` reports it, still names
/// the submitted release. SABnzbd and InfiniDysk also replace the characters
/// a file system refuses, so for them the release name is compared after the
/// same replacement.
fn cleanup_names_match_for_client(client_type: &str, source_title: &str, job_name: &str) -> bool {
    cleanup_job_names_match(source_title, job_name)
        || (matches!(client_type, "sabnzbd" | "infinidysk")
            && cleanup_sab_job_names_match(source_title, job_name))
}

fn cleanup_sab_job_names_match(source_title: &str, job_name: &str) -> bool {
    let sanitize = |name: &str| -> String {
        name.trim()
            .trim_end_matches(['.', ' '])
            .chars()
            .map(|ch| {
                if ch.is_control()
                    || matches!(ch, '/' | '\\' | ':' | '"' | '*' | '?' | '<' | '>' | '|')
                {
                    '_'
                } else {
                    ch
                }
            })
            .collect()
    };
    cleanup_job_names_match(&sanitize(source_title), &sanitize(job_name))
}

pub(crate) const CLEANUP_UNATTRIBUTED: &str = "cleanup has no valid routing attribution";
pub(crate) const CLEANUP_INVALID_STATE: &str = "invalid durable cleanup state";

fn cleanup_error_is_permanent(error: &AppError) -> bool {
    matches!(
        error.validation_reason(),
        Some(
            crate::error_reasons::import::CLEANUP_STATE_INVALID
                | crate::error_reasons::import::CLEANUP_ATTRIBUTION_MISSING
        )
    )
}

/// Delays a retryable cleanup failure is rescheduled with, in order: fast at
/// first, then hourly, then every six hours from there on.
pub(crate) const CLEANUP_FAILURE_RETRY_LADDER_SECONDS: [i64; 7] =
    [30, 60, 120, 240, 300, 3_600, 21_600];

/// How long a cleanup waits, when the client is still finishing an earlier
/// delete of the entry, before it looks at the entry again.
pub(crate) const CLIENT_DELETE_IN_PROGRESS_RECHECK_SECONDS: i64 = 20 * 60;

/// The next retry delay for a cleanup failure, one step past the delay the
/// previous consecutive failure was given. A first failure starts the ladder.
pub(crate) fn next_cleanup_failure_retry_seconds(previous: Option<i64>) -> i64 {
    let ladder = CLEANUP_FAILURE_RETRY_LADDER_SECONDS;
    match previous {
        None => ladder[0],
        Some(previous) => ladder
            .into_iter()
            .find(|step| *step > previous)
            .unwrap_or(ladder[ladder.len() - 1]),
    }
}

/// The longest delay, in seconds, before a held download is looked at again:
/// a seeding hold and a deferred cleanup claim. `None` keeps the shipped
/// delays.
///
/// The `SCRYER_DOWNLOAD_HOLD_RECHECK_MAX_SECS` environment variable exists
/// solely so the e2e harness can shorten those rechecks; production leaves it
/// unset. Resolved once and cached for the process lifetime. Failure retries
/// are not capped by it.
pub fn held_download_recheck_max_seconds() -> Option<i64> {
    static CACHED: std::sync::OnceLock<Option<i64>> = std::sync::OnceLock::new();
    *CACHED.get_or_init(|| {
        let raw = std::env::var("SCRYER_DOWNLOAD_HOLD_RECHECK_MAX_SECS").ok();
        parse_hold_recheck_max_secs(raw.as_deref())
    })
}

/// Parse a hold recheck cap expressed in whole seconds.
///
/// Returns `None` (no cap) when `raw` is unset, blank, unparsable, or zero, so
/// a missing or malformed override never alters production timing; the
/// minimum honored cap is one second.
fn parse_hold_recheck_max_secs(raw: Option<&str>) -> Option<i64> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|secs| *secs >= 1)
        .and_then(|secs| i64::try_from(secs).ok())
}

/// The shipped delays, with no hold recheck cap.
#[cfg(test)]
pub(crate) fn cleanup_retry_delay_seconds(
    outcome: CleanupSettlement,
    record: &crate::DownloadCleanupRecord,
) -> i64 {
    capped_cleanup_retry_delay_seconds(outcome, record, None)
}

/// [`cleanup_retry_delay_seconds`] with a seeding hold's delay held to at
/// most `hold_recheck_max_seconds`.
fn capped_cleanup_retry_delay_seconds(
    outcome: CleanupSettlement,
    record: &crate::DownloadCleanupRecord,
    hold_recheck_max_seconds: Option<i64>,
) -> i64 {
    match outcome {
        CleanupSettlement::CleanupFailed => {
            next_cleanup_failure_retry_seconds(record.previous_failure_retry_seconds)
        }
        CleanupSettlement::ClientDeleteInProgress => CLIENT_DELETE_IN_PROGRESS_RECHECK_SECONDS,
        _ => {
            let delay = (30_i64 * (1_i64 << record.attempts.saturating_sub(1).min(4))).min(300);
            match (outcome, hold_recheck_max_seconds) {
                (CleanupSettlement::SeedingHold, Some(max)) => delay.min(max),
                _ => delay,
            }
        }
    }
}

async fn finish_cleanup_attempt(
    app: &AppUseCase,
    record: &crate::DownloadCleanupRecord,
    outcome: CleanupSettlement,
    complete: bool,
    offset: usize,
    error: Option<&str>,
) -> bool {
    let delay =
        capped_cleanup_retry_delay_seconds(outcome, record, held_download_recheck_max_seconds());
    match app
        .services
        .workflow
        .download_submissions
        .finish_download_cleanup(
            &record.download_id,
            outcome.as_str(),
            complete,
            delay,
            offset,
            error,
        )
        .await
    {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(download_id = %record.download_id, error = %error, "failed to persist cleanup outcome");
            false
        }
    }
}
/// The quality profile an import into `profile_slot` of `title` is judged
/// by. Main resolves as it always has and reads nothing more. An added key
/// resolves to the profile the title's library or its own choice fills it
/// with; a key the title does not have, or has switched off, is refused with
/// [`crate::error_reasons::import::QUALITY_PROFILE_NOT_ON_TITLE`], so the
/// import is held for an operator and never falls back to main.
async fn resolve_import_quality_profile(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    profile_slot: &scryer_domain::ProfileSlot,
) -> crate::AppResult<crate::QualityProfile> {
    if !profile_slot.is_main() {
        return resolve_added_import_quality_profile(app, title, profile_slot).await;
    }
    let tvdb_id = title
        .external_ids
        .iter()
        .find(|external_id| external_id.source == "tvdb")
        .map(|external_id| external_id.value.as_str());
    let category_hint = crate::post_download_gate::facet_to_category_hint(&title.facet);
    // Resolution failures propagate: gating an import against a substitute
    // profile silently applies the wrong quality rules, which is the failure
    // mode the strict resolver exists to prevent. A validation failure (e.g. a
    // dangling profile reference) needs operator action and surfaces as a
    // blocked import; any other failure remains an execution-phase failure
    // and is retried by the phase policy.
    app.resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
        title_tags: &title.tags,
        library_id: Some(title.library_id.as_str()),
        imdb_id: title.imdb_id.as_deref(),
        tvdb_id,
        category_hint: Some(category_hint),
    })
    .await
    .map_err(|error| match error {
        crate::AppError::Validation(_)
        | AppError::ValidationRefused { .. }
        | AppError::ValidationRefusedWithCount { .. } => error,
        other => crate::AppError::Repository(format!(
            "quality profile resolution temporarily unavailable: {other}"
        )),
    })
}

async fn resolve_added_import_quality_profile(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    profile_slot: &scryer_domain::ProfileSlot,
) -> crate::AppResult<crate::QualityProfile> {
    let slots = app
        .services
        .library
        .quality_profile_slots
        .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
        .await
        .map_err(|error| {
            crate::AppError::Repository(format!(
                "quality profile resolution temporarily unavailable: {error}"
            ))
        })?
        .remove(&title.id)
        .unwrap_or_default();
    let profile_id = slots
        .iter()
        .find_map(|slot| match slot {
            scryer_domain::EffectiveProfileSlot::Added {
                profile_slot: key,
                quality_profile_id,
                ..
            } if key == profile_slot => Some(quality_profile_id.clone()),
            _ => None,
        })
        .ok_or_else(|| {
            crate::AppError::validation_refused(
                crate::error_reasons::import::QUALITY_PROFILE_NOT_ON_TITLE,
                "This download was grabbed for a quality profile the title no longer has, so it is held for manual import.",
            )
        })?;
    app.quality_profile_by_catalog_id(&profile_id)
        .await
        .map_err(|error| match error {
            crate::AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. } => error,
            other => crate::AppError::Repository(format!(
                "quality profile resolution temporarily unavailable: {other}"
            )),
        })
}
/// "Not media at all" — a sample, a promo, a zero-length placeholder. Owned by
/// the import pipeline alone: scoring no longer has a floor to keep in step with
/// it, because the smallness it used to veto below is now a penalty read off the
/// size curve like any other band.
const SAMPLE_SIZE_THRESHOLD: u64 = 50 * 1024 * 1024;

fn non_empty_string(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

#[cfg(test)]
mod settlement_tests {
    use super::*;

    fn record(attempts: u32, previous_failure_retry_seconds: Option<i64>) -> crate::DownloadCleanupRecord {
        crate::DownloadCleanupRecord {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            client_id: "synthetic-client".into(),
            client_type: "sabnzbd".into(),
            item_id: "synthetic-item".into(),
            tracked_state: "failed".into(),
            title_id: None,
            facet: None,
            source_title: None,
            attempts,
            history_offset: 0,
            payload_checkpoint: None,
            previous_failure_retry_seconds,
            library_holds_payload: false,
            library_file_unsettled: Vec::new(),
        }
    }

    #[test]
    fn cleanup_failure_retries_escalate_from_seconds_to_six_hours() {
        let mut previous = None;
        let mut delays = Vec::new();
        for attempts in 1..=9 {
            let delay = cleanup_retry_delay_seconds(
                CleanupSettlement::CleanupFailed,
                &record(attempts, previous),
            );
            delays.push(delay);
            previous = Some(delay);
        }
        assert_eq!(delays, [30, 60, 120, 240, 300, 3_600, 21_600, 21_600, 21_600]);
        // A failure after a hold or deferral starts the ladder again, however
        // many attempts the row has spent.
        assert_eq!(
            cleanup_retry_delay_seconds(CleanupSettlement::CleanupFailed, &record(3_000, None)),
            30
        );
    }

    #[test]
    fn other_retry_outcomes_keep_their_short_schedule() {
        for settlement in [
            CleanupSettlement::SeedingHold,
            CleanupSettlement::CleanupDeferred,
            CleanupSettlement::ObservationUnknown,
        ] {
            let delays: Vec<_> = (1..=7)
                .map(|attempts| cleanup_retry_delay_seconds(settlement, &record(attempts, Some(21_600))))
                .collect();
            assert_eq!(delays, [30, 60, 120, 240, 300, 300, 300], "{settlement:?}");
        }
        assert_eq!(
            cleanup_retry_delay_seconds(CleanupSettlement::ClientDeleteInProgress, &record(1, None)),
            CLIENT_DELETE_IN_PROGRESS_RECHECK_SECONDS
        );
    }

    #[test]
    fn hold_recheck_cap_holds_the_seeding_ladder() {
        let delays: Vec<_> = (1..=7)
            .map(|attempts| {
                capped_cleanup_retry_delay_seconds(
                    CleanupSettlement::SeedingHold,
                    &record(attempts, None),
                    Some(5),
                )
            })
            .collect();
        assert_eq!(delays, [5, 5, 5, 5, 5, 5, 5]);
    }

    #[test]
    fn hold_recheck_cap_leaves_failure_retries_alone() {
        let mut previous = None;
        let mut delays = Vec::new();
        for attempts in 1..=9 {
            let delay = capped_cleanup_retry_delay_seconds(
                CleanupSettlement::CleanupFailed,
                &record(attempts, previous),
                Some(5),
            );
            delays.push(delay);
            previous = Some(delay);
        }
        assert_eq!(delays, [30, 60, 120, 240, 300, 3_600, 21_600, 21_600, 21_600]);
        assert_eq!(
            capped_cleanup_retry_delay_seconds(
                CleanupSettlement::ClientDeleteInProgress,
                &record(1, None),
                Some(5),
            ),
            CLIENT_DELETE_IN_PROGRESS_RECHECK_SECONDS
        );
    }

    #[test]
    fn hold_recheck_cap_parses_like_the_poll_interval() {
        assert_eq!(parse_hold_recheck_max_secs(None), None);
        assert_eq!(parse_hold_recheck_max_secs(Some("")), None);
        assert_eq!(parse_hold_recheck_max_secs(Some("  ")), None);
        assert_eq!(parse_hold_recheck_max_secs(Some("abc")), None);
        assert_eq!(parse_hold_recheck_max_secs(Some("1.5")), None);
        assert_eq!(parse_hold_recheck_max_secs(Some("-1")), None);
        assert_eq!(parse_hold_recheck_max_secs(Some("0")), None);
        assert_eq!(parse_hold_recheck_max_secs(Some(" 2 ")), Some(2));
    }

    // Sonarr 465b5192, Download/DownloadEventHub.cs distinguishes a removal
    // request from its outcome. A host observation of retained files wins.
    #[test]
    fn cleanup_partial_retention_outranks_client_request() {
        for client_payload in [
            ClientPayloadDeletion::NotRequested,
            ClientPayloadDeletion::Requested,
        ] {
            let cleanup = TerminalDownloadCleanup {
                payload: Some(HostPayloadDisposition::PartiallyRetained),
                payload_requested: true,
                client_payload,
                ..TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::Removed)
            };
            assert_eq!(
                cleanup.removed_settlement(),
                CleanupSettlement::EntryRemovedPayloadPartiallyRetained
            );
            let entry_only = TerminalDownloadCleanup {
                payload_requested: false,
                ..cleanup
            };
            assert_eq!(
                entry_only.removed_settlement(),
                CleanupSettlement::EntryRemoved
            );
            let removed = TerminalDownloadCleanup {
                payload: Some(HostPayloadDisposition::Removed),
                ..cleanup
            };
            assert_eq!(
                removed.removed_settlement(),
                CleanupSettlement::PayloadAndEntryRemoved
            );
        }
    }
}

#[cfg(test)]
mod cleanup_name_tests {
    use super::cleanup_names_match_for_client;

    /// A release name with characters a file system refuses matches the job
    /// name only for the clients that replace them; a different release never
    /// matches for any client.
    #[test]
    fn sanitized_job_names_match_only_for_clients_that_sanitize() {
        let release = "Quiet.Harbour.S01E02.What:.Now?.1080p.WEB-GRP";
        let job = "Quiet.Harbour.S01E02.What_.Now_.1080p.WEB-GRP";
        for client in ["sabnzbd", "infinidysk"] {
            assert!(cleanup_names_match_for_client(client, release, job), "{client}");
            assert!(
                !cleanup_names_match_for_client(client, release, "Paper.Lantern.2019.1080p.WEB-GRP"),
                "{client}"
            );
        }
        assert!(!cleanup_names_match_for_client("nzbget", release, job));
        assert!(cleanup_names_match_for_client("nzbget", release, release));
    }
}
