use super::*;
#[path = "external.rs"]
pub(crate) mod external;
use crate::acquisition::submission::{
    CanonicalDownloadSubmissionIntent, CanonicalDownloadSubmissionOutcome, GrabTrigger,
    record_grab_submission_outcome,
};
use crate::acquisition_decision_helpers::is_download_submit_unavailable_error;
use crate::acquisition_release_search::NeutralReleaseName;
#[cfg(test)]
use crate::acquisition_release_search::title_with_bridge_cour_titles;
use crate::acquisition_release_search::{
    AutoCandidateEvaluationContext, CandidateTitleMatch, ReleaseAutoDecisionCode,
    candidate_presents_identity_disambiguator, context_free_identity_anchor_keys,
    evaluate_auto_candidate_with_step, external_id_agreement,
    parsed_release_matches_title_evidence, release_decision_explanation_for,
    series_movie_search_title,
};
use crate::acquisition_search_queries::{
    anidb_id_from_external_ids, imdb_id_from_title, tmdb_id_from_external_ids,
    tvdb_id_from_external_ids,
};
use crate::delay_profile::DelayProfile;
use crate::domain_events::{new_title_domain_event, title_context_snapshot};
use crate::quality::release_listing::ReleaseListingSnapshot;
use crate::settings::keys::default_indexer_routing_categories_for_scope;
use crate::types::{PendingReleaseObservation, PendingReleaseRole};
use chrono::{DateTime, Utc};
use scryer_domain::{DomainEventPayload, ReleaseGrabbedEventData};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use tracing::{debug, info, warn};

/// Owned by one title visit, then dropped before the next title. Mutable
/// blocklists, pending releases and submission claims are deliberately not cached.
struct RssTitleContext {
    reads: crate::acquisition::title_reads::TitleCatalogReads,
    scoring: Option<crate::catalog::release_search::PreparedReleaseScoringInputs>,
}

impl RssTitleContext {
    fn new(title_id: &str) -> Self {
        Self {
            reads: crate::acquisition::title_reads::TitleCatalogReads::new(title_id),
            scoring: None,
        }
    }
}

/// How many GUIDs each indexer's seen set keeps between its own polls: the
/// ten feed pages of a hundred items one RSS poll may hand on. A poll that
/// returns more than this keeps all of them.
const RSS_SEEN_GUIDS_PER_INDEXER: usize = 1_000;

/// The process-local record of feed GUIDs already taken through matching, so
/// an unchanged feed item is not matched again on a later poll.
///
/// Each indexer keeps its own bounded set, and a set is trimmed only when its
/// indexer is polled. A cycle polls only the indexers that are due, so one
/// shared cap evicted the GUIDs of every indexer not polled that cycle, and
/// their unchanged items went back through matching on their next poll. Memory
/// stays bounded by the per-indexer cap times the indexers polled since
/// startup.
#[derive(Debug, Default)]
pub(crate) struct RssSeenGuids {
    /// Advanced once per cycle; each GUID records the cycle that last saw it.
    cycle: u64,
    by_indexer: HashMap<String, HashMap<String, u64>>,
}

impl RssSeenGuids {
    fn begin_cycle(&mut self) {
        self.cycle += 1;
    }

    pub(crate) fn len(&self) -> usize {
        self.by_indexer.values().map(HashMap::len).sum()
    }

    /// Records `guid` as returned by `indexer` this cycle. True when no
    /// indexer had returned it before, which is the old shared-set meaning: an
    /// item two indexers both carry is matched once.
    fn observe(&mut self, indexer: &str, guid: &str) -> bool {
        let is_new = !self.by_indexer.values().any(|seen| seen.contains_key(guid));
        let cycle = self.cycle;
        self.by_indexer
            .entry(indexer.to_string())
            .or_default()
            .insert(guid.to_string(), cycle);
        is_new
    }

    /// Drops `guid` from `indexer`'s set, so its next poll treats the item as
    /// new again. Used for a release passed over only because its indexer was
    /// at its monthly limit: nothing was decided about it, so it must come
    /// back once the limit lifts.
    fn forget(&mut self, indexer: &str, guid: &str) {
        if let Some(seen) = self.by_indexer.get_mut(indexer) {
            seen.remove(guid);
        }
    }

    /// Trims each indexer polled this cycle back to its bound, dropping its
    /// least recently returned GUIDs first. This cycle's GUIDs are never
    /// evicted: dropping one would let the next poll, which reads back to the
    /// same marker, treat it as new again. Indexers not polled this cycle are
    /// left alone.
    fn cap_polled_indexers(&mut self) {
        let cycle = self.cycle;
        for seen in self.by_indexer.values_mut() {
            let current = seen.values().filter(|&&last| last == cycle).count();
            if current == 0 {
                continue;
            }
            let limit = RSS_SEEN_GUIDS_PER_INDEXER.max(current);
            if seen.len() <= limit {
                continue;
            }
            let excess = seen.len() - limit;
            let mut earlier: Vec<(u64, String)> = seen
                .iter()
                .filter(|(_, last)| **last != cycle)
                .map(|(guid, last)| (*last, guid.clone()))
                .collect();
            earlier.sort_unstable();
            for (_, guid) in earlier.into_iter().take(excess) {
                seen.remove(&guid);
            }
        }
    }
}

/// The identity an RSS item is remembered by in [`RssSeenGuids`].
fn rss_seen_guid(result: &IndexerSearchResult) -> &str {
    result
        .guid
        .as_deref()
        .or(result.download_url.as_deref())
        .or(result.link.as_deref())
        .unwrap_or(&result.title)
}

/// The key a feed item's GUID is remembered under: the indexer that returned
/// it, or its source name when the result carries no indexer id.
fn rss_seen_guid_indexer(result: &IndexerSearchResult) -> &str {
    result
        .indexer_id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
        .unwrap_or(&result.source)
}

/// The shipped healthy-quota RSS cadence.
pub const DEFAULT_RSS_TARGET_INTERVAL: std::time::Duration = std::time::Duration::from_mins(15);
/// Shortens (or lengthens) the healthy-quota RSS cadence. Automatic upgrades
/// ride RSS, so a test harness that cannot wait a quarter of an hour between
/// polls has no other way to exercise them.
pub const RSS_TARGET_INTERVAL_ENV: &str = "SCRYER_RSS_TARGET_INTERVAL_SECS";
/// A floor, not a suggestion: a typo like `0` would turn the cadence gate off
/// entirely and let the scheduler hot-loop an indexer.
pub const MINIMUM_RSS_TARGET_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5);
/// How often the sync worker wakes when the cadence is the shipped default.
///
/// Every cycle considers all due indexers, with bounded poll concurrency.
/// The scheduler still owns per-indexer quota/backoff and learned cadence.
/// Shortened test cadences pull the worker interval down with them.
pub const DEFAULT_RSS_SYNC_TICK: std::time::Duration = std::time::Duration::from_mins(15);
/// Shortens (or lengthens) how often the sync worker wakes, independently of
/// the cadence itself. A harness that shortens the cadence normally wants the
/// tick to follow it, which happens automatically; this exists for the reverse
/// case — leaving the cadence alone while sampling more (or less) often.
pub const RSS_SYNC_TICK_ENV: &str = "SCRYER_RSS_SYNC_TICK_SECS";

/// The configured worker tick for this process, before the cadence is taken
/// into account. Read once, for the same reason the cadence is.
static RSS_SYNC_TICK: std::sync::LazyLock<std::time::Duration> = std::sync::LazyLock::new(|| {
    parse_rss_sync_tick(std::env::var(RSS_SYNC_TICK_ENV).ok().as_deref())
});

/// Absent, blank, unparseable, and zero all fall back to the shipped default;
/// anything shorter than [`MINIMUM_RSS_TARGET_INTERVAL`] is clamped up to it.
pub fn parse_rss_sync_tick(raw: Option<&str>) -> std::time::Duration {
    let Some(seconds) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
    else {
        return DEFAULT_RSS_SYNC_TICK;
    };
    std::time::Duration::from_secs(seconds).max(MINIMUM_RSS_TARGET_INTERVAL)
}

/// The healthy-quota RSS cadence for this process.
///
/// Read once: the scheduler consults it on every feedback tick and every
/// freshness evaluation, and a cadence that could change under a running
/// install would make deferral decisions unreproducible.
static RSS_TARGET_INTERVAL: std::sync::LazyLock<std::time::Duration> =
    std::sync::LazyLock::new(|| {
        parse_rss_target_interval(std::env::var(RSS_TARGET_INTERVAL_ENV).ok().as_deref())
    });

/// The configured healthy-quota RSS target interval.
pub fn rss_target_interval() -> std::time::Duration {
    *RSS_TARGET_INTERVAL
}

/// Absent, blank, unparseable, and zero all fall back to the shipped default;
/// anything shorter than [`MINIMUM_RSS_TARGET_INTERVAL`] is clamped up to it.
pub fn parse_rss_target_interval(raw: Option<&str>) -> std::time::Duration {
    let Some(seconds) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
    else {
        return DEFAULT_RSS_TARGET_INTERVAL;
    };
    std::time::Duration::from_secs(seconds).max(MINIMUM_RSS_TARGET_INTERVAL)
}

/// How often the acquisition worker wakes to consider RSS.
pub fn rss_sync_tick_period() -> std::time::Duration {
    rss_sync_tick_period_for(rss_target_interval(), *RSS_SYNC_TICK)
}

/// The tick never slows below the configured tick — a cadence *longer* than the
/// tick is the scheduler's business, not the worker's — and never outpaces
/// [`MINIMUM_RSS_TARGET_INTERVAL`], so the same floor that stops the scheduler
/// hot-looping an indexer also stops the worker spinning.
fn rss_sync_tick_period_for(
    target_interval: std::time::Duration,
    configured_tick: std::time::Duration,
) -> std::time::Duration {
    target_interval
        .min(configured_tick)
        .max(MINIMUM_RSS_TARGET_INTERVAL)
}

fn normalized_rss_published_at(release: &IndexerSearchResult) -> Option<String> {
    release
        .published_at
        .as_deref()
        .and_then(crate::quality_profile::parse_published_at)
        .map(|published_at| published_at.to_rfc3339())
}

/// Stable identity for a release observed through RSS or reconstructed from a
/// pending row. This deliberately favors indexer-issued ids and the canonical
/// artifact over mutable scoring or parse output.
fn rss_release_identity(release: &IndexerSearchResult) -> String {
    let indexer = release
        .indexer_id
        .as_deref()
        .unwrap_or(release.source.as_str())
        .trim()
        .to_ascii_lowercase();
    if let Some(guid) = release
        .guid
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        return format!("guid:{indexer}:{}", guid.trim().to_ascii_lowercase());
    }
    if let Some(info_hash) = release
        .extra
        .get("info_hash")
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.trim().is_empty())
    {
        return format!("hash:{}", info_hash.trim().to_ascii_lowercase());
    }
    if let Some(source) = release
        .canonical_download_source()
        .map(|(source, _)| source)
        .or_else(|| release.download_url.clone())
        .or_else(|| release.link.clone())
        .filter(|value| !value.trim().is_empty())
    {
        return format!("source:{}", source.trim());
    }
    format!(
        "listing:{indexer}:{}:{}",
        release.title.trim().to_ascii_lowercase(),
        normalized_rss_published_at(release).unwrap_or_else(|| "unknown".to_string())
    )
}

fn rss_listing_identity_prefix(release: &IndexerSearchResult) -> String {
    let indexer = release
        .indexer_id
        .as_deref()
        .unwrap_or(release.source.as_str())
        .trim()
        .to_ascii_lowercase();
    format!(
        "listing:{indexer}:{}:",
        release.title.trim().to_ascii_lowercase()
    )
}

fn rss_coverage_identity(scope: &SubmissionScope) -> String {
    match scope {
        SubmissionScope::Title => "title".to_string(),
        SubmissionScope::Episode { episode_id } => format!("episode:{episode_id}"),
        SubmissionScope::EpisodeSet { episode_ids } => {
            let mut episode_ids = episode_ids.clone();
            episode_ids.sort();
            format!("episodes:{}", episode_ids.join(","))
        }
        SubmissionScope::Collection { collection_id } => format!("collection:{collection_id}"),
        SubmissionScope::SeriesMovie {
            series_movie_link_id,
        } => format!("series-movie:{series_movie_link_id}"),
        SubmissionScope::Orphan => "orphan".to_string(),
    }
}

/// Whether a candidate is a pending row replayed through RSS rather than a
/// fresh indexer listing.
fn rss_candidate_is_reconstructed_pending(candidate: &IndexerSearchResult) -> bool {
    candidate
        .extra
        .get("_rss_reconstructed_pending")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

/// The pending row a replayed candidate was rebuilt from, found by the id the
/// rebuild stamped, so its snapshot survives even when the replay no longer
/// matches the row's scope. Fresh listings keep the matched row.
fn rss_replayed_pending<'a>(
    candidate: &IndexerSearchResult,
    matched_pending: Option<&'a PendingRelease>,
    title_pending: &'a [PendingRelease],
) -> Option<&'a PendingRelease> {
    candidate
        .extra
        .get("_rss_reconstructed_pending_id")
        .and_then(serde_json::Value::as_str)
        .and_then(|id| title_pending.iter().find(|pending| pending.id == id))
        .or(matched_pending)
}

/// The listing snapshot a parked RSS row carries. A fresh listing is a new
/// sighting and parks the snapshot it was scored with; a replayed pending row
/// is not, so it keeps the row's own frozen snapshot (`None` leaves the stored
/// value untouched).
fn rss_park_listing_json(
    candidate: &IndexerSearchResult,
    matched_pending: Option<&PendingRelease>,
    now: DateTime<Utc>,
) -> Option<String> {
    if rss_candidate_is_reconstructed_pending(candidate) {
        matched_pending.and_then(|pending| pending.release_listing_json.clone())
    } else {
        ReleaseListingSnapshot::json_for_candidate(candidate, now)
    }
}

/// The listing snapshot an RSS grab submits: the one the candidate was scored
/// with. A replayed pending row was scored with the row's frozen facts stamped
/// at the scoring instant, which is exactly what a delay-expiry promotion of
/// that row persists. A replay no scoring pass has seen falls back to that
/// promotion snapshot.
fn rss_grab_listing_json(
    candidate: &IndexerSearchResult,
    matched_pending: Option<&PendingRelease>,
    now: DateTime<Utc>,
) -> Option<String> {
    if rss_candidate_is_reconstructed_pending(candidate) {
        candidate.release_listing_json.clone().or_else(|| {
            matched_pending
                .and_then(|pending| ReleaseListingSnapshot::json_for_pending_release(pending, now))
        })
    } else {
        ReleaseListingSnapshot::json_for_candidate(candidate, now)
    }
}

/// Rebuild just enough durable indexer evidence for a pending row to pass
/// through the current parse, scoring, and policy path. Stored scoring and
/// parsed metadata are intentionally not reused after a profile change.
fn pending_release_as_rss_result(pending: &PendingRelease) -> IndexerSearchResult {
    let mut extra = HashMap::new();
    extra.insert(
        "_rss_reconstructed_pending".to_string(),
        serde_json::Value::Bool(true),
    );
    extra.insert(
        "_rss_reconstructed_pending_id".to_string(),
        serde_json::json!(pending.id),
    );
    if let Some(info_hash) = pending.info_hash.as_deref() {
        extra.insert("info_hash".to_string(), serde_json::json!(info_hash));
    }
    if let Some(seeders) = pending.seeders {
        extra.insert("seeders".to_string(), serde_json::json!(seeders));
    }
    if let Some(value) = pending.seed_minimums.min_seed_ratio {
        extra.insert("minimum_seed_ratio".to_string(), serde_json::json!(value));
    }
    if let Some(value) = pending.seed_minimums.min_seed_time_minutes {
        extra.insert(
            "minimum_seed_time_minutes".to_string(),
            serde_json::json!(value),
        );
    }
    if let Some(value) = pending.seed_minimums.season_pack_seed_ratio {
        extra.insert(
            "season_pack_seed_ratio".to_string(),
            serde_json::json!(value),
        );
    }
    if let Some(value) = pending.seed_minimums.season_pack_seed_time_minutes {
        extra.insert(
            "season_pack_seed_time_minutes".to_string(),
            serde_json::json!(value),
        );
    }
    if matches!(pending.source_kind, Some(DownloadSourceKind::MagnetUri))
        && let Some(url) = pending.release_url.as_deref()
    {
        extra.insert("magnet_url".to_string(), serde_json::json!(url));
    }

    let response_attributes = external::restore_announcement(pending, &mut extra);
    IndexerSearchResult {
        http: pending.http_release.clone().map(Box::new),
        indexer_id: pending.indexer_id.clone(),
        source: pending
            .indexer_source
            .clone()
            .unwrap_or_else(|| "pending release".to_string()),
        title: pending.release_title.clone(),
        link: pending.release_url.clone(),
        download_url: pending.release_url.clone(),
        source_kind: pending.source_kind,
        size_bytes: pending.release_size_bytes,
        published_at: pending.published_at.clone(),
        thumbs_up: None,
        thumbs_down: None,
        indexer_languages: None,
        indexer_subtitles: None,
        indexer_grabs: None,
        password_hint: pending.source_password.clone(),
        parsed_release_metadata: None,
        quality_profile_decision: None,
        extra,
        response_attributes,
        guid: pending.release_guid.clone(),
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

fn rss_scopes_overlap(
    left: &SubmissionScope,
    right: &SubmissionScope,
    episodes: &[Episode],
) -> bool {
    if matches!(left, SubmissionScope::Orphan) || matches!(right, SubmissionScope::Orphan) {
        return false;
    }
    match (left, right) {
        (
            SubmissionScope::SeriesMovie {
                series_movie_link_id: left,
            },
            SubmissionScope::SeriesMovie {
                series_movie_link_id: right,
            },
        ) => return left == right,
        (SubmissionScope::SeriesMovie { .. }, _) | (_, SubmissionScope::SeriesMovie { .. }) => {
            return false;
        }
        (SubmissionScope::Title, _) | (_, SubmissionScope::Title) => return true,
        _ => {}
    }
    let episode_ids = |scope: &SubmissionScope| match scope {
        SubmissionScope::Episode { episode_id } => vec![episode_id.clone()],
        SubmissionScope::EpisodeSet { episode_ids } => episode_ids.clone(),
        SubmissionScope::Collection { collection_id } => episodes
            .iter()
            .filter(|episode| episode.collection_id.as_deref() == Some(collection_id))
            .map(|episode| episode.id.clone())
            .collect(),
        SubmissionScope::Title | SubmissionScope::SeriesMovie { .. } | SubmissionScope::Orphan => {
            Vec::new()
        }
    };
    let left = episode_ids(left).into_iter().collect::<HashSet<_>>();
    episode_ids(right).into_iter().any(|id| left.contains(&id))
}

fn rss_pending_counts_for_oldest(status: PendingReleaseStatus) -> bool {
    matches!(
        status,
        PendingReleaseStatus::Waiting
            | PendingReleaseStatus::Standby
            | PendingReleaseStatus::Processing
    )
}

fn rss_pending_can_be_retired(status: PendingReleaseStatus) -> bool {
    matches!(
        status,
        PendingReleaseStatus::Waiting | PendingReleaseStatus::Standby
    )
}

fn rss_pending_is_active(status: PendingReleaseStatus) -> bool {
    matches!(
        status,
        PendingReleaseStatus::Waiting
            | PendingReleaseStatus::Standby
            | PendingReleaseStatus::Processing
            | PendingReleaseStatus::NeedsReview
    )
}

fn rss_pending_matches_candidate(
    pending: &PendingRelease,
    pending_scope: &SubmissionScope,
    candidate: &IndexerSearchResult,
    candidate_scope: &SubmissionScope,
    episodes: &[Episode],
) -> bool {
    pending.release_identity == rss_release_identity(candidate)
        || pending
            .release_guid
            .as_deref()
            .filter(|guid| !guid.trim().is_empty())
            .zip(
                candidate
                    .guid
                    .as_deref()
                    .filter(|guid| !guid.trim().is_empty()),
            )
            .is_some_and(|(pending_guid, candidate_guid)| {
                let pending_indexer = pending
                    .indexer_id
                    .as_deref()
                    .or(pending.indexer_source.as_deref())
                    .unwrap_or_default()
                    .trim();
                let candidate_indexer = candidate
                    .indexer_id
                    .as_deref()
                    .unwrap_or(candidate.source.as_str())
                    .trim();
                pending_guid
                    .trim()
                    .eq_ignore_ascii_case(candidate_guid.trim())
                    && pending_indexer.eq_ignore_ascii_case(candidate_indexer)
            })
        || (pending.release_age_unknown
            && pending.release_identity.starts_with("listing:")
            && rss_listing_identity_prefix(&pending_release_as_rss_result(pending))
                == rss_listing_identity_prefix(candidate)
            && rss_scopes_overlap(candidate_scope, pending_scope, episodes))
}

/// Whether a decision that is not a permanent rejection parks the release
/// as pending instead of dropping it.
fn rss_decision_parks(code: ReleaseAutoDecisionCode) -> bool {
    matches!(
        code,
        ReleaseAutoDecisionCode::PendingDelay
            | ReleaseAutoDecisionCode::MinimumAge
            | ReleaseAutoDecisionCode::ReleaseAgeUnknown
            | ReleaseAutoDecisionCode::DownloadClientUnavailable
    )
}

fn rss_is_permanent_rejection(code: ReleaseAutoDecisionCode) -> bool {
    matches!(
        code,
        ReleaseAutoDecisionCode::QualityBlocked
            | ReleaseAutoDecisionCode::ProtocolDisabled
            | ReleaseAutoDecisionCode::DbBlocklisted
            | ReleaseAutoDecisionCode::CategoryMismatch
            | ReleaseAutoDecisionCode::TitleMismatch
            | ReleaseAutoDecisionCode::EpisodeMismatch
            | ReleaseAutoDecisionCode::EpisodeNotMonitored
            | ReleaseAutoDecisionCode::SubtitlesOnly
            | ReleaseAutoDecisionCode::EpisodicReleaseForMovie
            | ReleaseAutoDecisionCode::TitleYearMismatch
    )
}

fn rss_pending_submission_scope(
    pending: &PendingRelease,
    title: &Title,
    episodes: &[Episode],
    collections: &[Collection],
) -> SubmissionScope {
    let context = crate::release_parser::build_release_parse_context_for_title(
        title,
        episodes,
        Some(title.facet.as_str()),
    );
    let parsed = parse_release_metadata_for_target(&pending.release_title, &context);
    crate::acquisition_coverage::resolve_release_coverage(&parsed, episodes, collections, None)
        .submission_scope_or(&SubmissionScope::Title)
}

fn rss_categories_for_routing_entry(scope_id: &str, entry: &IndexerRoutingEntry) -> Vec<String> {
    if entry.categories.is_empty() {
        default_indexer_routing_categories_for_scope(scope_id)
    } else {
        entry.categories.clone()
    }
}

fn merge_rss_indexer_routing<'a>(
    plans: impl IntoIterator<Item = (&'a str, Option<IndexerRoutingPlan>)>,
) -> Option<IndexerRoutingPlan> {
    let plans: Vec<_> = plans.into_iter().collect();
    if plans.iter().all(|(_, plan)| plan.is_none()) {
        return None;
    }
    let indexer_ids: HashSet<_> = plans
        .iter()
        .filter_map(|(_, plan)| plan.as_ref())
        .flat_map(|plan| plan.entries.keys())
        .collect();
    let mut entries = HashMap::new();
    for indexer_id in indexer_ids {
        let mut target = IndexerRoutingEntry {
            enabled: false,
            categories: Vec::new(),
            priority: 0,
        };
        for (scope, plan) in &plans {
            let entry = plan.as_ref().and_then(|plan| plan.entries.get(indexer_id));
            // Only an explicit exclusion disables this scope. Missing plans and
            // entries inherit its defaults, even if another scope excludes it.
            if entry.is_some_and(|entry| !entry.enabled) {
                continue;
            }
            let priority = entry.map_or_default(|entry| entry.priority);
            target.priority = if target.enabled {
                target.priority.min(priority)
            } else {
                priority
            };
            target.enabled = true;
            target.categories.extend(entry.map_or_else(
                || default_indexer_routing_categories_for_scope(scope),
                |entry| rss_categories_for_routing_entry(scope, entry),
            ));
        }
        target.categories.sort();
        target.categories.dedup();
        entries.insert(indexer_id.clone(), target);
    }
    Some(IndexerRoutingPlan { entries })
}

/// Normalize a title string for fuzzy matching: lowercase, strip non-alphanumeric,
/// collapse whitespace.
pub(crate) fn normalize_for_matching(title: &str) -> String {
    crate::title_matching::canonical_lookup_key(title)
}

#[derive(Clone)]
struct TitleMatchInfo {
    title_id: String,
    year: Option<i32>,
    /// External ids Scryer already holds for this title, so an indexer-asserted
    /// response id can disambiguate a shared canonical key (A2(2)).
    tvdb_id: Option<String>,
    tmdb_id: Option<String>,
    imdb_id: Option<String>,
    anidb_id: Option<String>,
}

#[derive(Clone)]
struct TitleContextCandidate {
    info: TitleMatchInfo,
    evidence: crate::acquisition_release_search::CanonicalTitleEvidence,
    /// The evidence without the names this title holds only as one season's
    /// scene name, for the first pass. `None` when it holds none.
    first_pass_evidence: Option<Box<crate::acquisition_release_search::CanonicalTitleEvidence>>,
}

/// Per-release candidate discovery for the RSS cycle.
///
/// This used to be a bank: every monitored title in an RSS-routed scope, each
/// with its canonical evidence, four indexes over them and a spelling index
/// over every name in the library, assembled once per poll. It now holds a
/// matcher — a repository handle — and the poll's scope test; each release
/// asks the persisted title index for the few titles it could possibly name.
struct TitleContextBank {
    matcher: crate::import_title_resolution::MonitoredTitleMatcher,
    in_scope: Box<dyn Fn(&Title) -> bool + Send + Sync>,
    /// Whether a title's own library routing lets the given indexer, and the
    /// item's categories, supply it. Asked only for a feed item that names
    /// its indexer.
    #[allow(clippy::type_complexity)]
    admits_indexer: Box<dyn Fn(&Title, &str, &[String]) -> bool + Send + Sync>,
}

impl TitleContextBank {
    fn new(
        matcher: crate::import_title_resolution::MonitoredTitleMatcher,
        in_scope: impl Fn(&Title) -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            matcher,
            in_scope: Box::new(in_scope),
            admits_indexer: Box::new(|_, _, _| true),
        }
    }

    fn with_indexer_admission(
        mut self,
        admits_indexer: impl Fn(&Title, &str, &[String]) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.admits_indexer = Box::new(admits_indexer);
        self
    }

    /// Whether a discovered title may be considered for a feed item from
    /// `indexer_id` filed under `categories`.
    fn admits(&self, title: &Title, indexer_id: Option<&str>, categories: &[String]) -> bool {
        title.monitored
            && (self.in_scope)(title)
            && indexer_id
                .is_none_or(|indexer_id| (self.admits_indexer)(title, indexer_id, categories))
    }

    /// The discovered titles as candidates, with the evidence the proof below
    /// needs, read once for the whole set.
    ///
    /// The collision guard stays global: `shared_lookup_keys` is asked of the
    /// whole catalog, because an out-of-scope or unmonitored title is still a
    /// collider, and dropping it would silently turn an ambiguous match into a
    /// confident one.
    async fn candidates(
        &self,
        titles: &[&Title],
        spelling: &Arc<crate::title_matching::relaxed::SpellingCandidates>,
        facts: &crate::acquisition::match_facts::TitleMatchFacts,
    ) -> AppResult<Vec<TitleContextCandidate>> {
        // Discovery read the index, so the proof reads the same names: a cour
        // name lives in the index and on no title row.
        let evidence_titles = self.matcher.evidence_titles(titles).await?;
        let ambiguities = self
            .matcher
            .identity_ambiguities(&evidence_titles.iter().collect::<Vec<_>>())
            .await?;
        Ok(titles
            .iter()
            .zip(&evidence_titles)
            .zip(ambiguities)
            .map(|((title, evidence_title), ambiguity)| {
                TitleContextCandidate::new(title, evidence_title, ambiguity, spelling, facts)
            })
            .collect())
    }
}

impl TitleContextCandidate {
    fn new(
        title: &Title,
        evidence_title: &Title,
        ambiguity: crate::acquisition_release_search::TitleIdentityAmbiguity,
        spelling: &Arc<crate::title_matching::relaxed::SpellingCandidates>,
        facts: &crate::acquisition::match_facts::TitleMatchFacts,
    ) -> Self {
        let alias_seasons = facts.alias_seasons(&title.id);
        let scoped = |alias: &String| {
            facts.season_scoped(
                &title.id,
                &crate::title_matching::canonical_lookup_key(alias),
            )
        };
        let first_pass_evidence = (evidence_title.aliases.iter().any(scoped)).then(|| {
            let mut off = evidence_title.clone();
            off.aliases.retain(|alias| !scoped(alias));
            let mut evidence =
                crate::acquisition_release_search::canonical_title_evidence_with_alias_seasons(
                    &off,
                    &alias_seasons,
                )
                .with_ambiguity(ambiguity.clone().with_spelling_candidates(spelling.clone()));
            if let Some(years) = facts.air_years(&title.id) {
                evidence.episode_release_years.extend(years.iter().copied());
            }
            Box::new(evidence)
        });
        let mut evidence =
            crate::acquisition_release_search::canonical_title_evidence_with_alias_seasons(
                evidence_title,
                &alias_seasons,
            )
            .with_ambiguity(ambiguity.with_spelling_candidates(spelling.clone()));
        // The title's air years join the years the searched path already
        // accepts for its episode.
        if let Some(years) = facts.air_years(&title.id) {
            evidence.episode_release_years.extend(years.iter().copied());
        }
        Self {
            info: TitleMatchInfo {
                title_id: title.id.clone(),
                year: title.year,
                tvdb_id: tvdb_id_from_external_ids(&title.external_ids),
                tmdb_id: tmdb_id_from_external_ids(&title.external_ids),
                imdb_id: imdb_id_from_title(title),
                anidb_id: anidb_id_from_external_ids(&title.external_ids),
            },
            evidence,
            first_pass_evidence,
        }
    }
}

/// Whether a routing plan leaves any indexer able to answer an RSS poll for
/// its scope.
///
/// Mirrors `merge_rss_indexer_routing`: a missing plan, and a plan with no
/// entry for an indexer, inherit the facet defaults and therefore still poll.
/// A scope is only out of RSS when every indexer that could poll it carries an
/// explicit exclusion — which is knowable only against the live indexer set, so
/// an unknown or empty set always keeps the scope in.
fn scope_polls_any_rss_indexer(
    plan: Option<&IndexerRoutingPlan>,
    known_indexers: &[String],
) -> bool {
    let Some(plan) = plan else {
        return true;
    };
    if plan.entries.is_empty() || known_indexers.is_empty() {
        return true;
    }
    known_indexers.iter().any(|indexer_id| {
        plan.entries
            .get(indexer_id)
            .is_none_or(|entry| entry.enabled)
    })
}

/// Whether one library scope's own routing lets `indexer_id` supply its
/// titles over RSS with an item filed under `item_categories`.
///
/// The poll merges every scope's routing, so a feed is fetched when any
/// library enables its indexer. Each title still answers to its own
/// library: only an explicit exclusion there refuses the indexer, and a
/// missing plan or entry inherits the facet defaults, as in
/// `merge_rss_indexer_routing`.
///
/// Categories narrow only where the library names them for this indexer.
/// An item the indexer filed under no category, and a library on the facet
/// defaults (which the poll already requested), are judged on the indexer
/// alone.
fn library_routing_admits_indexer(
    plan: Option<&IndexerRoutingPlan>,
    indexer_id: &str,
    item_categories: &[String],
) -> bool {
    let Some(entry) = plan.and_then(|plan| plan.entries.get(indexer_id)) else {
        return true;
    };
    entry.enabled
        && (entry.categories.is_empty()
            || item_categories.is_empty()
            || item_categories.iter().any(|category| {
                entry.categories.iter().any(|allowed| {
                    crate::catalog::interactive_release_search::scope_filter::category_contains(
                        allowed, category,
                    )
                })
            }))
}

/// The RSS lane's own answer to "which title is this feed item", over the
/// catalog, for tests that need the lane rather than a stand-in for it. The
/// poll builds exactly this bank; only the scope test is simplified, because
/// a test's titles are all in scope.
#[cfg(test)]
pub(crate) async fn match_rss_release_to_catalog_title(
    titles: std::sync::Arc<dyn crate::ports::TitleRepository>,
    release_title: &str,
) -> AppResult<Option<String>> {
    let bank = TitleContextBank::new(
        crate::import_title_resolution::MonitoredTitleMatcher::new(titles),
        |_| true,
    );
    Ok(
        match_release_to_title_context(release_title, &IndexerResponseAttributes::default(), &bank)
            .await?
            .map(|info| info.title_id),
    )
}

/// A bank over an explicitly supplied set of titles. The set is the caller's,
/// never the catalog.
#[cfg(test)]
fn build_title_context_bank(titles: &[Title]) -> TitleContextBank {
    TitleContextBank::new(
        crate::import_title_resolution::MonitoredTitleMatcher::over_titles(titles.to_vec()),
        |_| true,
    )
}

/// Extract the series/movie title portion from a release name by taking
/// everything before the first recognized quality/episode marker.
#[cfg(test)]
fn extract_title_from_release(parsed: &ParsedReleaseMetadata) -> String {
    extract_titles_from_release(parsed)
        .into_iter()
        .next()
        .unwrap_or_default()
}

#[cfg(test)]
fn extract_titles_from_release(parsed: &ParsedReleaseMetadata) -> Vec<String> {
    let mut titles = if parsed.normalized_title_variants.is_empty() {
        vec![parsed.normalized_title.clone()]
    } else {
        parsed.normalized_title_variants.clone()
    };

    if titles.is_empty() {
        titles.push(parsed.normalized_title.clone());
    }

    titles
        .into_iter()
        .map(|title| normalize_for_matching(&title))
        .filter(|title| !title.is_empty())
        .fold(Vec::<String>::new(), |mut acc, value| {
            if !acc.iter().any(|existing| existing == &value) {
                acc.push(value);
            }
            acc
        })
}

/// How many feed items one batched match reads the title index for at once.
/// It bounds the binds per statement and the candidates a pass holds; nothing
/// read for one pass outlives it.
const RSS_MATCH_BATCH_SIZE: usize = 256;

/// One feed item to match: its release name and the indexer's own id
/// assertions for it.
struct ReleaseMatchRequest<'a> {
    release_title: &'a str,
    response_attributes: &'a IndexerResponseAttributes,
    /// The indexer the item came from, when known. A title whose library
    /// routing excludes it is never a candidate.
    indexer_id: Option<&'a str>,
    /// The year the indexer says the item was posted, when it says.
    posted_year: Option<i32>,
}

/// Match an RSS release against monitored titles using real title contexts.
/// Candidates come from exact lookups of the release's context-free anchor
/// keys (plus the indexer's own id assertions) — there is no lexical
/// containment scan to admit junk — and every candidate then faces the full
/// contextual proof in [`crate::acquisition_release_search::match_parsed_release_to_title_evidence`].
/// `response_attributes` carries the indexer's own id assertions so a collision
/// on a shared canonical key can still be resolved (A2(2)).
///
/// This is the batched match with a batch of one, so a single release and a
/// release matched inside an RSS cycle take exactly the same path.
async fn match_release_to_title_context(
    release_title: &str,
    response_attributes: &IndexerResponseAttributes,
    context_bank: &TitleContextBank,
) -> AppResult<Option<TitleMatchInfo>> {
    Ok(match_releases_to_title_context(
        &[ReleaseMatchRequest {
            release_title,
            response_attributes,
            indexer_id: None,
            posted_year: None,
        }],
        context_bank,
    )
    .await?
    .pop()
    .flatten())
}

/// [`match_release_to_title_context`] for every feed item of a cycle,
/// answered in order.
///
/// Matching one item used to cost one round trip per lookup lane and two per
/// candidate, so a cycle paid for each new feed item in turn. Here each lane
/// is read once for a whole batch of items — the key shapes, the asserted
/// ids, the spelling buckets, the spelling candidates' rows, the candidates'
/// index names and their collision keys — and the per-item decision then
/// runs over those answers.
///
/// Every item is still decided on exactly its own evidence: its own
/// discovered titles, admitted in the same lane order, and its own spelling
/// buckets for the collision guard. A batch shares reads, never answers, so
/// an item resolves to the same title, or stays ambiguous, whatever else is
/// in the batch. Nothing read here is kept past the call.
async fn match_releases_to_title_context(
    requests: &[ReleaseMatchRequest<'_>],
    context_bank: &TitleContextBank,
) -> AppResult<Vec<Option<TitleMatchInfo>>> {
    let mut matches = Vec::with_capacity(requests.len());
    for chunk in requests.chunks(RSS_MATCH_BATCH_SIZE) {
        matches.extend(match_release_batch(chunk, context_bank).await?);
    }
    // A release whose parsed title finds no
    // catalog title is tried again under each other name it writes (a
    // trailing `(original title)` aside, each half of a slashed title). Each
    // retry is a whole match with its own proof; the first that holds wins.
    // Round by round, every still-unmatched item's next untried name goes into
    // one batched match, so a feed's retries share reads as its first try did.
    let alternatives = requests
        .iter()
        .zip(&matches)
        .map(|(request, matched)| {
            if matched.is_some() {
                Vec::new()
            } else {
                crate::acquisition_release_search::alt_release_names(request.release_title)
            }
        })
        .collect::<Vec<_>>();
    let mut round = 0;
    loop {
        let mut pending = Vec::<usize>::new();
        let mut retries = Vec::<ReleaseMatchRequest<'_>>::new();
        for (index, request) in requests.iter().enumerate() {
            if matches[index].is_some() {
                continue;
            }
            let Some(alternative) = alternatives[index].get(round) else {
                continue;
            };
            pending.push(index);
            retries.push(ReleaseMatchRequest {
                release_title: alternative.as_str(),
                response_attributes: request.response_attributes,
                indexer_id: request.indexer_id,
                posted_year: request.posted_year,
            });
        }
        if retries.is_empty() {
            break;
        }
        let mut found = Vec::with_capacity(retries.len());
        for chunk in retries.chunks(RSS_MATCH_BATCH_SIZE) {
            found.extend(match_release_batch(chunk, context_bank).await?);
        }
        for (index, found) in pending.into_iter().zip(found) {
            if found.is_some() {
                matches[index] = found;
            }
        }
        round += 1;
    }
    Ok(matches)
}

/// The anchor probes of one release name: every token prefix of each
/// context-free anchor key. A stacked-alias name extracts as one glued title
/// no single key equals, so candidacy probes the prefixes too. Discovery
/// only — each candidate still faces the full anchored proof.
fn anchor_probes(anchors: &[String]) -> Vec<String> {
    let mut probes = Vec::<String>::new();
    for key in anchors {
        let tokens = key.split_whitespace().collect::<Vec<_>>();
        for end in 1..=tokens.len() {
            let probe = tokens[..end].join(" ");
            if !probe.is_empty() && !probes.contains(&probe) {
                probes.push(probe);
            }
        }
    }
    probes
}

/// The ids an indexer asserted for a feed item, in the order discovery
/// admits them.
fn asserted_external_ids(attributes: &IndexerResponseAttributes) -> Vec<(&'static str, &str)> {
    [
        ("tvdb", attributes.tvdb_id.as_deref()),
        ("tmdb", attributes.tmdb_id.as_deref()),
        ("imdb", attributes.imdb_id.as_deref()),
    ]
    .into_iter()
    .filter_map(|(source, asserted_id)| asserted_id.map(|asserted_id| (source, asserted_id)))
    .collect()
}

async fn match_release_batch(
    requests: &[ReleaseMatchRequest<'_>],
    context_bank: &TitleContextBank,
) -> AppResult<Vec<Option<TitleMatchInfo>>> {
    let matcher = &context_bank.matcher;

    // Each name is read without a title in mind once, for discovery and for
    // both passes of its decision.
    let names = requests
        .iter()
        .map(|request| NeutralReleaseName::read(request.release_title))
        .collect::<Vec<_>>();
    let probe_sets = names
        .iter()
        .map(|name| anchor_probes(&name.anchors))
        .collect::<Vec<_>>();
    let asserted = requests
        .iter()
        .map(|request| asserted_external_ids(request.response_attributes))
        .collect::<Vec<_>>();
    // One read per lookup lane for the whole batch.
    let mut shape_titles = matcher
        .titles_naming_key_shapes_batch(&probe_sets)
        .await?
        .into_iter();
    let lookups = asserted.iter().flatten().copied().collect::<Vec<_>>();
    let mut external_titles = matcher
        .monitored_titles_by_external_ids(&lookups)
        .await?
        .into_iter();
    let anchor_sets = names
        .iter()
        .map(|name| name.spelling_forms.as_slice())
        .collect::<Vec<_>>();
    let spellings = matcher
        .spelling_candidates_batch(&anchor_sets, None)
        .await?;
    let spelling_id_sets = spellings
        .iter()
        .zip(&names)
        .map(|(spelling, name)| spelling.candidates(&name.spelling_forms, None))
        .collect::<Vec<_>>();
    let mut spelling_ids = Vec::<String>::new();
    let mut requested = HashSet::<&str>::new();
    for id in spelling_id_sets.iter().flatten() {
        if requested.insert(id.as_str()) {
            spelling_ids.push(id.clone());
        }
    }
    let spelling_titles = matcher.titles_by_ids(&spelling_ids).await?;

    // Each item admits its own titles, lane by lane, exactly as it would
    // alone: key shapes, then the asserted ids, then spelling.
    let mut discovered_sets = Vec::with_capacity(requests.len());
    for (index, asserted_ids) in asserted.iter().enumerate() {
        let indexer_id = requests[index].indexer_id;
        let categories = &requests[index].response_attributes.categories;
        let mut discovered = Vec::<Title>::new();
        let mut seen = HashSet::<String>::new();
        let mut admit = |titles: Vec<Title>, discovered: &mut Vec<Title>| {
            for title in titles {
                if context_bank.admits(&title, indexer_id, categories)
                    && seen.insert(title.id.clone())
                {
                    discovered.push(title);
                }
            }
        };
        admit(shape_titles.next().unwrap_or_default(), &mut discovered);
        for _ in asserted_ids {
            admit(external_titles.next().unwrap_or_default(), &mut discovered);
        }
        admit(
            spelling_titles
                .iter()
                .filter(|title| spelling_id_sets[index].contains(&title.id))
                .cloned()
                .collect(),
            &mut discovered,
        );
        discovered_sets.push(discovered);
    }

    // Every item's candidates face the proof on the index's names and the
    // global collision guard, both read once for the batch.
    let discovered = discovered_sets
        .iter()
        .enumerate()
        .flat_map(|(index, titles)| titles.iter().map(move |title| (index, title)))
        .collect::<Vec<_>>();
    let evidence_titles = matcher
        .evidence_titles(
            &discovered
                .iter()
                .map(|(_, title)| *title)
                .collect::<Vec<_>>(),
        )
        .await?;
    let ambiguities = matcher
        .identity_ambiguities(&evidence_titles.iter().collect::<Vec<_>>())
        .await?;
    let facts = matcher
        .match_facts(
            &discovered
                .iter()
                .map(|(_, title)| *title)
                .collect::<Vec<_>>(),
        )
        .await?;
    let mut candidate_sets = vec![Vec::<TitleContextCandidate>::new(); requests.len()];
    for (((index, title), evidence_title), ambiguity) in
        discovered.iter().zip(&evidence_titles).zip(ambiguities)
    {
        candidate_sets[*index].push(TitleContextCandidate::new(
            title,
            evidence_title,
            ambiguity,
            &spellings[*index],
            &facts,
        ));
    }

    Ok(requests
        .iter()
        .zip(&names)
        .zip(candidate_sets)
        .map(|((request, name), candidates)| {
            decide_release_in_two_passes(
                request.release_title,
                name,
                request.response_attributes,
                &candidates,
                &facts,
                request.posted_year,
            )
        })
        .collect())
}

/// Words that mark a series or pack release.
const PACK_WORDS: &[&str] = &[
    "complete",
    "completa",
    "complet",
    "komplett",
    "series",
    "serie",
    "season",
    "saison",
    "temporada",
    "staffel",
    "stagione",
    "episodes",
    "collection",
    "batch",
    "integrale",
];

/// The folded text of each `(…)`, `[…]` and `（…）` group in the name that
/// `keep` accepts.
fn bracketed_texts(
    release_title: &str,
    fold: impl Fn(&str) -> String,
    keep: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut bracketed = Vec::new();
    for (open, close) in [('(', ')'), ('[', ']'), ('（', '）')] {
        let mut rest = release_title;
        while let Some(at) = rest.find(open) {
            let after = &rest[at + open.len_utf8()..];
            let Some(end) = after.find(close) else {
                break;
            };
            let text = fold(&after[..end]);
            if keep(&text) {
                bracketed.push(text);
            }
            rest = &after[end + close.len_utf8()..];
        }
    }
    bracketed
}

/// One candidate as a decision pass sees it: the title and the evidence that
/// pass weighs.
#[derive(Clone, Copy)]
struct CandidateView<'a> {
    info: &'a TitleMatchInfo,
    evidence: &'a crate::acquisition_release_search::CanonicalTitleEvidence,
}

/// One release's decision over its own candidates, in the two passes every
/// path takes: first as if no title held the season-scoped scene names it
/// matched on, then, when that finds no title, with those names counted.
fn decide_release_in_two_passes(
    release_title: &str,
    name: &NeutralReleaseName,
    response_attributes: &IndexerResponseAttributes,
    candidates: &[TitleContextCandidate],
    facts: &crate::acquisition::match_facts::TitleMatchFacts,
    posted_year: Option<i32>,
) -> Option<TitleMatchInfo> {
    // One order on every run: the decision walks candidates in catalog id
    // order, so equal evidence is settled by the lower id, never by the order
    // discovery happened to return them in.
    let mut ordered = candidates.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| left.info.title_id.cmp(&right.info.title_id));
    // The first pass differs from the second only through a title's
    // first-pass evidence, a parse-context alias that carries a season, or a
    // season-scoped name a title holds. Without any of them the two passes
    // weigh the same inputs, so the second alone gives the answer.
    let first_pass_differs = ordered.iter().any(|candidate| {
        candidate.first_pass_evidence.is_some()
            || candidate
                .evidence
                .parse_context
                .aliases
                .iter()
                .any(|alias| alias.season.is_some())
            || facts.holds_season_scoped(&candidate.info.title_id)
    });
    if first_pass_differs {
        // The first pass sees each title without the names it holds only as
        // one season's scene name.
        let first = ordered
            .iter()
            .map(|candidate| CandidateView {
                info: &candidate.info,
                evidence: candidate
                    .first_pass_evidence
                    .as_deref()
                    .unwrap_or(&candidate.evidence),
            })
            .collect::<Vec<_>>();
        let found = decide_release_match(
            release_title,
            name,
            response_attributes,
            &first,
            facts,
            true,
            posted_year,
        );
        if found.is_some() {
            return found;
        }
    }
    let second = ordered
        .iter()
        .map(|candidate| CandidateView {
            info: &candidate.info,
            evidence: &candidate.evidence,
        })
        .collect::<Vec<_>>();
    decide_release_match(
        release_title,
        name,
        response_attributes,
        &second,
        facts,
        false,
        posted_year,
    )
}

/// One release's decision over its own candidates: the year gate, the
/// anchored proof, the key-specificity ranking and the collision guard.
fn decide_release_match(
    release_title: &str,
    name: &NeutralReleaseName,
    response_attributes: &IndexerResponseAttributes,
    candidates: &[CandidateView<'_>],
    facts: &crate::acquisition::match_facts::TitleMatchFacts,
    first_pass: bool,
    posted_year: Option<i32>,
) -> Option<TitleMatchInfo> {
    if candidates.is_empty() {
        return None;
    }

    let mut best: Option<(&TitleMatchInfo, i32, bool)> = None;
    // Accepted candidates in loop order: (info, score, disambiguated, year-elided
    // shape). `best` is picked from them after the loop, with the same rule the
    // loop used to apply inline.
    let mut accepted: Vec<(&TitleMatchInfo, i32, bool, Option<String>)> = Vec::new();
    // Ordered by key and title id: when several keys collide the first in key
    // order is the one reported, the same on every run.
    let mut titles_per_matched_key: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    // On a name with episode numbering
    // (neutral parse), a movie candidate yields to an accepted series or anime
    // candidate: it is neither winner nor rival.
    let episodic_name = name.parsed.episode.is_some();
    // Movie candidates seen; on a name with episode numbering they yield after
    // the loop to an accepted series or anime candidate (they are not skipped outright:
    // the catalog holds some episodic works as movies).
    let mut movie_ids: HashSet<&str> = HashSet::new();
    // Each accepted candidate's matched key.
    let mut accepted_keys: HashMap<&str, String> = HashMap::new();
    // Each accepted candidate's facet.
    let mut facet_of: HashMap<&str, &str> = HashMap::new();
    // Every title that matched the
    // name, before any later drop.
    let mut matched_pool: Vec<&str> = Vec::new();
    // Each accepted title's names.
    let mut names_of: HashMap<&str, &[crate::title_matching::relaxed::SpellingName]> =
        HashMap::new();
    let mut tolerated_ids: HashSet<&str> = HashSet::new();
    // Bookkeeping.
    let mut main_name_ids: HashSet<&str> = HashSet::new();
    let mut id_agreed_ids: HashSet<&str> = HashSet::new();
    // Candidates with another of their own names present in the release as
    // whole words (`kettlebo` beside `copper drum`): they never yield the key.
    let mut second_name_ids: HashSet<&str> = HashSet::new();
    let release_words = format!(
        " {} ",
        crate::title_matching::canonical_lookup_key(release_title)
    );
    let release_year = name.parsed.year;
    // Each candidate's latest air year.
    let mut latest_air_year: HashMap<&str, i32> = HashMap::new();
    for candidate in candidates {
        if let Some(year) = candidate.evidence.episode_release_years.iter().max() {
            latest_air_year.insert(candidate.info.title_id.as_str(), *year);
        }
        if !crate::acquisition_release_search::evidence_has_episodes(candidate.evidence) {
            movie_ids.insert(candidate.info.title_id.as_str());
        }
        // The target-biased parse supplies year/projection semantics (it knows
        // when a year token is part of the title, as in `Signal Runner 2049`);
        // identity still anchors on the context-free extraction inside
        // `match_parsed_release_to_title_evidence`.
        // The first pass reads the name without the seasons scene names
        // stand for.
        // A parse against the candidate's own context is kept for the
        // contextual proof, which reads the name against that same context.
        let (parsed, target_analysis) = if first_pass
            && candidate
                .evidence
                .parse_context
                .aliases
                .iter()
                .any(|alias| alias.season.is_some())
        {
            let mut context = candidate.evidence.parse_context.clone();
            for alias in &mut context.aliases {
                alias.season = None;
            }
            (
                parse_release_metadata_for_target(release_title, &context),
                None,
            )
        } else {
            let analysis =
                crate::analyze_release_for_target(release_title, &candidate.evidence.parse_context);
            (
                crate::quality::release_parser::project_analysis(release_title, &analysis),
                Some(analysis),
            )
        };
        // A candidate let through only by year tolerance.
        let mut year_tolerated = false;
        // A year range in the name that covers
        // a series' catalog year is that year (`Медный фонарь (2017-2024)`).
        let range_covers =
            crate::acquisition_release_search::evidence_has_episodes(candidate.evidence)
                && candidate.info.year.is_some_and(|title_year| {
                    crate::acquisition_release_search::name_year_range(release_title)
                        .is_some_and(|(start, end)| start <= title_year && title_year <= end)
                });
        if let (Some(parsed_year), Some(title_year)) = (parsed.year, candidate.info.year)
            && parsed_year != title_year
            && !range_covers
            // A year some episode aired in also passes.
            && !candidate.evidence.episode_release_years.contains(&parsed_year)
        {
            // Past the closed window (one year after the last catalog air
            // year), a name that points at season one is a remake, not a
            // later season.
            let s1_blocks = crate::acquisition_release_search::season_one_remake(
                parsed_year,
                &parsed,
                candidate.evidence,
                candidate.info.year,
            );
            if s1_blocks
                || !crate::acquisition_release_search::name_year_tolerated(
                    parsed_year,
                    candidate.evidence,
                )
            {
                continue;
            }
            year_tolerated = true;
        }
        let asserted_ids = crate::acquisition_release_search::strict_external_id_agreement(
            response_attributes,
            candidate.info.tvdb_id.as_deref(),
            candidate.info.tmdb_id.as_deref(),
            candidate.info.imdb_id.as_deref(),
            candidate.info.anidb_id.as_deref(),
        );
        let Some(mut evidence_match) =
            crate::acquisition_release_search::match_parsed_release_with_target_analysis(
                &parsed,
                name,
                candidate.evidence,
                asserted_ids,
                target_analysis
                    .as_ref()
                    .filter(|_| parsed.raw_title == release_title),
            )
        else {
            continue;
        };
        // A movie accepted only by the
        // exact-unique fallback is refused when the name carries episode
        // numbering, or when another candidate holds a longer key that also
        // heads the name (`Quill` against `Quill x Harbor ...`).
        if evidence_match.exact_unique {
            let anchors = &name.anchors;
            let own_words = evidence_match.matched_key.split_whitespace().count();
            // An anchor is cut at a few words, so a longer key also heads the
            // name when the cut anchor is itself longer than the matched key
            // and begins that key (`the lamp we` against `the lamp we lit at dusk ...`).
            let heads = |key: &str| {
                let head = format!("{key} ");
                anchors.iter().any(|anchor| {
                    anchor == key
                        || anchor.starts_with(&head)
                        || (anchor.split_whitespace().count() > own_words
                            && key.starts_with(&format!("{anchor} ")))
                })
            };
            let longer_elsewhere = candidates.iter().any(|other| {
                other.info.title_id != candidate.info.title_id
                    && other
                        .evidence
                        .lookup_keys
                        .iter()
                        .any(|key| key.split_whitespace().count() > own_words && heads(key))
            });
            if longer_elsewhere || episodic_name {
                continue;
            }
        }
        if range_covers && evidence_match.requires_external_id {
            evidence_match.requires_external_id = false;
            evidence_match.year_corroborated = true;
        }
        // A bracketed part of the name is
        // exactly another of this title's own names, and no other candidate
        // holds that name (`Kettle Vale (銅壶)`: 銅壶 is the 2008 anime's name). That
        // second name stands in for the external id the key alone needs.
        if evidence_match.requires_external_id {
            let fold = |text: &str| -> String {
                let bare = text
                    .trim_end()
                    .strip_suffix(')')
                    .and_then(|head| head.rfind('(').map(|at| &head[..at]))
                    .filter(|head| !head.trim().is_empty())
                    .unwrap_or(text);
                bare.to_lowercase()
                    .chars()
                    .filter(|ch| ch.is_alphanumeric())
                    .collect()
            };
            let bracketed = bracketed_texts(release_title, fold, |text| !text.is_empty());
            let key = fold(&evidence_match.matched_key);
            let own_hit = candidate
                .evidence
                .spelling_identity
                .names
                .iter()
                .map(|name| fold(&name.raw))
                .find(|text| !text.is_empty() && *text != key && bracketed.contains(text));
            if let Some(text) = own_hit
                && !candidates.iter().any(|other| {
                    other.info.title_id != candidate.info.title_id
                        && other
                            .evidence
                            .spelling_identity
                            .names
                            .iter()
                            .any(|name| fold(&name.raw) == text)
                })
            {
                evidence_match.requires_external_id = false;
            }
        }
        // A name this candidate holds only as
        // one season's scene name (the `Lantern Squadron` entry's name for its 48th
        // season) is evidence for that season, never a rival to a title that
        // holds the same name as its own. Against such a holder it stands only
        // when the release writes, outside the name itself, the season the
        // scene name stands for.
        if facts.season_scoped(&candidate.info.title_id, &evidence_match.matched_key) {
            let key = evidence_match.matched_key.as_str();
            let contested =
                candidates.iter().any(|other| {
                    other.info.title_id != candidate.info.title_id
                        && !facts.season_scoped(&other.info.title_id, key)
                        && other.evidence.spelling_identity.names.iter().any(|name| {
                            crate::title_matching::canonical_lookup_key(&name.raw) == key
                        })
                });
            let season_word = |word: &str| {
                word.chars().any(|ch| ch.is_ascii_digit())
                    || matches!(
                        word,
                        "season"
                            | "saison"
                            | "staffel"
                            | "temporada"
                            | "cour"
                            | "part"
                            | "ii"
                            | "iii"
                            | "iv"
                            | "v"
                            | "vi"
                    )
            };
            let key_states_season = key.split_whitespace().any(season_word);
            let scoped_season = facts.alias_season(&candidate.info.title_id, key);
            let written_season = name
                .parsed
                .episode
                .as_ref()
                .and_then(|episode| episode.season);
            let confirmed =
                !key_states_season && scoped_season.is_some() && written_season == scoped_season;
            if !confirmed && (contested || first_pass) {
                continue;
            }
        }
        // The target parse read a season out
        // of one of this title's own season names (`Kettlegoku 2nd Season`),
        // leaving a shorter key that needs an indexer id. The release writes
        // that whole season name: it names this title as fully as its own name.
        if evidence_match.requires_external_id {
            let prefix = format!("{} ", evidence_match.matched_key);
            if facts
                .alias_season_keys(&candidate.info.title_id)
                .into_iter()
                .any(|full| {
                    full.starts_with(&prefix) && release_words.contains(&format!(" {full} "))
                })
            {
                evidence_match.requires_external_id = false;
            }
        }

        // The matched key's specificity ranks colliding candidates: a longer
        // key names the release more precisely than a shared bare key. Score
        // the year-stripped shape — a year-suffixed twin (`HarborTales (2017)`)
        // is not more specific than its bare twin when the release itself
        // carries no year, and an undisambiguated twin tie must keep the
        // deterministic title-id winner so ambiguity parking downstream has a
        // stable subject.
        let key_score = i32::try_from(
            crate::import_title_resolution::strip_trailing_year_key(&evidence_match.matched_key)
                .split_whitespace()
                .count(),
        )
        .unwrap_or(i32::MAX / 10)
            * 10;
        let external_id_agreement = external_id_agreement(
            response_attributes,
            candidate.info.tvdb_id.as_deref(),
            candidate.info.tmdb_id.as_deref(),
            candidate.info.imdb_id.as_deref(),
            candidate.info.anidb_id.as_deref(),
        );
        let refused = evidence_match.requires_external_id && external_id_agreement != Some(true);
        // A refused candidate is no rival.
        if !refused {
            titles_per_matched_key
                .entry(evidence_match.matched_key.clone())
                .or_default()
                .insert(candidate.info.title_id.as_str());
        }
        if refused {
            continue;
        }
        // The key matched only because the
        // title's own trailing year was elided (`Copper Vale (2023)` read from a
        // name that writes no 2023).
        // The year the matched key ends
        // in counts as the twin's year when the catalog has none.
        let twin_year = candidate.info.year.or_else(|| {
            let (_, tail) = evidence_match.matched_key.rsplit_once(' ')?;
            (tail.len() == 4 && tail.chars().all(|ch| ch.is_ascii_digit()))
                .then(|| tail.parse::<i32>().ok())
                .flatten()
                .filter(|year| (1900..=2100).contains(year))
        });
        let elided_shape = twin_year.and_then(|year| {
            (!evidence_match.id_corroborated
                && parsed.year != Some(year)
                && evidence_match.matched_key.ends_with(&format!(" {year}")))
            .then(|| {
                crate::import_title_resolution::strip_trailing_year_key(&evidence_match.matched_key)
                    .to_string()
            })
        });
        let main_name = evidence_match.matched_key == candidate.evidence.canonical_key
            || evidence_match.matched_key
                == crate::import_title_resolution::strip_trailing_year_key(
                    &candidate.evidence.canonical_key,
                );
        // A name with no year at
        // all also lets a main-name owner take the key (`The Valley Copper Style`).
        if main_name
            && ((release_year.is_some() && release_year == candidate.info.year)
                || (release_year.is_none()
                    && !release_words
                        .split(&format!(" {} ", evidence_match.matched_key))
                        .skip(1)
                        .any(|rest| {
                            rest.split_whitespace().next().is_some_and(|word| {
                                word.len() <= 2 && word.chars().all(|ch| ch.is_ascii_digit())
                            })
                        })))
        {
            main_name_ids.insert(candidate.info.title_id.as_str());
        }
        if candidate.evidence.lookup_keys.iter().any(|key| {
            *key != evidence_match.matched_key
                && !evidence_match.matched_key.contains(key.as_str())
                && !key.contains(evidence_match.matched_key.as_str())
                && release_words.contains(&format!(" {key} "))
        }) {
            second_name_ids.insert(candidate.info.title_id.as_str());
        }
        if external_id_agreement == Some(true) || evidence_match.id_corroborated {
            id_agreed_ids.insert(candidate.info.title_id.as_str());
        }
        accepted_keys.insert(
            candidate.info.title_id.as_str(),
            evidence_match.matched_key.clone(),
        );
        let disambiguated = candidate_presents_identity_disambiguator(
            candidate.evidence,
            &CandidateTitleMatch {
                evidence_match: Some(evidence_match),
            },
            external_id_agreement,
        );

        let year_bonus = i32::from(parsed.year.is_some() && parsed.year == candidate.info.year) * 8;
        let parser_bonus = (parsed.parse_confidence * 10.0).round() as i32;
        let score = key_score + year_bonus + parser_bonus;

        // A disambiguated candidate outranks an undisambiguated one outright:
        // an indexer-asserted id or a unique alias names the show, while the
        // score is only a lexical guess that both colliding titles earn equally.
        if year_tolerated {
            tolerated_ids.insert(candidate.info.title_id.as_str());
        }
        facet_of.insert(
            candidate.info.title_id.as_str(),
            candidate.evidence.spelling_identity.facet.as_str(),
        );
        matched_pool.push(candidate.info.title_id.as_str());
        names_of.insert(
            candidate.info.title_id.as_str(),
            candidate.evidence.spelling_identity.names.as_slice(),
        );
        accepted.push((candidate.info, score, disambiguated, elided_shape));
    }
    // The name writes a year that exactly one
    // accepted title has; it outranks a longer key (`Tong Hu Lanjing (2019)`:
    // the 2019 film, not the 2011 series).
    // Two holds: a film of the year does not take a name from a
    // series that aired that year (`Quill.Harbor.Final.Season.Part.2.2022`:
    // the 2013 series' last season, not the 2022 film). A name that writes a
    // second year, which another accepted title has (`Lantern Mask (1984 &
    // 2005)`), names more than one entry, so its parsed year chooses nothing.
    if let Some(year) = release_year {
        let dated: Vec<usize> = accepted
            .iter()
            .enumerate()
            .filter(|(_, (info, _, _, _))| info.year == Some(year))
            .map(|(at, _)| at)
            .collect();
        let held = dated.len() == 1
            && {
                let only = &accepted[dated[0]].0;
                // Spacing aside (`tong hu lan jing` is `tonghu lanjing`).
                let words_of = |id: &str| {
                    accepted_keys
                        .get(id)
                        .map(|key| key.chars().filter(|ch| !ch.is_whitespace()).count())
                        .unwrap_or(0)
                };
                let series_aired = movie_ids.contains(only.title_id.as_str())
                    && accepted.iter().any(|(info, _, _, _)| {
                        info.title_id != only.title_id
                            && !movie_ids.contains(info.title_id.as_str())
                            && facts.air_years(info.title_id.as_str()).is_some_and(|years| years.contains(&year))
                            // ... on a longer name of its own than the film's, spacing aside
                            // (`quill harbor final season part 2`), not on
                            // the shared name alone (`Tong Hu Lanjing (2019)`).
                            && words_of(info.title_id.as_str()) > words_of(only.title_id.as_str())
                    });
                let written_years: BTreeSet<i32> = release_title
                    .split(|ch: char| !ch.is_ascii_digit())
                    .filter(|token| token.len() == 4)
                    .filter_map(|token| token.parse::<i32>().ok())
                    .filter(|other| (1900..=2100).contains(other) && *other != year)
                    .collect();
                let second_year = accepted.iter().any(|(info, _, _, _)| {
                    info.title_id != only.title_id
                        && info
                            .year
                            .is_some_and(|other| written_years.contains(&other))
                });
                series_aired || second_year
            };
        if !held && let [only] = dated.as_slice() {
            let top = accepted
                .iter()
                .map(|(_, score, _, _)| *score)
                .max()
                .unwrap_or(0);
            if accepted[*only].1 < top {
                accepted[*only].1 = top + 1;
            }
        }
    }
    // A release that names a season and
    // episode and also writes that episode's title (`The.Shoal.S01E12.The.Lantern.Sub`)
    // names the series whose episode carries that title. When exactly one
    // accepted series has the title for a named episode, it is the match,
    // before any later rule drops or prefers a same-name sibling.
    if accepted.len() >= 2 {
        let parsed = &name.parsed;
        if let Some(episode) = parsed.episode.as_ref()
            && let Some(season) = episode.season
            && !episode.episode_numbers.is_empty()
        {
            let release_plain: String = format!(
                " {} ",
                release_title
                    .to_lowercase()
                    .chars()
                    .filter(|ch| !matches!(ch, '\'' | '\u{2019}'))
                    .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
                    .collect::<String>()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            );
            let generic = |text: &str| {
                text.split_whitespace().count() < 2 && text.chars().count() < 8
                    || matches!(
                        text.split_whitespace().next(),
                        Some("episode" | "tba" | "tbd" | "part" | "chapter")
                    )
            };
            let mut named: Vec<&TitleMatchInfo> = Vec::new();
            // Titles named in full, not only with the leading
            // article dropped (`An Iron Gate` written, `The Iron Gate` on file).
            let mut named_full: Vec<&TitleMatchInfo> = Vec::new();
            for (info, _, _, _) in &accepted {
                if named.iter().any(|seen| seen.title_id == info.title_id) {
                    continue;
                }
                // An episode titled with the show's own name
                // (`Bramble` for episode 7 of `Bramble (1987)`) names nothing
                // beyond the key; a leading article may be left out of the name
                // (`Lamps.Of.Change` for `The Lamps of Change`).
                let own_key = accepted_keys.get(info.title_id.as_str()).map(|key| {
                    format!(
                        " {} ",
                        crate::import_title_resolution::strip_trailing_year_key(key).trim()
                    )
                });
                let hit = episode.episode_numbers.iter().any(|number| {
                    facts
                        .episode_title(info.title_id.as_str(), season, *number)
                        .is_some_and(|text| {
                            if generic(text) {
                                return false;
                            }
                            if own_key
                                .as_deref()
                                .is_some_and(|key| key.contains(&format!(" {text} ")))
                            {
                                return false;
                            }
                            let bare = ["the ", "a ", "an "]
                                .iter()
                                .find_map(|article| text.strip_prefix(article))
                                .unwrap_or(text);
                            release_plain.contains(&format!(" {text} "))
                                || (bare != text
                                    && bare.split_whitespace().count() >= 2
                                    && release_plain.contains(&format!(" {bare} ")))
                        })
                });
                if hit {
                    named.push(info);
                    let full = episode.episode_numbers.iter().any(|number| {
                        facts
                            .episode_title(info.title_id.as_str(), season, *number)
                            .is_some_and(|text| {
                                !generic(text) && release_plain.contains(&format!(" {text} "))
                            })
                    });
                    if full {
                        named_full.push(info);
                    }
                }
            }
            if named.len() >= 2
                && let [only] = named_full.as_slice()
            {
                return Some((*only).clone());
            }
            if let [only] = named.as_slice() {
                return Some((*only).clone());
            }
        }
    }
    if episodic_name
        && accepted
            .iter()
            .any(|(info, _, _, _)| !movie_ids.contains(info.title_id.as_str()))
    {
        // A movie whose matched key
        // runs on past an accepted series or anime candidate's key (`kettlepaw
        // ova` against `kettlepaw`) names the release more precisely and stays.
        let series_keys: Vec<&String> = accepted
            .iter()
            .filter(|(info, _, _, _)| !movie_ids.contains(info.title_id.as_str()))
            .filter_map(|(info, _, _, _)| accepted_keys.get(info.title_id.as_str()))
            .collect();
        let dropped: HashSet<String> = movie_ids
            .iter()
            .filter(|id| {
                !(accepted_keys.get(**id).is_some_and(|movie_key| {
                    series_keys
                        .iter()
                        .all(|series_key| movie_key.starts_with(&format!("{series_key} ")))
                }))
            })
            .map(|id| (*id).to_string())
            .collect();
        accepted.retain(|(info, _, _, _)| !dropped.contains(&info.title_id));
        for ids in titles_per_matched_key.values_mut() {
            ids.retain(|id| !dropped.contains(*id));
        }
    }
    // A candidate let through only by
    // the tolerance yields to an accepted candidate whose year did not conflict;
    // it is neither winner nor rival.
    if !tolerated_ids.is_empty()
        && accepted
            .iter()
            .any(|(info, _, _, _)| !tolerated_ids.contains(info.title_id.as_str()))
    {
        let dropped: HashSet<String> = tolerated_ids.iter().map(|id| (*id).to_string()).collect();
        accepted.retain(|(info, _, _, _)| !dropped.contains(&info.title_id));
        for ids in titles_per_matched_key.values_mut() {
            ids.retain(|id| !dropped.contains(*id));
        }
    }
    // A year-elided match yields to a candidate
    // that matched the bare shape as written; it is neither winner nor rival.
    {
        let bare = accepted
            .iter()
            .filter(|(_, _, _, elided)| elided.is_none())
            .map(|(info, _, _, _)| info.title_id.as_str())
            .collect::<HashSet<_>>();
        // A bare-shape title whose last
        // episode aired before the twin's year ended before the twin began, so
        // it does not take a yearless name from the twin.
        let dropped = accepted
            .iter()
            .filter(|(info, _, _, elided)| {
                elided.as_deref().is_some_and(|shape| {
                    titles_per_matched_key.get(shape).is_some_and(|ids| {
                        ids.iter().any(|id| {
                            bare.contains(id)
                                && (info.year.is_none_or(|twin_year| {
                                    latest_air_year
                                        .get(id)
                                        .is_none_or(|last| *last >= twin_year)
                                }))
                        })
                    })
                })
            })
            .map(|(info, _, _, _)| info.title_id.clone())
            .collect::<HashSet<_>>();
        if !dropped.is_empty() {
            accepted.retain(|(info, _, _, _)| !dropped.contains(&info.title_id));
            for ids in titles_per_matched_key.values_mut() {
                ids.retain(|id| !dropped.contains(*id));
            }
        }
    }
    // A name that writes a year and carries
    // no season, episode, absolute number or pack mark reads as a film. When
    // exactly one film of that year and one or more series share the matched
    // key, the series give way (`Copper.Revenants.2021.SUBFRENCH.720p.WEB`:
    // the 2021 live-action film, not the 2021 anime).
    if release_year.is_some()
        && !crate::acquisition_release_search::neutral_is_episodic(&name.parsed)
        // A written episode range or
        // dashed episode number the parser missed is not a film's shape.
        && !(crate::acquisition_release_search::written_episode_range(release_title))
        // A name that says OVA is not a film's shape.
        && !(release_words.split_whitespace().any(|word| matches!(word, "ova" | "oav" | "ovas" | "oad")))
        // A pack word reads as a series release (`Ember Ledger [2006] COMPLETE (Series+…)`).
        && !release_words.split_whitespace().any(|word| PACK_WORDS.contains(&word))
    {
        let mut dropped: HashSet<String> = HashSet::new();
        for ids in titles_per_matched_key.values() {
            let films: Vec<&str> = ids
                .iter()
                .copied()
                .filter(|id| movie_ids.contains(id))
                .filter(|id| {
                    accepted
                        .iter()
                        .any(|(info, _, _, _)| info.title_id == *id && info.year == release_year)
                })
                .collect();
            if films.len() == 1
                && ids
                    .iter()
                    .all(|id| *id == films[0] || !movie_ids.contains(id))
                && !ids
                    .iter()
                    .any(|id| *id != films[0] && id_agreed_ids.contains(id))
            {
                dropped.extend(
                    ids.iter()
                        .filter(|id| **id != films[0])
                        .map(|id| id.to_string()),
                );
            }
        }
        if !dropped.is_empty() {
            accepted.retain(|(info, _, _, _)| !dropped.contains(&info.title_id));
            for ids in titles_per_matched_key.values_mut() {
                ids.retain(|id| !dropped.contains(*id));
            }
        }
    }
    // As Radarr and Sonarr do, a title
    // whose own main name is the matched key owns that key against titles that
    // reached it only through an alias; an indexer id still overrides.
    {
        let mut owners: HashMap<String, &str> = HashMap::new();
        let (fit_seasons, fit_top): (Vec<u32>, Option<u32>) = name
            .parsed
            .episode
            .as_ref()
            .map(|episode| {
                let mut seasons = episode.season_numbers.clone();
                if seasons.is_empty() {
                    seasons.extend(episode.season);
                }
                (seasons, episode.episode_numbers.iter().max().copied())
            })
            .unwrap_or_default();
        // A name that writes an anime-only mark
        // (`OVA`, `OAD`, the `AT-X` or `BS11` broadcast) does not let a non-anime
        // owner take the key from an anime title that reached it by alias.
        let anime_mark = [" ova ", " oad ", " at x ", " bs11 "]
            .iter()
            .any(|mark| release_words.contains(mark));
        let anime = |id: &str| {
            facet_of
                .get(id)
                .and_then(|facet| crate::facet_definition_by_id(facet))
                .is_some_and(|facet| facet.has_anime_entries)
        };
        for (key, ids) in &titles_per_matched_key {
            let mains: Vec<&str> = ids
                .iter()
                .copied()
                .filter(|id| main_name_ids.contains(id))
                .collect();
            if anime_mark
                && mains.len() == 1
                && facet_of.contains_key(mains[0])
                && !anime(mains[0])
                && ids.iter().any(|id| *id != mains[0] && anime(id))
            {
                continue;
            }
            if mains.len() == 1
                && ids.len() >= 2
                && !ids
                    .iter()
                    .any(|id| *id != mains[0] && id_agreed_ids.contains(id))
            {
                // With a season or
                // episode in the name, the owner must fit it; a sibling that
                // alone fits takes the key instead; otherwise nobody owns it.
                if !fit_seasons.is_empty() {
                    let fits = |id: &str| facts.season_fit(id, &fit_seasons, fit_top);
                    let owner_fits = fits(mains[0]);
                    // Every matched title counts, including one a later step
                    // dropped (a year twin), so a sibling owns the key only
                    // when nothing else that matched fits.
                    let others: Vec<&str> = matched_pool
                        .iter()
                        .copied()
                        .filter(|id| *id != mains[0] && fits(id))
                        .collect();
                    let chosen = if owner_fits {
                        Some(mains[0])
                    } else if !owner_fits && others.len() == 1 && ids.contains(&others[0]) {
                        Some(others[0])
                    } else {
                        None
                    };
                    if let Some(id) = chosen {
                        owners.insert(key.clone(), id);
                    }
                    continue;
                }
                owners.insert(key.clone(), mains[0]);
            }
        }
        if !owners.is_empty() {
            let yielded: HashSet<String> = accepted
                .iter()
                .filter(|(info, _, _, _)| {
                    accepted_keys
                        .get(info.title_id.as_str())
                        .is_some_and(|key| {
                            owners
                                .get(key)
                                .is_some_and(|owner| *owner != info.title_id.as_str())
                        })
                        && !second_name_ids.contains(info.title_id.as_str())
                })
                .map(|(info, _, _, _)| info.title_id.clone())
                .collect();
            if !yielded.is_empty() {
                accepted.retain(|(info, _, _, _)| !yielded.contains(&info.title_id));
                for ids in titles_per_matched_key.values_mut() {
                    ids.retain(|id| !yielded.contains(*id));
                }
            }
        }
    }
    // A candidate matched on a one-word
    // key yields to an accepted candidate whose longer matched key holds that
    // word (`ashgrove` against `tale of ashgrove 2026`).
    {
        // Only a candidate still standing takes the word: one already dropped
        // (year tolerance, year twin, canonical-first) does not (Kettle 1/2 (2024)
        // against the 1989 series).
        let standing: HashSet<&str> = accepted
            .iter()
            .map(|(info, _, _, _)| info.title_id.as_str())
            .collect();
        let yielded: HashSet<String> = accepted
            .iter()
            .filter_map(|(info, _, _, _)| {
                let key = accepted_keys.get(info.title_id.as_str())?;
                if key.split_whitespace().count() != 1 {
                    return None;
                }
                accepted_keys
                    .iter()
                    .any(|(other, other_key)| {
                        let other_key =
                            crate::import_title_resolution::strip_trailing_year_key(other_key);
                        *other != info.title_id.as_str()
                            && standing.contains(*other)
                            && other_key.split_whitespace().count() > 1
                            && other_key.split_whitespace().any(|word| word == key)
                    })
                    .then(|| info.title_id.clone())
            })
            .collect();
        if !yielded.is_empty() {
            accepted.retain(|(info, _, _, _)| !yielded.contains(&info.title_id));
            for ids in titles_per_matched_key.values_mut() {
                ids.retain(|id| !yielded.contains(*id));
            }
        }
    }
    let mut evidence_of: HashMap<&str, (bool, i32)> = HashMap::new();
    for (info, score, disambiguated, _) in &accepted {
        evidence_of.insert(info.title_id.as_str(), (*disambiguated, *score));
    }
    let accepted_view: Vec<(&str, bool, i32)> = accepted
        .iter()
        .map(|(info, score, disambiguated, _)| (info.title_id.as_str(), *disambiguated, *score))
        .collect();
    let accepted_all = accepted.clone();
    for (info, score, disambiguated, _) in accepted {
        match best {
            Some((best_info, best_score, best_disambiguated))
                if (disambiguated, score) < (best_disambiguated, best_score)
                    || ((disambiguated, score) == (best_disambiguated, best_score)
                        && info.title_id >= best_info.title_id) => {}
            _ => {
                best = Some((info, score, disambiguated));
            }
        }
    }

    // Sonarr collision conservatism: when the same bare key resolves
    // to two different library titles and nothing disambiguates them, the
    // release names neither show. Assigning by score or title-id tiebreak is how
    // the wrong show gets the grab, so skip the release entirely.
    if !best.is_some_and(|(_, _, disambiguated)| disambiguated)
        && let Some((collision_key, colliding_titles)) = titles_per_matched_key
            .iter()
            .find(|(_, ids)| ids.len() >= 2)
    {
        // The rules below choose from
        // one colliding key's titles. When two keys collide on different
        // title sets (`copper bell` and `lantern hush`), which key they read would
        // be an ordering choice, not evidence: refuse.
        {
            let mut sets: Vec<&BTreeSet<&str>> = titles_per_matched_key
                .values()
                .filter(|ids| ids.len() >= 2)
                .collect();
            sets.sort();
            sets.dedup();
            if sets.len() >= 2 {
                return None;
            }
        }
        tracing::debug!(
            release = release_title,
            matched_key = collision_key.as_str(),
            title_count = colliding_titles.len(),
            "RSS sync: skipping release — shared canonical key matches multiple titles with no disambiguator"
        );
        // The name writes a season (and
        // episode) that exactly one of the colliding titles has in the catalog
        // (`Wrens.Curious.Voyage.S04E01` against a two-season 1993 entry
        // and the 2012 series). Take that title instead of refusing.
        if let Some(episode) = name.parsed.episode.as_ref() {
            let mut seasons = episode.season_numbers.clone();
            if seasons.is_empty() {
                seasons.extend(episode.season);
            }
            let top = episode.episode_numbers.iter().max().copied();
            if !seasons.is_empty() {
                let mut fitting: Vec<&str> = colliding_titles
                    .iter()
                    .copied()
                    .filter(|id| facts.season_fit(id, &seasons, top))
                    .collect();
                {
                    let compact = |key: &str| {
                        key.chars()
                            .filter(|ch| !ch.is_whitespace())
                            .collect::<String>()
                    };
                    let shared = compact(crate::import_title_resolution::strip_trailing_year_key(
                        collision_key.as_str(),
                    ));
                    // A series that holds the key only as an alias and fits
                    // counts as well. A sibling on the key's year form (`copper
                    // vale 1978` against `copper vale`) does not: the bare name
                    // goes to the bare entry, as the scene names it.
                    let open = |id: &str| facts.season_fit(id, &seasons, top);
                    fitting.extend(
                        candidates
                            .iter()
                            .filter(|candidate| {
                                crate::acquisition_release_search::evidence_has_episodes(
                                    candidate.evidence,
                                )
                            })
                            .filter(|candidate| {
                                colliding_titles.contains(candidate.info.title_id.as_str())
                                    || (compact(
                                        crate::import_title_resolution::strip_trailing_year_key(
                                            &candidate.evidence.canonical_key,
                                        ),
                                    ) != shared
                                        && candidate
                                            .evidence
                                            .lookup_keys
                                            .iter()
                                            .any(|key| compact(key) == shared))
                            })
                            .map(|candidate| candidate.info.title_id.as_str())
                            .filter(|id| open(id)),
                    );
                }
                fitting.sort_unstable();
                fitting.dedup();
                // When exactly one
                // fitting title is a colliding title named by the key itself
                // and every other fitting title holds the key only as an alias
                // (`Portmere.S01E01` against `Portmere` 2023 and `Road to
                // Portmere`), the main-name title stands.
                if fitting.len() >= 2 {
                    let compact = |key: &str| {
                        key.chars()
                            .filter(|ch| !ch.is_whitespace())
                            .collect::<String>()
                    };
                    let shared = compact(crate::import_title_resolution::strip_trailing_year_key(
                        collision_key.as_str(),
                    ));
                    let main: Vec<&str> = fitting
                        .iter()
                        .copied()
                        .filter(|id| colliding_titles.contains(id))
                        .filter(|id| {
                            candidates.iter().any(|candidate| {
                                candidate.info.title_id == *id
                                    && compact(
                                        crate::import_title_resolution::strip_trailing_year_key(
                                            &candidate.evidence.canonical_key,
                                        ),
                                    ) == shared
                            })
                        })
                        .collect();
                    if let [only] = main.as_slice()
                        && fitting
                            .iter()
                            .all(|id| id == only || !colliding_titles.contains(id))
                    {
                        fitting = vec![*only];
                    }
                }
                // The fitting title must match on its own main name; a title
                // that only holds the key as an alias is not taken this way.
                if let [only] = fitting.as_slice()
                    && let Some(candidate) = candidates.iter().find(|candidate| candidate.info.title_id == *only)
                    // The title taken is one the scene names
                    // episodes by (it carries a TVDB id).
                    && (candidate.info.tvdb_id.is_some())
                    && {
                        // Compare with spaces dropped: `wren s` and `wrens` are one name.
                        let compact = |key: &str| key.chars().filter(|ch| !ch.is_whitespace()).collect::<String>();
                        let own = crate::import_title_resolution::strip_trailing_year_key(&candidate.evidence.canonical_key);
                        compact(own) == compact(collision_key.as_str())
                            || compact(&candidate.evidence.canonical_key) == compact(collision_key.as_str())
                    }
                {
                    return Some(candidate.info.clone());
                }
            }
        }
        // A colliding title dated after
        // the year the release was posted cannot be it. When that leaves one
        // dated title, take it (`5 Lanterns per Second` posted in 2020
        // against the 2007 film and the 2025 remake).
        if let Some(posted) = posted_year {
            let year_of = |id: &str| {
                candidates
                    .iter()
                    .find(|c| c.info.title_id == id)
                    .and_then(|c| c.info.year)
            };
            let later = colliding_titles
                .iter()
                .filter(|id| year_of(id).is_some_and(|year| year > posted))
                .count();
            let earlier: Vec<&str> = colliding_titles
                .iter()
                .copied()
                .filter(|id| year_of(id).is_some_and(|year| year <= posted))
                .collect();
            if later > 0
                && let [only] = earlier.as_slice()
                && earlier.len() + later == colliding_titles.len()
                && let Some(candidate) = candidates
                    .iter()
                    .find(|candidate| candidate.info.title_id == *only)
            {
                return Some(candidate.info.clone());
            }
        }
        // A bundle name (XEM scene name
        // or season name) longer than the shared key is found in the release
        // name for exactly one colliding title, quote marks folded
        // (`Wrens Curious Voyage Part 6 - Copper Tide`). Take that title.
        {
            let mut ids: Vec<&str> = colliding_titles.iter().copied().collect();
            ids.sort_unstable();
            if let Some((owner, _)) = facts.bundle_name_owner(release_title, &ids, collision_key)
                && let Some(candidate) = candidates
                    .iter()
                    .find(|candidate| candidate.info.title_id == owner)
            {
                return Some(candidate.info.clone());
            }
        }
        return None;
    }

    // When the name gives no year and the pick
    // is an entry with no year of its own (a placeholder announced ahead of
    // its metadata), a single title standing on exactly the same evidence
    // that does carry a year wins over it. The title-id order is no reason
    // to hand the release to the placeholder.
    if release_year.is_none()
        && let Some((best_info, best_score, best_disambiguated)) = best
        && best_info.year.is_none()
    {
        let dated: Vec<&TitleMatchInfo> = accepted_all
            .iter()
            .filter(|(info, score, disambiguated, _)| {
                info.title_id != best_info.title_id
                    && (*disambiguated, *score) == (best_disambiguated, best_score)
                    && info.year.is_some()
            })
            .map(|(info, _, _, _)| *info)
            .collect();
        if let [only] = dated.as_slice() {
            best = Some((only, best_score, best_disambiguated));
        }
    }

    // Another title standing on exactly the pick's evidence (disambiguator and
    // score) leaves only the title-id order to choose, and the name names
    // neither. Twins that share a written name are settled by the season and
    // episode the name writes, when exactly one of them has it; otherwise the
    // release is refused. Titles that meet only on a folded key (an accent
    // dropped: `Niño`/`Nino`) are settled by whose own spelling, accents kept,
    // stands in the name; with none or more than one, the release is refused.
    if let Some((best_info, best_score, best_disambiguated)) = best {
        let tied: Vec<&str> = accepted_view
            .iter()
            .filter(|(id, disambiguated, score)| {
                *id != best_info.title_id.as_str()
                    && (*disambiguated, *score) == (best_disambiguated, best_score)
            })
            .map(|(id, _, _)| *id)
            .collect();
        let plain = |text: &str| {
            let lowered: String = text
                .to_lowercase()
                .chars()
                .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
                .collect();
            format!(
                " {} ",
                lowered.split_whitespace().collect::<Vec<_>>().join(" ")
            )
        };
        let spellings = |id: &str| -> HashSet<String> {
            names_of
                .get(id)
                .map(|names| {
                    // A catalog name's trailing aside (`Bramble Run (2018)`)
                    // is not part of the spelling a release writes.
                    names
                        .iter()
                        .flat_map(|name| {
                            let bare = match name
                                .raw
                                .trim_end()
                                .strip_suffix(')')
                                .and_then(|head| head.rfind('(').map(|at| &head[..at]))
                            {
                                Some(head) if !head.trim().is_empty() => Some(plain(head)),
                                _ => None,
                            };
                            std::iter::once(plain(&name.raw)).chain(bare)
                        })
                        .filter(|text| text.trim().chars().count() >= 3)
                        .collect()
                })
                .unwrap_or_default()
        };
        let own = spellings(best_info.title_id.as_str());
        let (tied, same): (Vec<&str>, Vec<&str>) = tied
            .into_iter()
            .partition(|id| spellings(id).is_disjoint(&own));
        if !same.is_empty() {
            let mut twins: Vec<&TitleMatchInfo> = std::iter::once(best_info)
                .chain(
                    accepted_all
                        .iter()
                        .map(|(info, _, _, _)| *info)
                        .filter(|info| same.contains(&info.title_id.as_str())),
                )
                .collect();
            twins.sort_by(|l, r| l.title_id.cmp(&r.title_id));
            twins.dedup_by(|l, r| l.title_id == r.title_id);
            let fitting = name.parsed.episode.as_ref().and_then(|episode| {
                let mut seasons = episode.season_numbers.clone();
                if seasons.is_empty() {
                    seasons.extend(episode.season);
                }
                let top = episode.episode_numbers.iter().max().copied();
                (!seasons.is_empty()).then(|| {
                    twins
                        .iter()
                        .copied()
                        .filter(|info| facts.season_fit(info.title_id.as_str(), &seasons, top))
                        .collect::<Vec<_>>()
                })
            });
            if let Some([only]) = fitting.as_deref() {
                return Some((*only).clone());
            }
            return None;
        }
        if !tied.is_empty() {
            let release = plain(release_title);
            let mut standing: Vec<&str> = std::iter::once(best_info.title_id.as_str())
                .chain(tied.iter().copied())
                .filter(|id| {
                    spellings(id)
                        .iter()
                        .any(|text| release.contains(text.as_str()))
                })
                .collect();
            standing.dedup();
            if let [only] = standing.as_slice()
                && let Some((info, _, _, _)) = accepted_all
                    .iter()
                    .find(|(info, _, _, _)| info.title_id.as_str() == *only)
            {
                return Some((*info).clone());
            }
            return None;
        }
    }
    // The name writes a year and the
    // pick is an entry with no year; a single accepted title of exactly that
    // year is the one the name dates (`Kettlekiri 1962`: the 1962 film, not a
    // year-less entry of the same name).
    if let Some(year) = release_year
        && let Some((best_info, best_score, best_disambiguated)) = best
        && best_info.year.is_none()
    {
        let dated: Vec<&TitleMatchInfo> = accepted_all
            .iter()
            .filter(|(info, _, _, _)| {
                info.title_id != best_info.title_id && info.year == Some(year)
            })
            .map(|(info, _, _, _)| *info)
            .collect();
        if let [only] = dated.as_slice() {
            best = Some((only, best_score, best_disambiguated));
        }
    }
    // The name writes a year (and no episode
    // numbering) that the pick does not carry:
    //  - one title of exactly that year matched the name and was dropped by a
    //    later yield (`Wren Hears a Bell 2008`: the 2008 film, not the
    //    year-less series entry): take it;
    //  - otherwise, when the pick has no year and a candidate of exactly that
    //    year exists (even one whose proof failed: `Kettlekiri 1962`): refuse;
    //  - otherwise, when the pick is a film with no year and another candidate
    //    let through by year tolerance yielded to it (`Lamp Keeper 2024`
    //    against `Lampkeeper`): refuse.
    if let Some(year) = release_year
        && let Some((best_info, best_score, best_disambiguated)) = best
        && best_info.year != Some(year)
        && name.parsed.episode.is_none()
    {
        let standing: HashSet<&str> = accepted_all
            .iter()
            .map(|(info, _, _, _)| info.title_id.as_str())
            .collect();
        let info_of = |id: &str| {
            candidates
                .iter()
                .find(|candidate| candidate.info.title_id == id)
                .map(|candidate| candidate.info)
        };
        let dropped_dated: Vec<&TitleMatchInfo> = {
            let mut ids: Vec<&str> = matched_pool
                .iter()
                .copied()
                .filter(|id| *id != best_info.title_id.as_str() && !standing.contains(id))
                .collect();
            ids.sort_unstable();
            ids.dedup();
            ids.into_iter()
                .filter_map(info_of)
                .filter(|info| info.year == Some(year))
                .collect()
        };
        // Two separate reasons to refuse, each with its own rule.
        #[allow(clippy::if_same_then_else, clippy::blocks_in_conditions)]
        if let [only] = dropped_dated.as_slice() {
            best = Some((only, best_score, best_disambiguated));
        } else if best_info.year.is_none() && {
            // The dated title's own name is written in the release (spaces
            // and marks aside) and is no shorter than the pick's key: a
            // stray short title of that year (`Seek` in `Seek for
            // the Copper Moon (2023)`) does not count.
            let compact = |text: &str| -> String {
                text.to_lowercase()
                    .chars()
                    .filter(|ch| ch.is_alphanumeric())
                    .collect()
            };
            let release_compact = compact(release_title);
            let pick_len = accepted_keys
                .get(best_info.title_id.as_str())
                .map(|key| compact(key).chars().count())
                .unwrap_or(usize::MAX);
            candidates.iter().any(|candidate| {
                candidate.info.title_id != best_info.title_id
                    && candidate.info.year == Some(year)
                    && candidate
                        .evidence
                        .spelling_identity
                        .names
                        .iter()
                        .any(|name| {
                            let bare = name
                                .raw
                                .trim_end()
                                .strip_suffix(')')
                                .and_then(|head| head.rfind('(').map(|at| &head[..at]))
                                .unwrap_or(&name.raw);
                            let text = compact(bare);
                            text.chars().count() >= pick_len.max(4)
                                && release_compact.contains(&text)
                        })
            })
        } {
            return None;
        } else if best_info.year.is_none()
            // films only: a year-less series entry is often the live listing of
            // a dated run (`铜壶修仙传 慕铜之战 [2026][16]`)
            && movie_ids.contains(best_info.title_id.as_str())
            && tolerated_ids
                .iter()
                .any(|id| *id != best_info.title_id.as_str())
        {
            return None;
        }
    }
    // The name writes an episode
    // number with no season beyond every episode the pick has, and exactly one
    // other matched title has that many (`[铜壶侦探][第1218集]` against a
    // one-episode entry). Take that title.
    if !(release_year.is_some() && release_year == best.and_then(|(info, _, _)| info.year))
        && let Some((best_info, best_score, best_disambiguated)) = best
        && let Some(episode) = name.parsed.episode.as_ref()
        && episode.season_numbers.is_empty()
        && episode.season.is_none()
    {
        let written = episode
            .absolute_episode_numbers
            .iter()
            .chain(episode.episode_numbers.iter())
            .max()
            .copied();
        if let Some(number) = written
            && facts
                .episode_total(best_info.title_id.as_str())
                .is_some_and(|total| number > total)
        {
            let mut holders: Vec<&str> = matched_pool
                .iter()
                .copied()
                .filter(|id| *id != best_info.title_id.as_str())
                .filter(|id| facts.episode_total(id).is_some_and(|total| total >= number))
                .collect();
            holders.sort_unstable();
            holders.dedup();
            if let [only] = holders.as_slice()
                && let Some(candidate) = candidates
                    .iter()
                    .find(|candidate| candidate.info.title_id == *only)
            {
                best = Some((candidate.info, best_score, best_disambiguated));
            }
        }
    }
    // A tie the best loop broke by title id,
    // where the name writes a bracketed second name that exactly one tied title
    // holds as its own (`Salt and Ash (Shio to Hai)`). Take it.
    if let Some((_, best_score, best_disambiguated)) = best {
        let tied: Vec<&TitleMatchInfo> = accepted_all
            .iter()
            .filter(|(_, score, disambiguated, _)| {
                (*disambiguated, *score) == (best_disambiguated, best_score)
            })
            .map(|(info, _, _, _)| *info)
            .collect();
        if tied.len() >= 2 {
            let fold = |text: &str| -> String {
                text.to_lowercase()
                    .chars()
                    .filter(|ch| ch.is_alphanumeric())
                    .collect()
            };
            let bracketed = bracketed_texts(release_title, fold, |text| text.chars().count() >= 4);
            let holds = |id: &str| {
                candidates
                    .iter()
                    .filter(|candidate| candidate.info.title_id == id)
                    .flat_map(|candidate| candidate.evidence.spelling_identity.names.iter())
                    .any(|name| bracketed.contains(&fold(&name.raw)))
            };
            let holders: Vec<&&TitleMatchInfo> = tied
                .iter()
                .filter(|info| holds(info.title_id.as_str()))
                .collect();
            if let [only] = holders.as_slice() {
                best = Some((**only, best_score, best_disambiguated));
            }
        }
    }
    // A film-shaped name (a year, no
    // season, episode, written range or pack word) whose pick is a series that
    // matched only as `<film's key> <year>`, while the film of that year
    // matched the bare key (`Bramblo.2024.FRENCH` against `Bramblò (2024)`).
    // Take the film.
    if let Some(year) = release_year
        && let Some((best_info, best_score, best_disambiguated)) = best
        && !movie_ids.contains(best_info.title_id.as_str())
        && !crate::acquisition_release_search::neutral_is_episodic(&name.parsed)
        && !crate::acquisition_release_search::written_episode_range(release_title)
        && !release_words
            .split_whitespace()
            .any(|word| PACK_WORDS.contains(&word))
        && let Some(pick_key) = accepted_keys.get(best_info.title_id.as_str())
    {
        let pick_key = pick_key.split_whitespace().collect::<Vec<_>>().join(" ");
        let films: Vec<&TitleMatchInfo> = accepted_all
            .iter()
            .map(|(info, _, _, _)| *info)
            .filter(|info| movie_ids.contains(info.title_id.as_str()) && info.year == Some(year))
            .filter(|info| {
                accepted_keys
                    .get(info.title_id.as_str())
                    .is_some_and(|key| {
                        format!(
                            "{} {}",
                            key.split_whitespace().collect::<Vec<_>>().join(" "),
                            year
                        ) == pick_key
                    })
            })
            .collect();
        if let [only] = films.as_slice() {
            best = Some((only, best_score, best_disambiguated));
        }
    }
    // The name writes a season (and
    // episode) the pick does not have, and exactly one other accepted title
    // has it (`The.Shoal.S05E10` against a one-season `The Shoal (2021)`).
    // Take that title.
    if let Some((best_info, best_score, best_disambiguated)) = best
        && let Some(episode) = name.parsed.episode.as_ref()
    {
        let mut seasons = episode.season_numbers.clone();
        if seasons.is_empty() {
            seasons.extend(episode.season);
        }
        let top = episode.episode_numbers.iter().max().copied();
        let fits = |id: &str| facts.season_fit(id, &seasons, top);
        if !seasons.is_empty() && !fits(best_info.title_id.as_str()) {
            let mut fitting: Vec<&TitleMatchInfo> = accepted_all
                .iter()
                .map(|(info, _, _, _)| *info)
                .filter(|info| info.title_id != best_info.title_id && fits(info.title_id.as_str()))
                .collect();
            fitting.sort_by(|left, right| left.title_id.cmp(&right.title_id));
            fitting.dedup_by(|left, right| left.title_id == right.title_id);
            if let [only] = fitting.as_slice() {
                best = Some((only, best_score, best_disambiguated));
            }
        }
    }
    // The name writes, as whole words,
    // another title's name that contains the pick's matched key and runs
    // longer (`Kettle/stay night Movie: Brass Feel` against `Kettle/stay night`).
    // The pick then rests on part of a longer title: refuse.
    if let Some((best_info, _, _)) = best
        && let Some(pick_key) = accepted_keys.get(best_info.title_id.as_str())
    {
        let plain = |text: &str, drop_apostrophe: bool| {
            let lowered: String = text
                .to_lowercase()
                .chars()
                .filter(|ch| !(drop_apostrophe && (*ch == '\'' || *ch == '\u{2019}')))
                .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
                .collect();
            format!(
                " {} ",
                lowered.split_whitespace().collect::<Vec<_>>().join(" ")
            )
        };
        let releases = [
            plain(release_title, false),
            plain(release_title, true),
            release_words.clone(),
        ];
        let key = format!(
            " {} ",
            pick_key.split_whitespace().collect::<Vec<_>>().join(" ")
        );
        let key_words = key.split_whitespace().count();
        let own: HashSet<String> = candidates
            .iter()
            .filter(|candidate| candidate.info.title_id == best_info.title_id)
            .flat_map(|candidate| candidate.evidence.spelling_identity.names.iter())
            .flat_map(|name| {
                [
                    plain(&name.raw, false),
                    plain(&name.raw, true),
                    format!(
                        " {} ",
                        crate::title_matching::canonical_lookup_key(&name.raw)
                    ),
                ]
            })
            .collect();
        // The longest of the pick's own names the release writes: a rival's
        // name must run longer than that, not just longer than the key.
        let own_words = own
            .iter()
            .filter(|text| {
                releases
                    .iter()
                    .any(|release| release.contains(text.as_str()))
            })
            .map(|text| text.split_whitespace().count())
            .max()
            .unwrap_or(0)
            .max(key_words);
        // Words a longer name adds beyond the key must include a word, not only
        // numbers (`Ember (2009)`, `Kettle 1/2`, `Quill;Gate 0` are the same
        // name with a year or number, which other rules weigh).
        let adds_word = |text: &str| {
            text.replacen(key.as_str(), " ", 1)
                .split_whitespace()
                .any(|word| !word.chars().all(|ch| ch.is_numeric()))
        };
        let mut longer: Vec<&str> = candidates
            .iter()
            .filter(|candidate| {
                candidate.info.title_id != best_info.title_id
                    && !(candidate.info.tvdb_id.is_some()
                        && candidate.info.tvdb_id == best_info.tvdb_id)
                    && !(candidate.info.tmdb_id.is_some()
                        && candidate.info.tmdb_id == best_info.tmdb_id)
                    && !(candidate.info.imdb_id.is_some()
                        && candidate.info.imdb_id == best_info.imdb_id)
                    && candidate
                        .evidence
                        .spelling_identity
                        .names
                        .iter()
                        .any(|name| {
                            [
                                plain(&name.raw, false),
                                plain(&name.raw, true),
                                format!(
                                    " {} ",
                                    crate::title_matching::canonical_lookup_key(&name.raw)
                                ),
                            ]
                            .iter()
                            .any(|text| {
                                text.split_whitespace().count() > own_words
                                    && text.contains(key.as_str())
                                    && adds_word(text)
                                    && !own.contains(text)
                                    && releases
                                        .iter()
                                        .any(|release| release.contains(text.as_str()))
                            })
                        })
            })
            .map(|candidate| candidate.info.title_id.as_str())
            .collect();
        longer.sort_unstable();
        longer.dedup();
        if !longer.is_empty() {
            return None;
        }
    }
    best.map(|(info, _, _)| info.clone())
}

/// The RSS cycle's title match over a repository-backed matcher, every title
/// in scope: the same path a poll takes, for tests that own a catalog.
#[cfg(test)]
pub(crate) async fn rss_title_id_for_release(
    matcher: crate::import_title_resolution::MonitoredTitleMatcher,
    release_title: &str,
) -> AppResult<Option<String>> {
    rss_title_id_for_posted_release(matcher, release_title, None).await
}

/// [`rss_title_id_for_release`] for an item the indexer says was posted in
/// `posted_year`.
#[cfg(test)]
pub(crate) async fn rss_title_id_for_posted_release(
    matcher: crate::import_title_resolution::MonitoredTitleMatcher,
    release_title: &str,
    posted_year: Option<i32>,
) -> AppResult<Option<String>> {
    let bank = TitleContextBank::new(matcher, |_: &Title| true);
    let attributes = IndexerResponseAttributes::default();
    Ok(match_releases_to_title_context(
        &[ReleaseMatchRequest {
            release_title,
            response_attributes: &attributes,
            indexer_id: None,
            posted_year,
        }],
        &bank,
    )
    .await?
    .pop()
    .flatten()
    .map(|info| info.title_id))
}

/// [`rss_title_id_for_release`] with the indexer's own id assertions: one
/// feed item matched on its own, as the single-item path matches it.
#[cfg(test)]
pub(crate) async fn rss_title_id_for_asserted_release(
    matcher: crate::import_title_resolution::MonitoredTitleMatcher,
    release_title: &str,
    response_attributes: &IndexerResponseAttributes,
) -> AppResult<Option<String>> {
    let bank = TitleContextBank::new(matcher, |_: &Title| true);
    Ok(
        match_release_to_title_context(release_title, response_attributes, &bank)
            .await?
            .map(|info| info.title_id),
    )
}

/// One feed item matched lane by lane with the matcher's single-item reads:
/// a read per lookup lane and two per candidate, then the same decision. It
/// is the per-item matching a batched cycle must agree with, kept as an
/// independent oracle for the batched pass.
#[cfg(test)]
pub(crate) async fn rss_title_id_for_release_read_item_by_item(
    matcher: crate::import_title_resolution::MonitoredTitleMatcher,
    release_title: &str,
    response_attributes: &IndexerResponseAttributes,
) -> AppResult<Option<String>> {
    let bank = TitleContextBank::new(matcher, |_: &Title| true);
    let mut discovered = Vec::<Title>::new();
    let mut seen = HashSet::<String>::new();
    let mut admit = |titles: Vec<Title>, discovered: &mut Vec<Title>| {
        for title in titles {
            if title.monitored && (bank.in_scope)(&title) && seen.insert(title.id.clone()) {
                discovered.push(title);
            }
        }
    };
    admit(
        bank.matcher
            .titles_naming_key_shapes(&anchor_probes(
                &crate::acquisition_release_search::context_free_identity_anchor_keys(
                    release_title,
                ),
            ))
            .await?,
        &mut discovered,
    );
    for (source, asserted_id) in asserted_external_ids(response_attributes) {
        admit(
            bank.matcher
                .monitored_titles_by_external_id(source, asserted_id)
                .await?,
            &mut discovered,
        );
    }
    let (spelling_anchors, _) =
        crate::title_matching::relaxed::neutral_spelling_forms(release_title);
    let spelling = bank
        .matcher
        .spelling_candidates(&spelling_anchors, None)
        .await?;
    let spelling_ids = spelling
        .candidates(&spelling_anchors, None)
        .into_iter()
        .collect::<Vec<_>>();
    admit(
        bank.matcher.titles_by_ids(&spelling_ids).await?,
        &mut discovered,
    );
    let discovered = discovered.iter().collect::<Vec<_>>();
    let facts = bank.matcher.match_facts(&discovered).await?;
    let candidates = bank.candidates(&discovered, &spelling, &facts).await?;
    Ok(decide_release_in_two_passes(
        release_title,
        &NeutralReleaseName::read(release_title),
        response_attributes,
        &candidates,
        &facts,
        None,
    )
    .map(|info| info.title_id))
}

/// Every feed item of one cycle matched in a single batched pass, as the
/// poll matches them, every title in scope.
#[cfg(test)]
pub(crate) async fn rss_title_ids_for_cycle(
    matcher: crate::import_title_resolution::MonitoredTitleMatcher,
    releases: &[(&str, IndexerResponseAttributes)],
) -> AppResult<Vec<Option<String>>> {
    let bank = TitleContextBank::new(matcher, |_: &Title| true);
    let requests = releases
        .iter()
        .map(|(release_title, response_attributes)| ReleaseMatchRequest {
            release_title,
            response_attributes,
            indexer_id: None,
            posted_year: None,
        })
        .collect::<Vec<_>>();
    Ok(match_releases_to_title_context(&requests, &bank)
        .await?
        .into_iter()
        .map(|matched| matched.map(|info| info.title_id))
        .collect())
}

#[cfg(test)]
pub(crate) fn parsed_release_matches_title(parsed: &ParsedReleaseMetadata, title: &Title) -> bool {
    use crate::acquisition_release_search::canonical_title_evidence;
    parsed_release_matches_title_evidence(parsed, &canonical_title_evidence(title))
}

/// One title's in-flight submissions, read once per RSS pass over that title.
struct TitleQueueSnapshot {
    submissions: Vec<crate::DownloadSubmission>,
    tracked_states: std::collections::HashMap<
        crate::contracts::ClientJobLocator,
        scryer_domain::TrackedDownloadState,
    >,
}

/// Feed pages an RSS cycle lets the search client queue ahead of the one it
/// is ingesting. A page is one poll's response, so with one in flight the
/// live feed is the page being matched, the page waiting behind it, and the
/// polls still running in the search client's bounded RSS lane.
const RSS_FEED_PAGES_IN_FLIGHT: usize = 1;

/// The wall-clock budget one RSS cycle gets: the overdue budget the scheduler
/// watchdog gives the `rss_sync` job. Past it the cycle stops taking new
/// titles and leaves the rest to the next tick.
fn rss_sync_cycle_budget() -> std::time::Duration {
    super::acquisition_workflow::scheduled_task_overdue_budget(rss_sync_tick_period())
}

/// System-settings key holding the ids of the titles an RSS cycle ran out of
/// budget for, in the order the next cycle takes them up, so a restart resumes
/// them instead of starting over.
pub(crate) const RSS_CARRY_OVER_TITLE_IDS_KEY: &str = "acquisition.rss_carry_over_title_ids";

/// Matched releases whose titles a cycle did not reach before its budget ran
/// out, in the order the next cycle takes them up.
///
/// Their GUIDs are already in the seen set and the indexers' markers have
/// moved past them, so no later poll would offer them again: they are carried
/// here instead. The releases are process-local, like the seen set; the title
/// ids are also kept under [`RSS_CARRY_OVER_TITLE_IDS_KEY`]. A restart empties
/// the seen set, so its first poll matches the feed afresh, and the restored
/// ids give those titles back their place ahead of the rest.
#[derive(Debug, Default)]
pub(crate) struct RssUnprocessedTitles {
    titles: Vec<(String, Vec<IndexerSearchResult>)>,
    /// Whether this cycle's fresh titles take the first turn. Every cycle that
    /// runs out of budget hands the first turn to the other lane, so a cycle
    /// that can only process one title still lets a fresh title in.
    fresh_leads: bool,
    /// Whether the durable record has been read into this process yet.
    restored: bool,
    /// The ids last read from or written to the durable record, so an
    /// unchanged carry-over is not written again.
    persisted: Vec<String>,
}

impl RssUnprocessedTitles {
    pub(crate) fn is_empty(&self) -> bool {
        self.titles.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.titles.len()
    }
}

/// The order a cycle takes its titles up in: carried and fresh titles take
/// turns, starting with `fresh_leads`'s lane, and whichever lane is longer
/// finishes the order. Neither lane can hold the other back for a whole cycle.
fn interleave_rss_title_lanes(
    carried: Vec<String>,
    fresh: Vec<String>,
    fresh_leads: bool,
) -> Vec<String> {
    let mut order = Vec::with_capacity(carried.len() + fresh.len());
    let (lead, follow) = if fresh_leads {
        (fresh, carried)
    } else {
        (carried, fresh)
    };
    let mut lead = lead.into_iter();
    let mut follow = follow.into_iter();
    loop {
        let (first, second) = (lead.next(), follow.next());
        if first.is_none() && second.is_none() {
            break;
        }
        order.extend(first);
        order.extend(second);
    }
    order
}

/// The nearest-rank percentile of `sorted`, in milliseconds; zero when empty.
fn rss_title_duration_percentile_ms(sorted: &[std::time::Duration], percentile: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = (sorted.len() * percentile)
        .div_ceil(100)
        .clamp(1, sorted.len());
    u64::try_from(sorted[rank - 1].as_millis()).unwrap_or(u64::MAX)
}

/// Active unknown-age pending rows, by the identities a feed item can match
/// them on. A matching item bypasses the process-local seen filter.
struct RssUnknownAgeBypass {
    identities: HashSet<String>,
    listing_prefixes: HashSet<String>,
}

/// What one RSS cycle keeps from its feed: the releases that matched a
/// monitored title, and the counts its intake log reports.
#[derive(Default)]
struct RssCycleIntake {
    matched_by_title: HashMap<String, Vec<IndexerSearchResult>>,
    matched_identities: HashMap<String, HashSet<String>>,
    /// Feed pages ingested.
    pages: usize,
    /// Feed items received, before the seen filter.
    fetched: usize,
    /// [`IndexerSearchResult::approximate_size_bytes`] over every received
    /// item.
    fetched_bytes: usize,
    /// Items that passed the seen filter.
    new: usize,
    /// New items that matched a monitored title.
    matched: usize,
    /// Matched items kept for title processing (after identity dedup).
    retained: usize,
    /// The most feed results this cycle held at once: the retained matches
    /// plus the page being ingested.
    peak_live: usize,
}

/// This process's current and peak resident set size in KiB, where the
/// platform reports them (`/proc/self/status` on Linux), for the RSS cycle
/// logs. `None` elsewhere or when the file cannot be read.
fn process_resident_kib() -> (Option<u64>, Option<u64>) {
    match crate::disk::Disk::process()
        .read_to_string_blocking(std::path::Path::new("/proc/self/status"))
    {
        Ok(status) => (
            proc_status_kib(&status, "VmRSS:"),
            proc_status_kib(&status, "VmHWM:"),
        ),
        Err(_) => (None, None),
    }
}

/// One `kB` field of a `/proc/<pid>/status` file.
fn proc_status_kib(status: &str, field: &str) -> Option<u64> {
    status
        .lines()
        .find_map(|line| line.strip_prefix(field))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|value| value.parse().ok())
}

impl AppUseCase {
    /// Run a single RSS sync cycle: fetch latest releases from all enabled indexers,
    /// match against monitored titles, score, and grab approved releases.
    pub async fn run_rss_sync(&self, actor: &User) -> AppResult<RssSyncReport> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        self.run_scheduled_rss_sync().await
    }

    /// Whether this tick has anything to do.
    ///
    /// Two independent reasons to run: an indexer whose RSS cadence is due, or
    /// a pending release still waiting on re-evaluation (this cycle is the only
    /// thing that re-evaluates them, so a held release must never be stranded
    /// by a quiet feed). Either question is a single cheap read; the cycle they
    /// guard is not. Anything that fails to answer is treated as "run", so a
    /// broken due-check degrades to the old always-poll behaviour.
    /// The indexers that could answer this cycle, or `None` when the cycle has
    /// nothing to ask and nothing held back to re-evaluate.
    async fn rss_cycle_due_indexers(&self) -> Option<crate::RssDueIndexers> {
        self.restore_rss_carry_over().await;
        let due = match self
            .services
            .integrations
            .indexer_client
            .rss_due_indexers()
            .await
        {
            Ok(due) => due,
            Err(error) => {
                warn!(error = %error, "RSS sync: due check failed; polling anyway");
                return Some(crate::RssDueIndexers::unknown());
            }
        };
        if due.poll_is_warranted() {
            return Some(due);
        }
        if !self.rss_unprocessed_titles_snapshot_is_empty() {
            return Some(due);
        }

        // A held release changes only when its delay runs out; until then a
        // replay re-parks it as it was. Every cycle the feed cadence admits
        // still replays every waiting and standby row, so a row is never
        // stranded: between those cycles only an elapsed delay is a reason to
        // run.
        let now = self.runtime.environment.now().to_rfc3339();
        let delay_elapsed = self
            .services
            .workflow
            .pending_releases
            .has_expired_pending_releases(&now)
            .await
            .unwrap_or(true);
        if delay_elapsed {
            return Some(due);
        }
        let age_unknown_pending = self
            .services
            .workflow
            .pending_releases
            .list_active_release_age_unknown_pending_releases()
            .await
            .map(|pending| !pending.is_empty())
            .unwrap_or(true);
        age_unknown_pending.then_some(due)
    }

    /// The scheduler's pre-flight for an RSS tick: the same three gates the
    /// cycle opens with, asked before a run record or any domain event exists.
    ///
    /// The worker's tick is deliberately faster than the RSS cadence, so most
    /// ticks are refused here. Every read is one the cycle would make anyway,
    /// so a refused tick is strictly cheaper than it used to be, and an
    /// admitted one pays for the due check twice — once every cadence, not
    /// every tick.
    /// A refused tick still reports itself where a heartbeat belongs — the
    /// same `scryer_rss_sync_total` outcomes the cycle used to record, so the
    /// counters an operator watches read exactly as before while the database
    /// stops growing for them.
    pub(crate) async fn rss_sync_tick_has_work(&self) -> bool {
        let tick_start = std::time::Instant::now();
        let refuse = |outcome: &'static str| {
            metrics::counter!("scryer_rss_sync_total", "outcome" => outcome).increment(1);
            metrics::histogram!("scryer_rss_sync_duration_seconds")
                .record(tick_start.elapsed().as_secs_f64());
            false
        };

        if !super::acquisition_workflow::has_enabled_indexers(self).await {
            debug!("RSS sync: no enabled indexers configured, skipping");
            return refuse("no_indexers");
        }
        if !super::acquisition_workflow::has_enabled_download_clients(self).await {
            debug!("RSS sync: no enabled download clients configured, skipping indexer search");
            return refuse("no_clients");
        }
        if self.rss_cycle_due_indexers().await.is_none() {
            debug!("RSS sync: no indexer is due and nothing is pending, skipping");
            return refuse("not_due");
        }
        true
    }

    /// The scheduler's pre-flight for the pending-release job: is an external
    /// announcement parked? A release an indexer observed is re-evaluated by
    /// the RSS cycle, so one waiting is no work for this job. A failed read
    /// counts as work, so the run that follows reports it.
    pub(crate) async fn pending_release_tick_has_work(&self) -> bool {
        self.next_parked_announcement_check(Utc::now())
            .await
            .map_or(true, |check| check.is_some())
    }

    /// Takes one page of feed results through the cycle: records every GUID
    /// in the seen set, keeps the new ones (and any an unknown-age row is
    /// waiting on), matches them in the usual batches, keeps the matches and
    /// drops the rest.
    async fn ingest_rss_feed_page(
        &self,
        results: Vec<IndexerSearchResult>,
        unknown_age: &RssUnknownAgeBypass,
        title_context_bank: &TitleContextBank,
        intake: &mut RssCycleIntake,
    ) -> AppResult<()> {
        let page_len = results.len();
        let page_bytes = results
            .iter()
            .map(IndexerSearchResult::approximate_size_bytes)
            .sum::<usize>();
        intake.pages += 1;
        intake.fetched += page_len;
        intake.fetched_bytes = intake.fetched_bytes.saturating_add(page_bytes);
        intake.peak_live = intake.peak_live.max(intake.retained + page_len);

        let new_results = {
            // Held only for the in-memory filter, never across I/O.
            let mut seen_guids = self.runtime.acquisition.rss_seen_guids.write().await;
            let mut new_results: Vec<IndexerSearchResult> = Vec::new();
            for result in results {
                // A release from an indexer already known to be at its
                // monthly limit cannot be grabbed, so it is neither matched nor
                // remembered: the first poll after the limit lifts sees it as
                // new.
                if self.indexer_monthly_grab_refused_now(result.indexer_id.as_deref()) {
                    continue;
                }
                let release_identity = rss_release_identity(&result);
                let guid = rss_seen_guid(&result);

                // Record every fresh GUID, then give an active unknown-age row
                // one more look even if it was already seen this process
                // lifetime.
                let is_new_guid = seen_guids.observe(rss_seen_guid_indexer(&result), guid);
                if unknown_age.identities.contains(&release_identity)
                    || unknown_age
                        .listing_prefixes
                        .contains(&rss_listing_identity_prefix(&result))
                    || is_new_guid
                {
                    new_results.push(result);
                }
            }
            new_results
        };
        let page_new = new_results.len();
        intake.new += page_new;
        if new_results.is_empty() {
            debug!(
                page_results = page_len,
                "RSS sync: feed page held nothing new"
            );
            return Ok(());
        }

        // Parse fresh releases and match them against monitored titles, each
        // lookup lane read once per batch rather than once per item.
        let match_requests = new_results
            .iter()
            .map(|result| ReleaseMatchRequest {
                release_title: &result.title,
                response_attributes: &result.response_attributes,
                indexer_id: result.indexer_id.as_deref(),
                posted_year: result
                    .published_at
                    .as_deref()
                    .and_then(crate::quality_profile::parse_published_at)
                    .map(|published| chrono::Datelike::year(&published)),
            })
            .collect::<Vec<_>>();
        let title_matches =
            match_releases_to_title_context(&match_requests, title_context_bank).await?;
        drop(match_requests);

        let mut page_matched = 0usize;
        for (result, title_info) in new_results.into_iter().zip(title_matches) {
            if let Some(title_info) = title_info {
                page_matched += 1;
                intake
                    .matched_by_title
                    .entry(title_info.title_id.clone())
                    .or_default();
                let identities = intake
                    .matched_identities
                    .entry(title_info.title_id.clone())
                    .or_default();
                if identities.insert(rss_release_identity(&result)) {
                    intake
                        .matched_by_title
                        .entry(title_info.title_id.clone())
                        .or_default()
                        .push(result);
                    intake.retained += 1;
                }
            }
        }
        intake.matched += page_matched;
        debug!(
            page_results = page_len,
            page_approx_bytes = page_bytes,
            new_count = page_new,
            matched = page_matched,
            retained_matched = intake.retained,
            "RSS sync: matched one feed page"
        );
        Ok(())
    }

    /// Read the carry-over a previous process left into this one, once. The
    /// restored titles carry no releases: the first poll after a restart
    /// matches the feed afresh, and the ids only give those titles their turn
    /// back. A failed read is retried on the next cycle.
    async fn restore_rss_carry_over(&self) {
        let restored = self
            .runtime
            .acquisition
            .rss_unprocessed_titles
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .restored;
        if restored {
            return;
        }
        let value_json = match self
            .services
            .config
            .settings
            .get_setting_json_explicit(SETTINGS_SCOPE_SYSTEM, RSS_CARRY_OVER_TITLE_IDS_KEY, None)
            .await
        {
            Ok(value_json) => value_json,
            Err(error) => {
                warn!(error = %error, "RSS sync: failed to read the carried-over titles");
                return;
            }
        };
        let title_ids = value_json
            .as_deref()
            .and_then(|value| scryer_codec::json::from_str::<Option<Vec<String>>>(value).ok())
            .flatten()
            .unwrap_or_default();
        let mut state = self
            .runtime
            .acquisition
            .rss_unprocessed_titles
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.restored {
            return;
        }
        state.restored = true;
        if state.titles.is_empty() && !title_ids.is_empty() {
            debug!(
                carried = title_ids.len(),
                "RSS sync: resuming the titles a previous run left"
            );
            state.titles = title_ids
                .iter()
                .map(|title_id| (title_id.clone(), Vec::new()))
                .collect();
        }
        state.persisted = title_ids;
    }

    /// Keep the carry-over's title ids for a restart. An unchanged list is not
    /// written again; a failed write is logged and retried by the next cycle
    /// whose carry-over differs from the last one written.
    async fn persist_rss_carry_over(&self, title_ids: Vec<String>) {
        let unchanged = self
            .runtime
            .acquisition
            .rss_unprocessed_titles
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .persisted
            == title_ids;
        if unchanged {
            return;
        }
        // Stored for the next pass to decode; compared decoded, never as text.
        let Ok(value_json) = scryer_codec::json::to_string(&title_ids) else {
            return;
        };
        match self
            .services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                RSS_CARRY_OVER_TITLE_IDS_KEY,
                None,
                value_json,
                "system",
                None,
            )
            .await
        {
            Ok(()) => {
                self.runtime
                    .acquisition
                    .rss_unprocessed_titles
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .persisted = title_ids;
            }
            Err(error) => {
                warn!(error = %error, "RSS sync: failed to keep the carried-over titles");
            }
        }
    }

    fn rss_unprocessed_titles_snapshot_is_empty(&self) -> bool {
        self.runtime
            .acquisition
            .rss_unprocessed_titles
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_empty()
    }

    pub(crate) async fn run_scheduled_rss_sync(&self) -> AppResult<RssSyncReport> {
        self.run_scheduled_rss_sync_within(rss_sync_cycle_budget())
            .await
    }

    /// One RSS cycle that stops taking up new titles once `budget` has passed
    /// since it started. At least one title is processed per cycle, so a cycle
    /// whose feed intake used the whole budget still moves forward.
    pub(crate) async fn run_scheduled_rss_sync_within(
        &self,
        budget: std::time::Duration,
    ) -> AppResult<RssSyncReport> {
        let _priority = self.runtime.acquisition.walk_priority.begin_rss();
        // The same clock the tick pre-flight asks, so a parked release's
        // eligible time is judged alike by both.
        let now = self.runtime.environment.now();
        let sync_start = std::time::Instant::now();
        let deadline = sync_start + budget;

        // Cheapest gate first, and ahead of every other read this function
        // makes. With no enabled indexer there is nothing to poll at all, and
        // the due check below would still say "poll" — an empty due set and an
        // empty deferred set is indistinguishable from "nothing is known yet",
        // which deliberately warrants a poll. One config list keeps a tick from
        // touching the catalog.
        if !super::acquisition_workflow::has_enabled_indexers(self).await {
            debug!("RSS sync: no enabled indexers configured, skipping");
            metrics::counter!("scryer_rss_sync_total", "outcome" => "no_indexers").increment(1);
            metrics::histogram!("scryer_rss_sync_duration_seconds")
                .record(sync_start.elapsed().as_secs_f64());
            return Ok(RssSyncReport::default());
        }

        // Nothing an indexer could be asked for can be acted on without a
        // download client, so the client gate runs before the catalog load
        // too: it used to sit just after it, which cost a full
        // `list_for_matching` on every tick of an instance with no clients.
        if !super::acquisition_workflow::has_enabled_download_clients(self).await {
            debug!("RSS sync: no enabled download clients configured, skipping indexer search");
            metrics::counter!("scryer_rss_sync_total", "outcome" => "no_clients").increment(1);
            metrics::histogram!("scryer_rss_sync_duration_seconds")
                .record(sync_start.elapsed().as_secs_f64());
            return Ok(RssSyncReport::default());
        }

        // Nothing to ask an indexer and nothing held back to re-evaluate means
        // this whole cycle — every monitored title, every anime numbering
        // bridge, the context bank built over them — would be assembled only to
        // be thrown away. The worker's tick is deliberately faster than the
        // cadence, so most ticks land here.
        let Some(due_indexers) = self.rss_cycle_due_indexers().await else {
            debug!("RSS sync: no indexer is due and nothing is pending, skipping");
            metrics::counter!("scryer_rss_sync_total", "outcome" => "not_due").increment(1);
            metrics::histogram!("scryer_rss_sync_duration_seconds")
                .record(sync_start.elapsed().as_secs_f64());
            return Ok(RssSyncReport::default());
        };
        // The scopes below are narrowed against the indexers this cycle can
        // actually reach; an unknown set narrows nothing.
        let mut known_indexers = due_indexers.due;
        known_indexers.extend(due_indexers.deferred);

        debug!("starting RSS sync cycle");

        let availability_settings = self.movie_availability_policies().await?;

        // The scopes that hold monitored titles, as one grouped read. This
        // used to be every title row in the catalog, kept for the whole cycle
        // so a bank could be indexed over it.
        let mut library_scopes = self
            .services
            .catalog
            .titles
            .monitored_library_scopes()
            .await?;
        // A facet turned off for the instance is frozen: its scopes take no
        // part in the cycle, so none of its titles can match a feed item.
        let disabled_facets = self.disabled_facets().await?;
        if !disabled_facets.is_empty() {
            library_scopes.retain(|(_, facet)| !disabled_facets.contains(facet));
        }

        // Union each monitored library's effective routing. Its overrides have
        // already replaced facet defaults and must not be re-enabled by them.
        //
        // Resolved before matching begins, because a scope whose routing
        // enables no indexer contributes no feed for its titles to match
        // against.
        //
        // Each covered scope keeps its own plan as well: the merged plan says
        // which feeds to fetch, and a feed item may then only match titles
        // whose own library routing allows the indexer it came from.
        let mut rss_plans = Vec::new();
        let mut rss_covered_scopes: HashMap<(String, MediaFacet), Option<IndexerRoutingPlan>> =
            HashMap::new();
        for (library_id, facet) in &library_scopes {
            let plan = self
                .resolve_indexer_routing(Some(library_id), Some(facet.as_str()))
                .await;
            if scope_polls_any_rss_indexer(plan.as_ref(), &known_indexers) {
                rss_covered_scopes.insert((library_id.clone(), facet.clone()), plan.clone());
            }
            rss_plans.push((facet.as_str(), plan));
        }
        let rss_routing = merge_rss_indexer_routing(rss_plans);
        let covered = Arc::new(rss_covered_scopes);
        let covered_for_indexer = covered.clone();
        let no_covered_scopes = covered.is_empty();
        // Candidates are scoped; the collision guard and the spelling lane
        // stay global, because an out-of-scope title is still a collider and
        // still a near-spelling of an in-scope one.
        //
        // A feed item named after an anime cour carries a name the catalog
        // keeps only in the numbering bridge. The projection carries those
        // names now, so the cycle no longer reads a bridge per anime title.
        let title_context_bank = TitleContextBank::new(
            crate::import_title_resolution::MonitoredTitleMatcher::new(
                self.services.catalog.titles.clone(),
            )
            .with_reference_names(self.services.library.reference_bundle.clone()),
            move |title: &Title| {
                covered.contains_key(&(title.library_id.clone(), title.facet.clone()))
            },
        )
        .with_indexer_admission(
            move |title: &Title, indexer_id: &str, categories: &[String]| {
                covered_for_indexer
                    .get(&(title.library_id.clone(), title.facet.clone()))
                    .is_some_and(|plan| {
                        library_routing_admits_indexer(plan.as_ref(), indexer_id, categories)
                    })
            },
        );

        if no_covered_scopes {
            debug!("RSS sync: no monitored titles in an RSS-routed scope, skipping");
            metrics::counter!("scryer_rss_sync_total", "outcome" => "no_titles").increment(1);
            metrics::histogram!("scryer_rss_sync_duration_seconds")
                .record(sync_start.elapsed().as_secs_f64());
            return Ok(RssSyncReport::default());
        }

        // Load the unknown-age set before applying the process-local GUID
        // filter, which now runs on each feed page as it arrives: an
        // unknown-age row must accept a later observation of the same release
        // when the indexer finally supplies its publish time. Manual-review
        // rows do not re-enter the automatic candidate set by themselves, but
        // a later valid feed observation must still bypass the seen filter so
        // it can hydrate and re-evaluate one.
        let active_unknown_age = self
            .services
            .workflow
            .pending_releases
            .list_active_release_age_unknown_pending_releases()
            .await
            .unwrap_or_else(|error| {
                warn!(error = %error, "RSS sync: failed to load unknown-age pending releases");
                Vec::new()
            });
        let unknown_age = RssUnknownAgeBypass {
            identities: active_unknown_age
                .iter()
                .map(|pending| pending.release_identity.clone())
                .collect(),
            listing_prefixes: active_unknown_age
                .iter()
                .filter(|pending| pending.release_identity.starts_with("listing:"))
                .map(pending_release_as_rss_result)
                .map(|release| rss_listing_identity_prefix(&release))
                .collect(),
        };
        drop(active_unknown_age);

        // Dedup against previously seen GUIDs (in-memory, resets on restart).
        // The cycle opens here; every page is observed into it as it arrives,
        // and the polled indexers are capped once the feed is drained.
        let initial_seen_count = {
            let mut seen_guids = self.runtime.acquisition.rss_seen_guids.write().await;
            let initial_seen_count = seen_guids.len();
            seen_guids.begin_cycle();
            initial_seen_count
        };

        // Fetch RSS feed (empty query = latest releases) from all indexers,
        // one page at a time. Each page is filtered, matched in batches and
        // dropped before the next is taken, so a cycle holds one page plus
        // the releases that matched a monitored title, not every indexer's
        // whole feed. The bounded sink makes a finished poll wait for the
        // page ahead of it to be consumed.
        let (page_tx, mut page_rx) = tokio::sync::mpsc::channel(RSS_FEED_PAGES_IN_FLIGHT);
        let page_sink = crate::IndexerSearchPageSink::new(page_tx, RSS_FEED_PAGES_IN_FLIGHT);
        let feed_cancel = tokio_util::sync::CancellationToken::new();
        let mut producer = self.services.integrations.indexer_client.search_stream(
            String::new(), // empty query = RSS feed
            HashMap::new(),
            None, // no category filter
            None, // no facet hint
            None, // no ID-search facet override
            None, // categories are owned by each indexer's routing entry
            rss_routing,
            SearchMode::Auto,
            IndexerErrorOperation::RssSync,
            None,
            None,
            None,
            None, // an RSS poll has no subject, so no year
            vec![],
            None,
            feed_cancel.clone(),
            page_sink,
        );

        let mut intake = RssCycleIntake::default();
        let mut feed_response = None;
        let mut page_source_open = true;
        let mut intake_error = None;
        while feed_response.is_none() || page_source_open {
            tokio::select! {
                response = &mut producer, if feed_response.is_none() => {
                    feed_response = Some(response);
                }
                page = page_rx.recv(), if page_source_open => match page {
                    // The page (and its sink reservation) lives until it is
                    // ingested, so the producer is held back meanwhile.
                    Some(mut page) => {
                        let results = std::mem::take(&mut page.results);
                        // Ingesting writes; the feed read may hold the
                        // writer gate, so it stays polled meanwhile.
                        let ingest = self.ingest_rss_feed_page(
                            results, &unknown_age, &title_context_bank, &mut intake,
                        );
                        if let Err(error) = crate::helpers::while_polling(
                            ingest,
                            producer.as_mut(),
                            &mut feed_response,
                        )
                        .await
                        {
                            intake_error = Some(error);
                            break;
                        }
                        drop(page);
                    }
                    None => page_source_open = false,
                },
            }
        }
        if intake_error.is_none() {
            match feed_response {
                // Results the client returned instead of streaming them.
                Some(Ok(response)) if !response.results.is_empty() => {
                    if let Err(error) = self
                        .ingest_rss_feed_page(
                            response.results,
                            &unknown_age,
                            &title_context_bank,
                            &mut intake,
                        )
                        .await
                    {
                        intake_error = Some(error);
                    }
                }
                Some(Ok(_)) | None => {}
                Some(Err(err)) => {
                    // A temporary feed failure must not suppress already-held
                    // releases. They are re-evaluated through this same pass.
                    warn!(error = %err, "RSS sync: failed to fetch RSS feed from indexers; evaluating active pending releases");
                }
            }
        }
        // A failed intake stops every poll still running before the cycle
        // closes, exactly as the feed read used to end before matching began.
        feed_cancel.cancel();
        drop(producer);
        drop(page_rx);

        self.runtime
            .acquisition
            .rss_seen_guids
            .write()
            .await
            .cap_polled_indexers();

        let (resident_kib, peak_resident_kib) = process_resident_kib();
        info!(
            pages = intake.pages,
            fetched = intake.fetched,
            fetched_approx_bytes = intake.fetched_bytes,
            new_count = intake.new,
            previously_seen = initial_seen_count,
            matched = intake.matched,
            retained_matched = intake.retained,
            peak_live_results = intake.peak_live,
            resident_kib,
            peak_resident_kib,
            "RSS sync: feed intake finished"
        );
        if let Some(error) = intake_error {
            return Err(error);
        }

        // Active pending rows are merged below by their durable title
        // association, so a changed title parser cannot strand a previously
        // accepted release. Loaded after the feed, as before streaming.
        let active_pending = self
            .services
            .workflow
            .pending_releases
            .list_waiting_pending_releases()
            .await
            .unwrap_or_else(|error| {
                warn!(error = %error, "RSS sync: failed to load active pending releases");
                Vec::new()
            });

        let RssCycleIntake {
            mut matched_by_title,
            mut matched_identities,
            matched: matched_count,
            new: total_new,
            ..
        } = intake;

        let pending_count = active_pending.len();
        for pending in active_pending {
            let title_id = pending.title_id.clone();
            let mut result = pending_release_as_rss_result(&pending);
            // A replay is scored with the row's frozen listing facts, never
            // with the synthetic listing rebuilt from the row.
            result.release_listing_json =
                ReleaseListingSnapshot::json_for_pending_release(&pending, now);
            if matched_identities
                .entry(title_id.clone())
                .or_default()
                .insert(rss_release_identity(&result))
            {
                matched_by_title.entry(title_id).or_default().push(result);
            }
        }

        // Titles an earlier cycle matched but ran out of budget for keep the
        // order it left them in; this cycle's own titles are in a stable
        // order. The two lanes take turns, so carried titles alone can never
        // fill a cycle while a fresh one waits.
        let (carried, fresh_leads) = {
            let mut state = self
                .runtime
                .acquisition
                .rss_unprocessed_titles
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            (std::mem::take(&mut state.titles), state.fresh_leads)
        };
        let mut carried_titles: Vec<String> = Vec::with_capacity(carried.len());
        let mut ordered: HashSet<String> = HashSet::new();
        for (title_id, releases) in carried {
            if !releases.is_empty() {
                let identities = matched_identities.entry(title_id.clone()).or_default();
                let target = matched_by_title.entry(title_id.clone()).or_default();
                for release in releases {
                    if identities.insert(rss_release_identity(&release)) {
                        target.push(release);
                    }
                }
            }
            // A title restored after a restart carries no releases of its
            // own: it keeps its turn only when this cycle matched it again.
            if matched_by_title.contains_key(&title_id) && ordered.insert(title_id.clone()) {
                carried_titles.push(title_id);
            }
        }
        let mut fresh_titles = matched_by_title
            .keys()
            .filter(|title_id| !ordered.contains(*title_id))
            .cloned()
            .collect::<Vec<_>>();
        fresh_titles.sort();
        drop(ordered);
        let carried_count = carried_titles.len();
        let fresh_count = fresh_titles.len();
        let title_order = interleave_rss_title_lanes(carried_titles, fresh_titles, fresh_leads);

        debug!(
            matched = matched_count,
            titles_matched = matched_by_title.len(),
            active_pending = pending_count,
            "RSS sync: matched releases to monitored titles"
        );

        // Snapshot download client state
        let dl_snapshot = super::acquisition_workflow::DownloadClientSnapshot::fetch(self).await;
        let delay_profiles = self.load_delay_profiles().await;
        let mut pass = RssPassState {
            movie_facet_disabled: disabled_facets.contains(&MediaFacet::Movie),
            ..RssPassState::default()
        };
        let mut report = RssSyncReport {
            releases_fetched: total_new,
            releases_matched: matched_count,
            ..Default::default()
        };

        // For each matched title, score and potentially grab. By design,
        // target-ness is derived from library state at match time — a monitored
        // scope that is missing or below cutoff — never gated on a pre-existing
        // wanted row. The activity ledger row, when present, still supplies
        // upgrade state and is created on the first anchored write.
        if !pass.movie_facet_disabled {
            pass.following_series_movies =
                match crate::import_workflow::film_link::following_series_movie_link_ids_for_titles(
                    self,
                    &title_order,
                )
                .await
                {
                    Ok(following) => FollowingSeriesMovies::Read(following),
                    Err(err) => {
                        warn!(error = %err, "RSS sync: failed to load the film links of series movies");
                        FollowingSeriesMovies::Failed
                    }
                };
        }
        let locked_titles = self.location_owned_title_ids().await?;
        // Every matched title's quality profiles in one batch, so each title
        // visit judges its added profiles without a read of its own. When no
        // library adds a quality profile every title has only main, so nothing
        // is read. A failed batch leaves each visit to read its own.
        let main_only_profiles =
            matches!(self.added_profile_keys().await, Ok(keys) if keys.is_empty());
        let mut profile_slots_by_title = if main_only_profiles {
            None
        } else {
            match self
                .services
                .library
                .quality_profile_slots
                .effective_profile_slots_for_titles(&title_order)
                .await
            {
                Ok(slots) => Some(slots),
                Err(error) => {
                    warn!(error = %error, "RSS sync: failed to read added quality profiles");
                    None
                }
            }
        };
        // Every matched series' scene numbering in one batch, so each title
        // visit routes its releases without three reads of its own. A single
        // title reads its own; a failed batch leaves each visit to read its
        // own.
        if title_order.len() > 1 {
            pass.scene_numbering = self.read_ahead_scene_numbering(&title_order).await;
        }
        let mut titles_processed = 0usize;
        let mut carry_over = Vec::new();
        let mut title_durations = Vec::with_capacity(title_order.len());
        let mut title_started: Option<std::time::Instant> = None;
        for (index, title_id) in title_order.iter().enumerate() {
            if let Some(started) = title_started.take() {
                title_durations.push(started.elapsed());
            }
            if index > 0 && std::time::Instant::now() >= deadline {
                carry_over = title_order[index..]
                    .iter()
                    .filter_map(|title_id| {
                        matched_by_title
                            .remove(title_id)
                            .map(|releases| (title_id.clone(), releases))
                    })
                    .collect::<Vec<_>>();
                info!(
                    processed = titles_processed,
                    remaining = carry_over.len(),
                    budget_secs = budget.as_secs(),
                    "RSS sync: cycle budget reached; the remaining titles continue next cycle"
                );
                break;
            }
            titles_processed += 1;
            title_started = Some(std::time::Instant::now());
            let Some(releases) = matched_by_title.remove(title_id) else {
                continue;
            };
            if locked_titles.contains(title_id) {
                continue;
            }
            let title = match self.services.catalog.titles.get_by_id(title_id).await {
                Ok(Some(t)) => t,
                _ => continue,
            };
            if !title.monitored {
                continue;
            }

            // For series, we need to match individual episodes
            let has_episodes = self
                .facet_registry
                .get(&title.facet)
                .map_or_default(|h| h.has_episodes());

            // D18: one submission read per title, shared by every scope this
            // pass touches.
            let queue = self.title_queue_snapshot(&title.id, &dl_snapshot).await;
            let queue = queue.as_ref();
            let mut context = RssTitleContext::new(&title.id);
            if main_only_profiles {
                context
                    .reads
                    .seed_effective_profile_slots(vec![scryer_domain::EffectiveProfileSlot::Main]);
            } else if let Some(slots_by_title) = profile_slots_by_title.as_mut() {
                context.reads.seed_effective_profile_slots(
                    slots_by_title.remove(&title.id).unwrap_or_default(),
                );
            }

            if has_episodes {
                // For series: route each release to its covered episode(s) or
                // pack, gated on per-scope monitoring + missing/below-cutoff.
                self.process_rss_series_releases(
                    &title,
                    &releases,
                    &mut context,
                    &dl_snapshot,
                    queue,
                    &delay_profiles,
                    &mut pass,
                    &mut report,
                    &now,
                )
                .await;
                self.process_rss_series_movie_releases(
                    &title,
                    &releases,
                    &mut context,
                    &dl_snapshot,
                    queue,
                    &delay_profiles,
                    &mut pass,
                    &mut report,
                    &now,
                )
                .await;
            } else {
                // For movies: the monitored title is a target while it has no
                // primary file or sits below cutoff. Availability gates active
                // grabs the same way the derived movie target set does.
                if super::targets::movie_availability_decision_for_title(
                    &title,
                    &availability_settings,
                    &now,
                )
                .status
                    != crate::types::MovieAvailabilityStatus::Available
                {
                    continue;
                }
                self.process_rss_title_releases(
                    &title,
                    &releases,
                    &mut context,
                    &dl_snapshot,
                    queue,
                    &delay_profiles,
                    &mut pass,
                    &mut report,
                    &now,
                )
                .await;
            }
        }

        if let Some(started) = title_started.take() {
            title_durations.push(started.elapsed());
        }
        let carried_over = carry_over.len();
        let carry_over_ids = carry_over
            .iter()
            .map(|(title_id, _)| title_id.clone())
            .collect::<Vec<_>>();
        {
            let mut state = self
                .runtime
                .acquisition
                .rss_unprocessed_titles
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // A cycle out of budget hands the first turn to the other lane;
            // one that reached every title leaves nothing to take turns over.
            state.fresh_leads = !carry_over.is_empty() && !fresh_leads;
            state.titles = carry_over;
        }
        self.persist_rss_carry_over(carry_over_ids).await;

        self.reconcile_release_age_unknown_pending(&now).await;

        title_durations.sort_unstable();
        let (resident_kib, peak_resident_kib) = process_resident_kib();
        info!(
            fetched = report.releases_fetched,
            matched = report.releases_matched,
            grabbed = report.releases_grabbed,
            held = report.releases_held,
            carried_titles = carried_count,
            fresh_titles = fresh_count,
            titles_processed,
            titles_carried_over = carried_over,
            title_p50_ms = rss_title_duration_percentile_ms(&title_durations, 50),
            title_p95_ms = rss_title_duration_percentile_ms(&title_durations, 95),
            resident_kib,
            peak_resident_kib,
            "RSS sync cycle completed"
        );

        metrics::counter!("scryer_rss_sync_total", "outcome" => "completed").increment(1);
        metrics::histogram!("scryer_rss_sync_duration_seconds")
            .record(sync_start.elapsed().as_secs_f64());
        metrics::counter!("scryer_rss_releases_fetched_total")
            .increment(report.releases_fetched as u64);
        metrics::counter!("scryer_rss_releases_matched_total")
            .increment(report.releases_matched as u64);
        metrics::counter!("scryer_rss_releases_grabbed_total")
            .increment(report.releases_grabbed as u64);

        Ok(report)
    }

    /// Unknown publication times can never authorize an automatic grab. Once
    /// the current policy's observation window has elapsed, keep the row for
    /// an operator rather than silently retrying it forever.
    async fn reconcile_release_age_unknown_pending(&self, now: &DateTime<Utc>) {
        let pending = match self
            .services
            .workflow
            .pending_releases
            .list_active_release_age_unknown_pending_releases()
            .await
        {
            Ok(pending) => pending,
            Err(error) => {
                warn!(error = %error, "RSS sync: failed to load unknown-age pending releases");
                return;
            }
        };
        if pending.is_empty() {
            self.runtime
                .acquisition
                .rss_unknown_age_last_warned_at
                .write()
                .await
                .clear();
            return;
        }

        let profiles = self.load_delay_profiles().await;
        let mut warned_indexers = HashMap::<String, (usize, String)>::new();
        for release in pending {
            let Some(first_seen_at) = crate::quality_profile::parse_published_at(&release.added_at)
            else {
                continue;
            };
            let Some(title) = self
                .services
                .catalog
                .titles
                .get_by_id(&release.title_id)
                .await
                .ok()
                .flatten()
            else {
                continue;
            };
            let Some(profile) = crate::delay_profile::resolve_delay_profile(
                &profiles,
                &title.legacy_tag_bag(),
                &title.facet,
                &title.library_id,
            ) else {
                continue;
            };
            if *now
                < profile
                    .release_age_unknown_escalation_deadline(release.source_kind, first_seen_at)
            {
                let indexer = release
                    .indexer_id
                    .clone()
                    .or(release.indexer_source.clone())
                    .unwrap_or_else(|| "unknown indexer".to_string());
                let entry = warned_indexers
                    .entry(indexer)
                    .or_insert((0, release.last_observed_at.clone()));
                entry.0 += 1;
                if release.last_observed_at > entry.1 {
                    entry.1 = release.last_observed_at.clone();
                }
                continue;
            }
            if let Err(error) = self
                .services
                .workflow
                .pending_releases
                .mark_release_age_unknown_pending_release_needs_review(
                    &release.id,
                    ReleaseAutoDecisionCode::ReleaseAgeUnknown.as_str(),
                )
                .await
            {
                warn!(
                    error = %error,
                    release = release.release_title.as_str(),
                    "RSS sync: failed to escalate unknown-age pending release for review"
                );
            }
        }
        let mut last_warned_at = self
            .runtime
            .acquisition
            .rss_unknown_age_last_warned_at
            .write()
            .await;
        last_warned_at.retain(|indexer, _| warned_indexers.contains_key(indexer));
        for (indexer, (count, last_observation)) in warned_indexers {
            if last_warned_at
                .get(&indexer)
                .is_some_and(|last_warning| *now - *last_warning < chrono::Duration::hours(1))
            {
                continue;
            }
            warn!(
                indexer = indexer.as_str(),
                count,
                last_observation = last_observation.as_str(),
                "RSS sync: releases remain pending because this indexer omitted publication time"
            );
            last_warned_at.insert(indexer, *now);
        }
    }

    /// One title's in-flight submissions and their tracked states, read **once
    /// per title per sync** rather than once per scope.
    ///
    /// The RSS lane visits every monitored scope of a title in one pass, so the
    /// per-scope read D18 needs would be one query per episode of a 24-episode
    /// series. `None` means "no queued pseudo-incumbents": either the title has
    /// no submissions at all, or the client queue could not be listed, in which
    /// case the honest answer is not "nothing is queued" — it is the lane's own
    /// conservative skip, which `evaluate_auto_candidate` still applies through
    /// `DownloadClientSnapshot::is_active`.
    async fn title_queue_snapshot(
        &self,
        title_id: &str,
        dl_snapshot: &super::acquisition_workflow::DownloadClientSnapshot,
    ) -> Option<TitleQueueSnapshot> {
        if dl_snapshot.queue_listing_failed() {
            return None;
        }
        let submissions = self
            .services
            .workflow
            .download_submissions
            .list_for_title(title_id)
            .await
            .unwrap_or_default();
        if submissions.is_empty() {
            return None;
        }
        let identities = submissions
            .iter()
            .map(crate::contracts::ClientJobLocator::from_submission)
            .collect::<Vec<_>>();
        let tracked_states = self
            .services
            .workflow
            .download_submissions
            .list_identity_tracked_states_for_client_items(&identities)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(identity, state)| {
                scryer_domain::TrackedDownloadState::from_str_opt(&state)
                    .map(|state| (identity, state))
            })
            .collect();
        Some(TitleQueueSnapshot {
            submissions,
            tracked_states,
        })
    }

    /// Process RSS releases matched to a movie title. Target-ness is the
    /// monitored title being missing or below cutoff; the state row, if any,
    /// only supplies upgrade/pause state.
    #[expect(
        clippy::too_many_arguments,
        reason = "RSS movie processing threads grab state, timing, and scoring context together"
    )]
    async fn process_rss_title_releases(
        &self,
        title: &Title,
        releases: &[IndexerSearchResult],
        context: &mut RssTitleContext,
        dl_snapshot: &super::acquisition_workflow::DownloadClientSnapshot,
        queue: Option<&TitleQueueSnapshot>,
        delay_profiles: &[DelayProfile],
        pass: &mut RssPassState,
        report: &mut RssSyncReport,
        now: &DateTime<Utc>,
    ) {
        let category = self
            .facet_registry
            .get(&title.facet)
            .map(|h| h.search_category().to_string())
            .unwrap_or_else(|| "movie".to_string());

        let tvdb_id = title
            .external_ids
            .iter()
            .find(|id| id.source == "tvdb")
            .map(|id| id.value.clone());
        let parse_context = build_release_parse_context(title, None, None, Some(category.as_str()));

        // Each of the title's quality profiles judges the feed on its own.
        for profile_slot in self.rss_profile_slots(context).await {
            // The activity ledger row is optional: when absent, an unpersisted
            // view stands in and is materialized on the first anchored write.
            let wanted = match self
                .find_wanted_state_for_scope_in_slot(&title.id, None, None, None, &profile_slot)
                .await
            {
                Ok(Some(existing)) => existing,
                Ok(None) => {
                    let mut view =
                        self.new_wanted_state_view(title, "movie", None, None, None, None);
                    view.profile_slot = profile_slot.clone();
                    view
                }
                Err(err) => {
                    warn!(
                        title_id = title.id.as_str(),
                        error = %err,
                        "RSS sync: failed to load movie acquisition state"
                    );
                    // One profile's failure never costs the title's others
                    // their turn at the feed.
                    continue;
                }
            };
            // A user pause is honored even against a monitored missing scope.
            if wanted.status == AcquisitionScopeStatus::Paused {
                continue;
            }
            let quality_profile_override =
                match self.rss_added_quality_profile(context, &profile_slot).await {
                    Ok(profile) => profile,
                    Err(err) => {
                        warn!(
                            title_id = title.id.as_str(),
                            error = %err,
                            "RSS sync: failed to resolve the added quality profile"
                        );
                        continue;
                    }
                };

            // Score all releases against quality profile
            let scored = match self
                .score_rss_releases(
                    context,
                    releases,
                    &title.id,
                    &title.library_id,
                    title.imdb_id.clone(),
                    tvdb_id.clone(),
                    Some(category.clone()),
                    title.options.quality_profile_id.as_deref(),
                    title.runtime_minutes,
                    &parse_context,
                    None,
                    None,
                    None,
                    quality_profile_override,
                    &profile_slot,
                    *now,
                )
                .await
            {
                Ok(s) => s,
                Err(err) => {
                    warn!(
                        title = title.name.as_str(),
                        error = %err,
                        "RSS sync: failed to score releases"
                    );
                    continue;
                }
            };

            // Try to grab the best candidate using the same logic as acquisition
            self.try_grab_rss_release(
                &context.reads,
                title,
                &wanted,
                &scored,
                &category,
                None,
                dl_snapshot,
                queue,
                delay_profiles,
                pass,
                report,
                now,
            )
            .await;
        }
    }

    /// The title's quality profiles RSS judges a scope for: main first, then
    /// each added profile, from the visit's memo.
    async fn rss_profile_slots(
        &self,
        context: &RssTitleContext,
    ) -> Vec<scryer_domain::ProfileSlot> {
        let mut slots = vec![scryer_domain::ProfileSlot::main()];
        match context.reads.effective_profile_slots(self).await {
            Ok(effective) => slots.extend(
                effective
                    .iter()
                    .map(scryer_domain::EffectiveProfileSlot::profile_slot)
                    .filter(|slot| !slot.is_main()),
            ),
            Err(error) => warn!(
                error = %error,
                "RSS sync: failed to read the title's added quality profiles; judging main only"
            ),
        }
        slots
    }

    /// The added quality profile RSS scores a feed under, or `None` for main.
    async fn rss_added_quality_profile(
        &self,
        context: &RssTitleContext,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<Option<crate::QualityProfile>> {
        if profile_slot.is_main() {
            return Ok(None);
        }
        let slots = context.reads.effective_profile_slots(self).await?;
        self.added_quality_profile_from_slots(&slots, profile_slot)
            .await
            .map(Some)
    }

    /// The scene numbering of every series among `title_ids`, read with one
    /// batched title read and one batched reference read. `None` when either
    /// read fails.
    async fn read_ahead_scene_numbering(
        &self,
        title_ids: &[String],
    ) -> Option<SceneNumberingReadAhead> {
        let titles = match self.services.catalog.titles.get_by_ids(title_ids).await {
            Ok(titles) => titles,
            Err(error) => {
                warn!(error = %error, "RSS sync: failed to read matched titles for scene numbering");
                return None;
            }
        };
        let asked = titles
            .iter()
            .filter(|title| crate::facet_definition(&title.facet).has_episodes)
            .filter_map(|title| {
                tvdb_id_from_external_ids(&title.external_ids).and_then(|id| id.parse::<i64>().ok())
            })
            .collect::<HashSet<_>>();
        if asked.is_empty() {
            return Some(SceneNumberingReadAhead {
                asked,
                shows: HashMap::new(),
            });
        }
        let ids = asked.iter().copied().collect::<Vec<_>>();
        match self
            .services
            .library
            .reference_bundle
            .series_reference_names(&ids)
            .await
        {
            Ok(series) => Some(SceneNumberingReadAhead {
                asked,
                shows: series
                    .into_iter()
                    .filter_map(|names| Some((names.tvdb_id, names.scene?)))
                    .collect(),
            }),
            Err(error) => {
                warn!(error = %error, "RSS sync: failed to read scene numbering");
                None
            }
        }
    }

    /// Process RSS releases matched to a series title. Single-episode postings
    /// converge per episode; multi-episode/season packs converge once at pack
    /// granularity, never fanned out to per-episode rows.
    #[expect(
        clippy::too_many_arguments,
        reason = "RSS series processing carries per-episode routing state through one workflow step"
    )]
    async fn process_rss_series_releases(
        &self,
        title: &Title,
        releases: &[IndexerSearchResult],
        context: &mut RssTitleContext,
        dl_snapshot: &super::acquisition_workflow::DownloadClientSnapshot,
        queue: Option<&TitleQueueSnapshot>,
        delay_profiles: &[DelayProfile],
        pass: &mut RssPassState,
        report: &mut RssSyncReport,
        now: &DateTime<Utc>,
    ) {
        let category = self
            .facet_registry
            .get(&title.facet)
            .map(|h| h.search_category().to_string())
            .unwrap_or_else(|| "series".to_string());

        let tvdb_id = title
            .external_ids
            .iter()
            .find(|id| id.source == "tvdb")
            .map(|id| id.value.clone());
        // The series' scene names, read once per title: the season each
        // season-scoped name stands for, and an anime's per-season names.
        let scene_numbering = match (
            crate::facet_definition(&title.facet).has_episodes,
            tvdb_id_from_external_ids(&title.external_ids).and_then(|id| id.parse::<i64>().ok()),
        ) {
            (true, Some(tvdb)) => match pass
                .scene_numbering
                .as_ref()
                .and_then(|read_ahead| read_ahead.get(tvdb))
            {
                Some(show) => show,
                None => self.scene_numbering(tvdb).await.unwrap_or_default(),
            },
            _ => None,
        };
        let title_parse_context =
            crate::quality::release_parser::build_release_parse_context_with_alias_seasons(
                title,
                None,
                Some(category.as_str()),
                &scene_numbering
                    .as_ref()
                    .map(|show| crate::acquisition::match_facts::title_alias_seasons(title, show))
                    .unwrap_or_default(),
            );

        let catalog_episodes = context.reads.episodes(self).await.unwrap_or_default();
        let catalog_collections = context.reads.collections(self).await.unwrap_or_default();
        let episodes_by_id = catalog_episodes
            .iter()
            .map(|episode| (episode.id.clone(), episode.clone()))
            .collect::<HashMap<_, _>>();
        let absolute_scale = scryer_domain::AbsoluteScale::for_catalog(catalog_episodes.iter());
        let monitored_collection_ids = catalog_collections
            .iter()
            .filter(|collection| collection.monitored)
            .map(|collection| collection.id.clone())
            .collect::<HashSet<_>>();
        // A bridged title has to be translated before it is routed: a feed
        // item named `S04E20` belongs to the episode the bridge says it is, not
        // to the season-4 slot the catalog does not have. Loaded once per
        // title; `None` for every title with no stored bridge.
        let anime_numbering_bridge = context
            .reads
            .anime_numbering_bridge(self)
            .await
            .unwrap_or_default();
        let scene_season_names = scene_numbering
            .as_ref()
            .filter(|_| crate::facet_definition(&title.facet).uses_absolute_numbering)
            .map(crate::acquisition::match_facts::scene_season_names)
            .unwrap_or_default();

        // Route single-episode postings per episode; keep pack items (absolute
        // ranges and season packs) whole so each pack is evaluated once.
        let mut by_episode: HashMap<String, Vec<IndexerSearchResult>> = HashMap::new();
        let mut pack_items: Vec<(
            crate::acquisition_coverage::ReleaseCoverage,
            IndexerSearchResult,
        )> = Vec::new();
        let mut seen_pack_keys: HashSet<String> = HashSet::new();
        for release in releases {
            let mut parsed =
                parse_release_metadata_for_target(&release.title, &title_parse_context);
            let numbering = if crate::anime_numbering::apply_scene_season_name(
                title,
                &catalog_episodes,
                &scene_season_names,
                &mut parsed,
            ) {
                crate::anime_numbering::NumberingResolution::Unchanged
            } else {
                crate::anime_numbering::translate_release_numbering(
                    anime_numbering_bridge.as_ref(),
                    title,
                    &catalog_episodes,
                    &mut parsed,
                    release
                        .published_at
                        .as_deref()
                        .and_then(crate::quality_profile::parse_published_at)
                        .map(|published| published.date_naive()),
                )
            };
            if numbering.is_ambiguous() {
                // Unplaceable: routing it anywhere would be a guess, and the
                // scoring pass would refuse it on arrival anyway.
                continue;
            }
            let coverage = crate::acquisition_coverage::resolve_release_coverage(
                &parsed,
                &catalog_episodes,
                &catalog_collections,
                None,
            );
            match &coverage {
                crate::acquisition_coverage::ReleaseCoverage::SingleEpisode(episode_id) => {
                    by_episode
                        .entry(episode_id.clone())
                        .or_default()
                        .push(release.clone());
                }
                crate::acquisition_coverage::ReleaseCoverage::EpisodeSet(episode_ids) => {
                    let pack_key = format!("set:{}", episode_ids.join(","));
                    if seen_pack_keys.insert(pack_key) {
                        pack_items.push((coverage, release.clone()));
                    }
                }
                crate::acquisition_coverage::ReleaseCoverage::Collection(collection_id) => {
                    let pack_key = format!("collection:{collection_id}");
                    if seen_pack_keys.insert(pack_key) {
                        pack_items.push((coverage, release.clone()));
                    }
                }
                crate::acquisition_coverage::ReleaseCoverage::Title
                | crate::acquisition_coverage::ReleaseCoverage::Unknown => {}
            }
        }

        let profile_slots = self.rss_profile_slots(context).await;
        for (episode_id, episode_releases) in &by_episode {
            let Some(episode_record) = episodes_by_id.get(episode_id).cloned() else {
                continue;
            };
            // Target-ness: the episode and its owning collection must be
            // monitored. Missing vs below-cutoff vs satisfied is decided by the
            // cutoff/upgrade gate in `try_grab_rss_release`. The state row is
            // optional and, when present, only supplies upgrade/pause state.
            if !Self::rss_episode_scope_is_target(&episode_record, &monitored_collection_ids) {
                continue;
            }
            let episode_parse_context = build_release_parse_context(
                title,
                Some(&episode_record),
                None,
                Some(category.as_str()),
            );
            let absolute_episode = absolute_scale.episode_absolute(&episode_record);
            let owned_releases: Vec<IndexerSearchResult> = episode_releases.to_vec();

            // Each of the title's quality profiles judges the episode on its own.
            for profile_slot in &profile_slots {
                let wanted = match self
                    .find_wanted_state_for_scope_in_slot(
                        &title.id,
                        Some(episode_id),
                        None,
                        None,
                        profile_slot,
                    )
                    .await
                {
                    Ok(Some(existing)) if existing.status == AcquisitionScopeStatus::Paused => {
                        continue;
                    }
                    Ok(Some(existing)) => existing,
                    Ok(None) => {
                        let mut view = self.new_wanted_state_view(
                            title,
                            "episode",
                            Some(episode_id.clone()),
                            episode_record.collection_id.clone(),
                            None,
                            episode_record.season_number.clone(),
                        );
                        view.profile_slot = profile_slot.clone();
                        view
                    }
                    Err(_) => continue,
                };
                let Ok(quality_profile_override) =
                    self.rss_added_quality_profile(context, profile_slot).await
                else {
                    continue;
                };

                // Score these releases
                let scored = match self
                    .score_rss_releases(
                        context,
                        &owned_releases,
                        &title.id,
                        &title.library_id,
                        title.imdb_id.clone(),
                        tvdb_id.clone(),
                        Some(category.clone()),
                        title.options.quality_profile_id.as_deref(),
                        title.runtime_minutes,
                        &episode_parse_context,
                        episode_record
                            .season_number
                            .as_deref()
                            .and_then(|value| value.parse::<u32>().ok()),
                        episode_record
                            .episode_number
                            .as_deref()
                            .and_then(|value| value.parse::<u32>().ok()),
                        absolute_episode,
                        quality_profile_override,
                        profile_slot,
                        *now,
                    )
                    .await
                {
                    Ok(s) => s,
                    Err(_) => continue,
                };

                self.try_grab_rss_release(
                    &context.reads,
                    title,
                    &wanted,
                    &scored,
                    &category,
                    None,
                    dl_snapshot,
                    queue,
                    delay_profiles,
                    pass,
                    report,
                    now,
                )
                .await;
            }
        }

        for (coverage, release) in pack_items {
            // Each of the title's quality profiles judges the pack on its own,
            // as it would if it were the title's only profile.
            for profile_slot in &profile_slots {
                self.process_rss_pack_release(
                    title,
                    context,
                    &coverage,
                    &release,
                    &category,
                    tvdb_id.as_deref(),
                    &catalog_episodes,
                    &monitored_collection_ids,
                    profile_slot,
                    dl_snapshot,
                    queue,
                    delay_profiles,
                    pass,
                    report,
                    now,
                )
                .await;
            }
        }
    }

    /// Whether an episode scope is a monitorable RSS target: the episode
    /// and its owning collection are monitored, its type is known, and the
    /// order the series follows has a place for it.
    /// Missing vs below-cutoff vs satisfied is decided downstream — the cutoff
    /// early-return inside `try_grab_rss_release` is authoritative for "satisfied → skip", so a
    /// below-cutoff episode with a file still flows through for upgrade.
    fn rss_episode_scope_is_target(
        episode: &Episode,
        monitored_collection_ids: &HashSet<String>,
    ) -> bool {
        if !episode.monitored
            || !episode.episode_type.is_known()
            || episode.is_outside_episode_order()
        {
            return false;
        }
        episode
            .collection_id
            .as_deref()
            .is_none_or(|collection_id| monitored_collection_ids.contains(collection_id))
    }

    /// The submission scope a pack release is judged against.
    ///
    /// A **full-season** release is a `Collection`; a **partial batch** —
    /// `Show - 01-05` — is an `EpisodeSet` over the episodes it actually covers.
    /// Under `SubjectIntent::Grab` both are per-member subjects (D8 as amended),
    /// so the difference is only *which* episodes are in scope: a batch's own
    /// five, or the season's monitored members. Giving a batch the season's
    /// scope refused every batch for a currently-airing season for the whole run
    /// and, in the other direction, admitted a five-episode batch because
    /// episode 11 was missing.
    ///
    /// Total, not `Option`: `pack_items` only ever carries these two coverages.
    fn pack_submission_scope(
        coverage: &crate::acquisition_coverage::ReleaseCoverage,
    ) -> SubmissionScope {
        match coverage {
            crate::acquisition_coverage::ReleaseCoverage::EpisodeSet(episode_ids) => {
                SubmissionScope::EpisodeSet {
                    episode_ids: episode_ids.clone(),
                }
            }
            crate::acquisition_coverage::ReleaseCoverage::Collection(collection_id) => {
                SubmissionScope::Collection {
                    collection_id: collection_id.clone(),
                }
            }
            // Only the two pack coverages are pushed into `pack_items`; a
            // season pack anchored on nothing is not a pack.
            other => {
                debug_assert!(false, "pack lane reached with non-pack coverage {other:?}");
                SubmissionScope::Orphan
            }
        }
    }

    /// Evaluate one multi-episode/season pack once at pack granularity.
    /// A pack is a target when ≥1 monitored member episode is missing or below
    /// cutoff and it is not dominated (every member already has a file scoring at
    /// least the pack). The grab anchors to one monitored member's state row and
    /// submits with the pack submission scope and `season_pack: true`.
    #[expect(
        clippy::too_many_arguments,
        reason = "RSS pack evaluation threads catalog, coverage, and grab state through one step"
    )]
    async fn process_rss_pack_release(
        &self,
        title: &Title,
        context: &mut RssTitleContext,
        coverage: &crate::acquisition_coverage::ReleaseCoverage,
        release: &IndexerSearchResult,
        category: &str,
        tvdb_id: Option<&str>,
        catalog_episodes: &[Episode],
        monitored_collection_ids: &HashSet<String>,
        profile_slot: &scryer_domain::ProfileSlot,
        dl_snapshot: &super::acquisition_workflow::DownloadClientSnapshot,
        queue: Option<&TitleQueueSnapshot>,
        delay_profiles: &[DelayProfile],
        pass: &mut RssPassState,
        report: &mut RssSyncReport,
        now: &DateTime<Utc>,
    ) {
        // Monitored member episodes covered by this pack. A pack with no
        // monitored member is not a target for this title.
        let monitored_members = catalog_episodes
            .iter()
            .filter(|episode| coverage.covers_episode(episode))
            .filter(|episode| Self::rss_episode_scope_is_target(episode, monitored_collection_ids))
            .cloned()
            .collect::<Vec<_>>();
        let Some(anchor) = monitored_members.first().cloned() else {
            return;
        };

        // Anchor the grab to the first monitored member's state row (optional;
        // created on the first anchored write). A paused anchor blocks the pack.
        let wanted = match self
            .find_wanted_state_for_scope_in_slot(
                &title.id,
                Some(&anchor.id),
                None,
                None,
                profile_slot,
            )
            .await
        {
            Ok(Some(existing)) if existing.status == AcquisitionScopeStatus::Paused => return,
            Ok(Some(existing)) => existing,
            Ok(None) => {
                let mut view = self.new_wanted_state_view(
                    title,
                    "episode",
                    Some(anchor.id.clone()),
                    anchor.collection_id.clone(),
                    None,
                    anchor.season_number.clone(),
                );
                view.profile_slot = profile_slot.clone();
                view
            }
            Err(_) => return,
        };
        let Ok(quality_profile_override) =
            self.rss_added_quality_profile(context, profile_slot).await
        else {
            return;
        };

        // Parse the pack at title level (no episode anchor): anchoring to a
        // single member would re-classify a season pack as that one episode and
        // collapse the pack scope to a single-episode submission.
        let pack_parse_context = build_release_parse_context(title, None, None, Some(category));
        let season = anchor
            .season_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok());
        let scored = match self
            .score_rss_releases(
                context,
                std::slice::from_ref(release),
                &title.id,
                &title.library_id,
                title.imdb_id.clone(),
                tvdb_id.map(str::to_string),
                Some(category.to_string()),
                title.options.quality_profile_id.as_deref(),
                title.runtime_minutes,
                &pack_parse_context,
                season,
                None,
                None,
                quality_profile_override,
                profile_slot,
                *now,
            )
            .await
        {
            Ok(scored) => scored,
            Err(_) => return,
        };

        // No pack guard here any more. This used to compare the pack's canonical
        // score against members' *stored* `acquisition_score` — a tierless,
        // old-scale number that blocked every pack upgrade until the whole
        // season had been re-imported. The one pack gate is now the per-member
        // admission subject built below, over re-derived bars (D8).
        //
        // The subject has to be the pack's, not the anchor member's: this lane
        // anchors its state row to the first monitored member, and an
        // episode-scoped subject would judge the whole pack on that one episode
        // — refusing a pack that fills eleven missing members because the first
        // one happens to hold a better file.
        //
        // **Which pack scope depends on what the release actually covers.** A
        // full-season release gets the Collection scope; a partial batch —
        // `Show - 01-05` — gets an EpisodeSet over its own five episodes. Both
        // are judged per member at grab (D8 as amended), so a batch that fills
        // four missing episodes is fetched even though the fifth already holds a
        // better file, and a batch reaching into an unaired episode is refused
        // exactly like a mid-season pack.
        let pack_scope = Self::pack_submission_scope(coverage);

        // The submission scope + season_pack flag are derived from the winning
        // release's coverage inside the grab path, so no per-episode fan-out and
        // no duplicate submission of the same pack.
        self.try_grab_rss_release(
            &context.reads,
            title,
            &wanted,
            &scored,
            category,
            Some(pack_scope),
            dl_snapshot,
            queue,
            delay_profiles,
            pass,
            report,
            now,
        )
        .await;
    }

    /// Process RSS releases matched to series-owned movies. Target-ness is
    /// a monitored link that is missing or below cutoff; the state row, if any,
    /// only supplies upgrade/pause state.
    #[expect(
        clippy::too_many_arguments,
        reason = "RSS series-movie processing carries wanted, scoring, and queue state together"
    )]
    async fn process_rss_series_movie_releases(
        &self,
        title: &Title,
        releases: &[IndexerSearchResult],
        context: &mut RssTitleContext,
        dl_snapshot: &super::acquisition_workflow::DownloadClientSnapshot,
        queue: Option<&TitleQueueSnapshot>,
        delay_profiles: &[DelayProfile],
        pass: &mut RssPassState,
        report: &mut RssSyncReport,
        now: &DateTime<Utc>,
    ) {
        let links = match self
            .services
            .catalog
            .shows
            .list_series_movie_links_for_title(&title.id)
            .await
        {
            Ok(links) => links,
            Err(err) => {
                warn!(
                    title_id = title.id.as_str(),
                    error = %err,
                    "RSS sync: failed to load series-movie links"
                );
                return;
            }
        };

        let is_target = |link: &scryer_domain::SeriesMovieLink| {
            link.monitored && (link.metadata_active || link.monitoring_override == Some(true))
        };
        // A series movie that shares its file with a monitored movie title
        // follows that title's imports instead of grabbing, as the wanted
        // walk leaves it out.
        let following = if pass.movie_facet_disabled || !links.iter().any(is_target) {
            HashSet::new()
        } else {
            let read = match &pass.following_series_movies {
                FollowingSeriesMovies::Read(following) => {
                    Ok(following.get(&title.id).cloned().unwrap_or_default())
                }
                FollowingSeriesMovies::Failed => Err(AppError::Repository(
                    "the film links of the pass could not be read".to_string(),
                )),
                FollowingSeriesMovies::NotRead => {
                    crate::import_workflow::film_link::following_series_movie_link_ids(
                        self, &title.id,
                    )
                    .await
                }
            };
            match read {
                Ok(following) => following,
                Err(err) => {
                    warn!(
                        title_id = title.id.as_str(),
                        error = %err,
                        "RSS sync: failed to load the film links of series movies"
                    );
                    return;
                }
            }
        };

        for link in links {
            // Target-ness: a monitored link. Missing vs below-cutoff vs
            // satisfied is decided by the cutoff/upgrade gate downstream.
            if !is_target(&link) || following.contains(&link.id) {
                continue;
            }
            let wanted = match self
                .find_wanted_state_for_scope(&title.id, None, None, Some(&link.id))
                .await
            {
                Ok(Some(existing)) if existing.status == AcquisitionScopeStatus::Paused => continue,
                Ok(Some(existing)) => existing,
                Ok(None) => self.new_wanted_state_view(
                    title,
                    "series_movie",
                    None,
                    None,
                    Some(link.id.clone()),
                    Some("0".to_string()),
                ),
                Err(_) => continue,
            };

            let search_title = series_movie_search_title(title, &link);
            let subject = match self
                .resolve_release_search_subject_for_wanted_item_with_reads(
                    title,
                    &search_title,
                    &wanted,
                    None,
                    Some(&context.reads),
                )
                .await
            {
                Ok(subject) => subject,
                Err(error) => {
                    tracing::error!(%error, title_id = %title.id, "RSS series movie: title index unavailable");
                    continue;
                }
            };
            let matched_releases = releases
                .iter()
                .filter(|release| {
                    let parsed = parse_release_metadata_for_target(
                        &release.title,
                        &subject.title_evidence.parse_context,
                    );
                    if let (Some(parsed_year), Some(title_year)) =
                        (parsed.year, subject.title_evidence.year)
                        && parsed_year != title_year
                    {
                        return false;
                    }
                    parsed_release_matches_title_evidence(&parsed, &subject.title_evidence)
                })
                .cloned()
                .collect::<Vec<_>>();

            if matched_releases.is_empty() {
                continue;
            }

            let quality_profile_lookup = crate::app_usecase_discovery::QualityProfileLookup {
                title_quality_profile_id: subject.title_quality_profile_id.as_deref(),
                library_id: Some(title.library_id.as_str()),
                imdb_id: subject.imdb_id.as_deref(),
                tvdb_id: subject.tvdb_id.as_deref(),
                category_hint: Some(subject.owner_facet.as_str()),
            };
            let quality_profile = match self.resolve_quality_profile(quality_profile_lookup).await {
                Ok(profile) => profile,
                Err(err) => {
                    warn!(
                        title_id = title.id.as_str(),
                        series_movie_link_id = link.id.as_str(),
                        error = %err,
                        "RSS sync: failed to resolve series-movie quality profile"
                    );
                    continue;
                }
            };
            let scope_id = self.quality_profile_scope_id(quality_profile_lookup);
            let indexer_routing = self
                .resolve_indexer_routing(Some(title.library_id.as_str()), scope_id.as_deref())
                .await;
            let mut scoring = None;
            let scored = match self
                .score_release_results_with_prepared(
                    matched_releases,
                    &quality_profile,
                    &scryer_domain::ProfileSlot::main(),
                    &subject.title_id,
                    indexer_routing.as_ref(),
                    subject.runtime_minutes,
                    &subject.title_evidence.parse_context,
                    subject.season,
                    subject.episode,
                    subject.absolute_episode,
                    &mut scoring,
                    Some(&context.reads),
                    false,
                    None,
                    *now,
                    crate::catalog::release_search::ScoringLane::Full,
                )
                .await
            {
                Ok(scored) => scored.results,
                Err(error) => {
                    // A scoring failure is not an empty result set: continuing
                    // with none would report the link as searched-and-nothing-
                    // found (D12).
                    warn!(
                        title_id = title.id.as_str(),
                        series_movie_link_id = link.id.as_str(),
                        error = %error,
                        "RSS sync: failed to score series-movie releases"
                    );
                    continue;
                }
            };

            self.try_grab_rss_release(
                &context.reads,
                title,
                &wanted,
                &scored,
                &subject.category,
                None,
                dl_snapshot,
                queue,
                delay_profiles,
                pass,
                report,
                now,
            )
            .await;
        }
    }

    /// Score a batch of RSS releases against the quality profile.
    #[expect(
        clippy::too_many_arguments,
        reason = "RSS scoring needs the full release and title context to match interactive search behavior"
    )]
    async fn score_rss_releases(
        &self,
        context: &mut RssTitleContext,
        releases: &[IndexerSearchResult],
        title_id: &str,
        library_id: &str,
        imdb_id: Option<String>,
        tvdb_id: Option<String>,
        category: Option<String>,
        title_quality_profile_id: Option<&str>,
        runtime_minutes: Option<i32>,
        parse_context: &ReleaseParseContext,
        season: Option<u32>,
        episode: Option<u32>,
        absolute_episode: Option<u32>,
        quality_profile_override: Option<crate::QualityProfile>,
        profile_slot: &scryer_domain::ProfileSlot,
        now: DateTime<Utc>,
    ) -> AppResult<Vec<IndexerSearchResult>> {
        let quality_profile_lookup = crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id,
            library_id: Some(library_id),
            imdb_id: imdb_id.as_deref(),
            tvdb_id: tvdb_id.as_deref(),
            category_hint: category.as_deref(),
        };
        let quality_profile = match quality_profile_override {
            Some(profile) => profile,
            None => self.resolve_quality_profile(quality_profile_lookup).await?,
        };
        let scope_id = self.quality_profile_scope_id(quality_profile_lookup);
        let indexer_routing = self
            .resolve_indexer_routing(Some(library_id), scope_id.as_deref())
            .await;

        self.score_release_results_with_prepared(
            releases.to_vec(),
            &quality_profile,
            profile_slot,
            title_id,
            indexer_routing.as_ref(),
            runtime_minutes,
            parse_context,
            season,
            episode,
            absolute_episode,
            &mut context.scoring,
            Some(&context.reads),
            false,
            None,
            now,
            crate::catalog::release_search::ScoringLane::Full,
        )
        .await
        .map(|batch| batch.results)
    }

    /// Drops `result` from the RSS seen set, so a release passed over for its
    /// indexer's monthly limit is seen as new by a later poll.
    async fn forget_rss_seen_guid(&self, result: &IndexerSearchResult) {
        self.runtime
            .acquisition
            .rss_seen_guids
            .write()
            .await
            .forget(rss_seen_guid_indexer(result), rss_seen_guid(result));
    }

    /// Try to grab the best candidate from scored RSS releases.
    /// Reuses the same logic as process_single_wanted_item for consistency.
    ///
    /// `wanted` may be an unpersisted state view: the scope's
    /// ledger row is materialized via `ensure_acquisition_scope_state` before the first
    /// anchored write (release decision, pending release, grab), and every FK
    /// write uses the persisted id returned by it.
    ///
    /// `scope_override` replaces the scope the state row would imply. The pack
    /// lane needs it: its row is anchored to one member episode, but the gate
    /// has to judge the pack against every monitored member of the collection
    /// (D8), not against the anchor alone.
    #[expect(
        clippy::too_many_arguments,
        reason = "RSS grab attempts coordinate release state, client state, and reporting in one place"
    )]
    async fn try_grab_rss_release(
        &self,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
        title: &Title,
        wanted: &AcquisitionScopeState,
        scored: &[IndexerSearchResult],
        _category: &str,
        scope_override: Option<SubmissionScope>,
        dl_snapshot: &super::acquisition_workflow::DownloadClientSnapshot,
        queue: Option<&TitleQueueSnapshot>,
        delay_profiles: &[DelayProfile],
        pass: &mut RssPassState,
        report: &mut RssSyncReport,
        now: &DateTime<Utc>,
    ) {
        let mut wanted = wanted.clone();
        // `DbBlocklisted` reads the per-title blocklist (the single, removable
        // exclusion source), never the failed-attempt history.
        let db_blocklist = self
            .load_title_release_blocklist_signatures(
                &title.id,
                crate::app_usecase_discovery::search_result_blocklist_keys(scored),
            )
            .await;
        let episode = match wanted.episode_id.as_deref() {
            Some(episode_id) => self
                .services
                .catalog
                .shows
                .get_episode_by_id(episode_id)
                .await
                .ok()
                .flatten(),
            None => None,
        };
        let search_title = self
            .release_search_title_for_wanted_item(title, &wanted, episode.as_ref(), Some(reads))
            .await;
        let mut subject = match self
            .resolve_release_search_subject_for_wanted_item_with_reads(
                title,
                &search_title,
                &wanted,
                episode.as_ref(),
                Some(reads),
            )
            .await
        {
            Ok(subject) => subject,
            Err(error) => {
                tracing::error!(%error, title_id = %title.id, "RSS acquisition: title index unavailable");
                return;
            }
        };
        if let Some(scope) = scope_override.as_ref() {
            subject.submission_scope = scope.clone();
        }
        // Catalog rows belong to the title visit, shared across all scopes.
        let existing_files = reads.primary_file_cutoffs(self).await.unwrap_or_default();
        let cutoff_scope = self.cutoff_scope_for(&subject.submission_scope).await;
        let upgrade_context = match self
            .resolve_upgrade_context_for_scope_in_slot(
                title,
                Some(subject.owner_facet.as_str()),
                &existing_files,
                &cutoff_scope,
                &wanted.profile_slot,
                Some(reads),
            )
            .await
        {
            Ok(context) => context,
            Err(error) => {
                warn!(
                    title_id = title.id.as_str(),
                    error = %error,
                    "RSS grab: failed to resolve quality profile; skipping scope"
                );
                return;
            }
        };
        // The scope is a genuine target from here on, so its ledger row exists
        // before the first anchored write. An existing row's id is reused;
        // an unpersisted view is materialized.
        match self
            .services
            .workflow
            .acquisition_scope_states
            .ensure_acquisition_scope_state(&wanted)
            .await
        {
            Ok(id) => wanted.id = id,
            Err(err) => {
                warn!(
                    title_id = title.id.as_str(),
                    error = %err,
                    "RSS sync: failed to materialize acquisition state row"
                );
                return;
            }
        }

        // Hoisted above the loop on purpose: the evaluation context is rebuilt
        // per candidate below, and resolving thresholds inside it would repeat
        // the same repository reads for every release in the feed.
        // One catalog read per scope, shared by the unmonitored-episode refusal
        // (D21) and by the queued pseudo-incumbents' D4 runtime basis (D18).
        let (catalog_episodes, catalog_collections) =
            if !crate::facet_definition(&title.facet).has_episodes {
                (Arc::default(), Arc::default())
            } else {
                (
                    reads.episodes(self).await.unwrap_or_default(),
                    reads.collections(self).await.unwrap_or_default(),
                )
            };
        let unmonitored_episode_ids: HashSet<String> = catalog_episodes
            .iter()
            .filter(|episode| !episode.monitored)
            .map(|episode| episode.id.clone())
            .collect();
        let minimum_seeders = self.minimum_seeders_for_candidates(scored).await;
        // Resolved once for the scope, not per candidate: this is a store read.
        let scoring_context = self
            .resolve_canonical_scoring_context(title, &upgrade_context.profile)
            .await
            .for_profile_slot(wanted.profile_slot.clone());
        let mut admission = self
            .admission_subject_for_scope_with_reads(
                title,
                &subject.submission_scope,
                &scoring_context,
                None,
                crate::quality::canonical_context::SubjectIntent::Grab,
                reads,
            )
            .await;
        // D18: whatever this title already has in flight, compared on the same
        // ladder as a file on disk. `queue` was read once for the whole title.
        let membership = self
            .scope_membership_for_with_reads(title, &subject.submission_scope, reads)
            .await;
        let mut queued = Vec::new();
        if let Some(queue) = queue {
            queued = self
                .queued_releases_for_scope(
                    title,
                    &membership.view(),
                    &scoring_context,
                    &queue.submissions,
                    &queue.tracked_states,
                    dl_snapshot,
                    &catalog_episodes,
                    &catalog_collections,
                )
                .await;
        }
        // The ledger's own record of the last grab claims the scope too, so a
        // job the client is post-processing (or has not surfaced yet) cannot
        // read as "nothing in flight" and be fetched again.
        let Ok(queued) = self
            .queued_releases_with_grabbed_claims_with_reads(
                queued,
                title,
                &membership.view(),
                &scoring_context,
                crate::quality::canonical_context::ReleaseCoverageCatalog {
                    episodes: &catalog_episodes,
                    collections: &catalog_collections,
                },
                true,
                reads,
            )
            .await
        else {
            return;
        };
        admission = admission.with_queued(queued);

        let replay_ids: Vec<String> = scored
            .iter()
            .filter_map(|candidate| candidate.extra.get("_rss_reconstructed_pending_id"))
            .filter_map(serde_json::Value::as_str)
            .map(str::to_owned)
            .collect();
        let title_pending = self
            .services
            .workflow
            .pending_releases
            .list_active_pending_releases_for_title(&title.id, &replay_ids)
            .await
            .unwrap_or_default();
        let pending_scopes = title_pending
            .iter()
            .map(|pending| {
                (
                    pending,
                    rss_pending_submission_scope(
                        pending,
                        title,
                        &catalog_episodes,
                        &catalog_collections,
                    ),
                )
            })
            .collect::<Vec<_>>();
        let mut selected = None;
        let mut next_pending_role = PendingReleaseRole::Primary;

        let mut ranked = Vec::with_capacity(scored.len());
        for (index, candidate) in scored.iter().enumerate() {
            // An indexer whose monthly limit already refused a grab in this
            // pass is passed over; its releases stay eligible for a later one.
            // An indexer already known to be at its limit is passed over the
            // same way, before anything is written for its release.
            if pass.indexer_limit_refused(candidate.indexer_id.as_deref()) {
                self.forget_rss_seen_guid(candidate).await;
                continue;
            }
            if self.indexer_monthly_grab_refused_now(candidate.indexer_id.as_deref()) {
                pass.mark_indexer_limit_refused(candidate.indexer_id.as_deref());
                self.forget_rss_seen_guid(candidate).await;
                continue;
            }
            let scope = candidate
                .coverage_scope
                .as_ref()
                .unwrap_or(&subject.submission_scope);
            let candidate_admission = if scope == &subject.submission_scope {
                admission.clone()
            } else {
                let membership = self
                    .scope_membership_for_with_reads(title, scope, reads)
                    .await;
                let queued = if let Some(queue) = queue {
                    self.queued_releases_for_scope(
                        title,
                        &membership.view(),
                        &scoring_context,
                        &queue.submissions,
                        &queue.tracked_states,
                        dl_snapshot,
                        &catalog_episodes,
                        &catalog_collections,
                    )
                    .await
                } else {
                    Vec::new()
                };
                let Ok(queued) = self
                    .queued_releases_with_grabbed_claims_with_reads(
                        queued,
                        title,
                        &membership.view(),
                        &scoring_context,
                        crate::quality::canonical_context::ReleaseCoverageCatalog {
                            episodes: &catalog_episodes,
                            collections: &catalog_collections,
                        },
                        true,
                        reads,
                    )
                    .await
                else {
                    return;
                };
                self.admission_subject_for_scope_with_reads(
                    title,
                    scope,
                    &scoring_context,
                    None,
                    crate::quality::canonical_context::SubjectIntent::Grab,
                    reads,
                )
                .await
                .with_queued(queued)
            };
            let parsed = candidate.parsed_release_metadata.as_deref();
            let decision = candidate.quality_profile_decision.as_ref();
            let facts = crate::admission::CandidateFacts::new(
                decision.and_then(|decision| decision.tier_index),
                parsed.map_or_default(crate::acquisition::scoring::revision_rank),
                decision.map_or_default(|decision| decision.preference_score),
            )
            .with_profile_policy(
                parsed.and_then(|parsed| parsed.release_group.as_deref()),
                &upgrade_context.profile.criteria,
            );
            let mut rank = crate::acquisition::scoring::RankHead::from_result(candidate);
            rank.negated_revision =
                crate::admission::revision_preference(facts, &candidate_admission).saturating_neg();
            ranked.push((index, candidate_admission, rank.key()));
        }
        // Preserve the existing listing tie-breakers after the scope-derived key.
        ranked.sort_by_key(|(index, _, key)| (*key, *index));
        // Every verdict is settled from this pass's snapshot alone, so they
        // are decided first, written together, and acted on in rank order.
        // The walk still stops at the first eligible release.
        let mut decided = Vec::with_capacity(ranked.len());
        for (candidate_index, admission, _) in ranked {
            let candidate = &scored[candidate_index];
            let candidate_scope = candidate
                .coverage_scope
                .as_ref()
                .unwrap_or(&subject.submission_scope);
            let oldest_overlapping_pending_published_at = pending_scopes
                .iter()
                .filter(|(pending, scope)| {
                    rss_pending_counts_for_oldest(pending.status)
                        && rss_scopes_overlap(candidate_scope, scope, &catalog_episodes)
                })
                .filter_map(|(pending, _)| {
                    pending
                        .published_at
                        .as_deref()
                        .and_then(crate::quality_profile::parse_published_at)
                })
                .min();
            let is_allowed = candidate
                .quality_profile_decision
                .as_ref()
                .map_or_default(|d| d.allowed);
            if is_allowed && dl_snapshot.is_active(&candidate.title) {
                continue;
            }
            if is_allowed && dl_snapshot.failed_item(None, &candidate.title).is_some() {
                continue;
            }

            let evaluation_context = AutoCandidateEvaluationContext {
                title,
                subject: &subject,
                admission: &admission,
                profile: &upgrade_context.profile,
                thresholds: &upgrade_context.thresholds,
                incumbent_at_cutoff: crate::acquisition_release_search::incumbent_at_cutoff(
                    upgrade_context.cutoff_reached,
                    &admission,
                    upgrade_context.profile.criteria.cutoff_score,
                    &upgrade_context.profile.criteria.decision_pipeline,
                ),
                // A feed pass, so the PROPER old-file guard binds here — this
                // is the lane Sonarr's `ProperSpecification` was written for.
                is_rss_lane: true,
                now,
                dl_snapshot: Some(dl_snapshot),
                db_blocklist: &db_blocklist,
                existing_files: &existing_files,
                delay_profiles,
                user_invoked: false,
                oldest_overlapping_pending_published_at,
                failed_routes: None,
                minimum_seeders: &minimum_seeders,
                unmonitored_episode_ids: &unmonitored_episode_ids,
            };
            let route_key = crate::acquisition_workflow::DownloadRouteKey::for_candidate(candidate)
                .map(|route| format!("__rss_failed_route:{route:?}"));
            let mut decided_by = None;
            let decision_code = if candidate.auto_decision_code.as_deref().is_some_and(|code| {
                code == ReleaseAutoDecisionCode::AnimeNumberingAmbiguous.as_str()
                    || code == ReleaseAutoDecisionCode::PackBelowMissingThreshold.as_str()
            }) {
                // Scoring already settled this one, and re-evaluating would
                // overwrite the reason with a vaguer one.
                ReleaseAutoDecisionCode::parse(
                    candidate.auto_decision_code.as_deref().unwrap_or_default(),
                )
                .unwrap_or(ReleaseAutoDecisionCode::AnimeNumberingAmbiguous)
            } else if !is_allowed {
                // Identity first: a pack or another year's film is refused as
                // what it is, not as a quality the profile happens to dislike.
                crate::acquisition_release_search::movie_subject_refusal_unmatched(
                    candidate, &subject,
                )
                .unwrap_or(ReleaseAutoDecisionCode::QualityBlocked)
            } else if route_key
                .as_ref()
                .is_some_and(|route| pass.grabbed_urls.contains(route))
                || pending_scopes.iter().any(|(pending, scope)| {
                    // Still waiting out the backoff of an earlier refusal:
                    // not submitted again, so its artifact is not fetched.
                    rss_pending_is_active(pending.status)
                        && rss_pending_matches_candidate(
                            pending,
                            scope,
                            candidate,
                            candidate_scope,
                            &catalog_episodes,
                        )
                        && crate::acquisition::pending::pending_release_client_backoff_until(
                            pending, now,
                        )
                        .is_some()
                })
            {
                ReleaseAutoDecisionCode::DownloadClientUnavailable
            } else {
                let (code, step) =
                    evaluate_auto_candidate_with_step(candidate, &evaluation_context);
                decided_by = step;
                if code.is_eligible()
                    && pass.release_held_for_other_profile(
                        &title.id,
                        &candidate.title,
                        &wanted.profile_slot,
                    )
                {
                    // Another quality profile of this title grabbed it in
                    // this pass; that is not this profile's grab.
                    ReleaseAutoDecisionCode::HeldForOtherProfile
                } else {
                    code
                }
            };
            let candidate = if decided_by.is_some() {
                let mut annotated = candidate.clone();
                if let Some(decision) = annotated.quality_profile_decision.as_mut() {
                    decision.decided_by = decided_by;
                }
                std::borrow::Cow::Owned(annotated)
            } else {
                std::borrow::Cow::Borrowed(candidate)
            };
            let eligible = decision_code.is_eligible();
            decided.push((
                candidate_index,
                admission,
                candidate,
                decision_code,
                oldest_overlapping_pending_published_at,
            ));
            if eligible {
                break;
            }
        }

        // One construction, shared with the convergence path, so the two
        // cannot drift apart in what they record.
        // Each explanation is built once; a parked release stores the same
        // text its decision row records.
        let explanations = decided
            .iter()
            .map(|(_, _, candidate, decision_code, _)| {
                release_decision_explanation_for(candidate.as_ref(), *decision_code)
            })
            .collect::<Vec<_>>();
        let parked_explanations = decided
            .iter()
            .zip(&explanations)
            .map(|((_, _, candidate, decision_code, _), explanation)| {
                rss_decision_parks(*decision_code)
                    .then(|| external::pending_explanation_for(candidate.as_ref(), explanation))
                    .flatten()
            })
            .collect::<Vec<_>>();
        let decision_rows = decided
            .iter()
            .zip(explanations)
            .map(
                |((_, admission, candidate, decision_code, _), explanation)| {
                    crate::acquisition_workflow::ExplainedReleaseDecision {
                        candidate: candidate.as_ref(),
                        decision_code: *decision_code,
                        incumbent_bar: admission.best_score(),
                        explanation,
                    }
                },
            )
            .collect::<Vec<_>>();
        crate::acquisition_workflow::record_explained_release_decisions(
            self,
            &wanted,
            title,
            decision_rows,
            now,
        )
        .await;

        for (
            (
                candidate_index,
                admission,
                candidate,
                decision_code,
                oldest_overlapping_pending_published_at,
            ),
            parked_explanation,
        ) in decided.into_iter().zip(parked_explanations)
        {
            let candidate = candidate.as_ref();
            let candidate_scope = scored[candidate_index]
                .coverage_scope
                .as_ref()
                .unwrap_or(&subject.submission_scope);
            let candidate_coverage_identity = rss_coverage_identity(candidate_scope);
            let evaluation_context = AutoCandidateEvaluationContext {
                title,
                subject: &subject,
                admission: &admission,
                profile: &upgrade_context.profile,
                thresholds: &upgrade_context.thresholds,
                incumbent_at_cutoff: crate::acquisition_release_search::incumbent_at_cutoff(
                    upgrade_context.cutoff_reached,
                    &admission,
                    upgrade_context.profile.criteria.cutoff_score,
                    &upgrade_context.profile.criteria.decision_pipeline,
                ),
                is_rss_lane: true,
                now,
                dl_snapshot: Some(dl_snapshot),
                db_blocklist: &db_blocklist,
                existing_files: &existing_files,
                delay_profiles,
                user_invoked: false,
                oldest_overlapping_pending_published_at,
                failed_routes: None,
                minimum_seeders: &minimum_seeders,
                unmonitored_episode_ids: &unmonitored_episode_ids,
            };
            let candidate_score = candidate
                .quality_profile_decision
                .as_ref()
                .map_or_default(|d| d.preference_score);
            if let Some(outcome) = report.external_outcome_for(&wanted.profile_slot) {
                outcome.reasons = vec![decision_code.summary().to_owned()];
            }

            if rss_is_permanent_rejection(decision_code) {
                for pending in pending_scopes.iter().filter_map(|(pending, scope)| {
                    (rss_pending_is_active(pending.status)
                        && rss_pending_matches_candidate(
                            pending,
                            scope,
                            candidate,
                            candidate_scope,
                            &catalog_episodes,
                        ))
                    .then_some(*pending)
                }) {
                    if let Err(error) = self
                        .services
                        .workflow
                        .pending_releases
                        .expire_pending_release(&pending.id, decision_code.as_str())
                        .await
                    {
                        warn!(
                            error = %error,
                            pending_id = pending.id.as_str(),
                            decision = decision_code.as_str(),
                            "RSS sync: failed to expire permanently rejected pending release"
                        );
                    }
                }
                continue;
            }

            if rss_decision_parks(decision_code) {
                let delay = crate::acquisition_release_search::auto_candidate_delay_decision(
                    candidate,
                    &evaluation_context,
                );
                let canonical_source = candidate.canonical_download_source();
                let release_identity = rss_release_identity(candidate);
                let existing_pending = pending_scopes
                    .iter()
                    .find(|(pending, scope)| {
                        rss_pending_is_active(pending.status)
                            && rss_pending_matches_candidate(
                                pending,
                                scope,
                                candidate,
                                candidate_scope,
                                &catalog_episodes,
                            )
                    })
                    .map(|(pending, _)| *pending);
                let first_seen_at = existing_pending
                    .and_then(|pending| {
                        crate::quality_profile::parse_published_at(&pending.added_at)
                    })
                    .unwrap_or(*now);
                // Pending reconstruction is not a fresh indexer observation.
                // A real RSS observation, including another invalid timestamp,
                // advances the health diagnostic's last-observed timestamp.
                let observed_now = !rss_candidate_is_reconstructed_pending(candidate);
                let last_observed_at = if observed_now {
                    now.to_rfc3339()
                } else {
                    existing_pending
                        .map(|pending| pending.last_observed_at.clone())
                        .unwrap_or_else(|| now.to_rfc3339())
                };
                let eligible_at =
                    if matches!(decision_code, ReleaseAutoDecisionCode::ReleaseAgeUnknown) {
                        crate::delay_profile::resolve_delay_profile(
                            delay_profiles,
                            &title.legacy_tag_bag(),
                            &title.facet,
                            &title.library_id,
                        )
                        .map(|profile| {
                            profile.release_age_unknown_escalation_deadline(
                                candidate.source_kind,
                                first_seen_at,
                            )
                        })
                        .unwrap_or(*now)
                    } else if matches!(
                        decision_code,
                        ReleaseAutoDecisionCode::DownloadClientUnavailable
                    ) {
                        // A replay inside the backoff keeps its retry time, so
                        // the row still comes due; a fresh refusal backs off by
                        // the release's age.
                        existing_pending
                            .and_then(|pending| {
                                crate::acquisition::pending::pending_release_client_backoff_until(
                                    pending, now,
                                )
                            })
                            .unwrap_or_else(|| {
                                crate::acquisition::pending::download_client_unavailable_retry_at(
                                    first_seen_at,
                                    *now,
                                )
                            })
                    } else {
                        delay
                            .and_then(|decision| decision.eligible_at)
                            .unwrap_or(*now)
                    }
                    .to_rfc3339();
                let pending = PendingRelease {
                    http_release: candidate.http.as_deref().cloned(),
                    id: Id::new().0,
                    wanted_item_id: wanted.id.clone(),
                    title_id: title.id.clone(),
                    release_title: candidate.title.clone(),
                    release_url: canonical_source.as_ref().map(|(source, _)| source.clone()),
                    source_kind: canonical_source
                        .as_ref()
                        .map(|(_, kind)| *kind)
                        .or(candidate.source_kind),
                    release_size_bytes: candidate.size_bytes,
                    release_score: candidate_score,
                    scoring_log_json: parked_explanation,
                    indexer_source: Some(candidate.source.clone()),
                    indexer_id: candidate.indexer_id.clone(),
                    release_guid: candidate.guid.clone(),
                    added_at: first_seen_at.to_rfc3339(),
                    last_observed_at: last_observed_at.clone(),
                    // Compatibility cache only; policy authority is
                    // `PendingReleaseObservation::eligible_at`.
                    delay_until: eligible_at.clone(),
                    status: PendingReleaseStatus::Waiting,
                    grabbed_at: None,
                    source_password: normalize_release_password(candidate.password_hint.as_deref()),
                    // Invalid indexer timestamps are the same policy state as
                    // an absent timestamp. Do not pass malformed values into
                    // the datastore's typed timestamp conversion.
                    published_at: normalized_rss_published_at(candidate),
                    info_hash: candidate
                        .extra
                        .get("info_hash")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string),
                    seed_minimums: crate::ReleaseSeedMinimums::from_release_extra(&candidate.extra),
                    seeders: crate::acquisition::seed_goals::seeders_from_extra(&candidate.extra),
                    release_identity: release_identity.clone(),
                    coverage_identity: candidate_coverage_identity.clone(),
                    role: next_pending_role,
                    last_decision_code: Some(decision_code.as_str().to_string()),
                    release_age_unknown: matches!(
                        decision_code,
                        ReleaseAutoDecisionCode::ReleaseAgeUnknown
                    ),
                    release_listing_json: rss_park_listing_json(
                        candidate,
                        rss_replayed_pending(candidate, existing_pending, &title_pending),
                        *now,
                    ),
                    profile_slot: wanted.profile_slot.clone(),
                };
                let observation = PendingReleaseObservation {
                    eligible_at,
                    latest_decision_code: Some(decision_code.as_str().to_string()),
                    release_identity,
                    coverage_identity: candidate_coverage_identity,
                    role: next_pending_role,
                    release_age_unknown: matches!(
                        decision_code,
                        ReleaseAutoDecisionCode::ReleaseAgeUnknown
                    ),
                    last_observed_at,
                };
                match self
                    .insert_pending_release_observation(&pending, &observation)
                    .await
                {
                    Ok(id) => {
                        reads.note_pending_release(&pending).await;
                        if let Some(outcome) = report.external_outcome_for(&wanted.profile_slot) {
                            outcome.status = external::ExternalReleaseStatus::Held;
                            outcome.pending_id = Some(id);
                        }
                    }
                    Err(error) => {
                        if let Some(outcome) = report.external_outcome_for(&wanted.profile_slot) {
                            outcome.reasons =
                                vec![format!("Could not persist delayed release: {error}")];
                        }
                        warn!(error = %error, title_id = title.id.as_str(), release = candidate.title.as_str(), "RSS sync: failed to persist delayed release observation");
                    }
                }
                report.releases_held += 1;
                next_pending_role = PendingReleaseRole::Fallback;
                continue;
            }

            if decision_code.is_eligible() {
                selected = Some((
                    candidate_index,
                    candidate.quality_profile_decision.as_ref().map(|decision| {
                        crate::quality::grab_scoring::capture(
                            decision,
                            &admission,
                            decision_code.as_str(),
                        )
                    }),
                ));
                break;
            }
        }

        let Some((best_index, scoring_snapshot)) = selected else {
            return;
        };
        let best = &scored[best_index];
        let best_scope = best
            .coverage_scope
            .as_ref()
            .unwrap_or(&subject.submission_scope);
        let best_pending = pending_scopes
            .iter()
            .find(|(pending, scope)| {
                rss_pending_is_active(pending.status)
                    && rss_pending_matches_candidate(
                        pending,
                        scope,
                        best,
                        best_scope,
                        &catalog_episodes,
                    )
            })
            .map(|(pending, _)| *pending);
        let release_listing_json = rss_grab_listing_json(
            best,
            rss_replayed_pending(best, best_pending, &title_pending),
            *now,
        );

        let release_listing_json =
            crate::quality::grab_scoring::with_snapshot(release_listing_json, scoring_snapshot);
        let candidate_score = best
            .quality_profile_decision
            .as_ref()
            .map_or_default(|d| d.preference_score);

        let canonical_source = best.canonical_download_source();
        let source_hint = canonical_source.as_ref().map(|(source, _)| source.clone());
        let canonical_source_kind = canonical_source
            .as_ref()
            .map(|(_, kind)| *kind)
            .or(best.source_kind);
        if let Some(url) = source_hint.as_deref()
            && !pass.grabbed_urls.insert(url.to_string())
        {
            return;
        }

        let source_title = Some(best.title.clone());
        let source_hint_for_attempt = normalize_release_attempt_hint(source_hint.as_deref());
        let source_title_for_attempt = normalize_release_name(source_title.as_deref());
        let source_password = normalize_release_password(best.password_hint.as_deref());
        let request_signature = normalize_release_selection_signature(
            source_hint.as_deref(),
            source_title.as_deref(),
            canonical_source_kind,
        );

        let _ = self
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

        let download_cat = self.derive_download_category(&title.facet).await;
        let is_recent = self.is_recent_for_queue_priority(
            best.published_at
                .as_deref()
                .or(title.first_aired.as_deref())
                .or(title.digital_release_date.as_deref()),
        );

        debug!(
            title = title.name.as_str(),
            release = best.title.as_str(),
            score = candidate_score,
            "RSS sync: auto-grabbing release"
        );

        let info_hash_hint = best.info_hash().map(str::to_string);
        let seed_minimums = crate::ReleaseSeedMinimums::from_release_extra(&best.extra);
        let download_id = scryer_domain::download_identity::DownloadId::new();

        // Resolve the submission scope from the winning release's coverage before
        // submitting: a multi-episode/season pack grabs once with the pack scope
        // and `season_pack: true`, never per member episode.
        let submission_scope = if let Some(parsed) = best.parsed_release_metadata.as_ref() {
            let catalog_episodes = reads.episodes(self).await.unwrap_or_default();
            let catalog_collections = reads.collections(self).await.unwrap_or_default();
            crate::acquisition_coverage::resolve_release_coverage(
                parsed,
                &catalog_episodes,
                &catalog_collections,
                episode.as_ref(),
            )
            .submission_scope_or(&subject.submission_scope)
        } else {
            super::acquisition::download_submission_scope_for_release_title(
                &wanted,
                episode.as_ref(),
                &best.title,
            )
        };
        let is_season_pack = matches!(
            submission_scope,
            SubmissionScope::EpisodeSet { .. } | SubmissionScope::Collection { .. }
        );
        let mut grabbed_episode_ids = match &submission_scope {
            SubmissionScope::Episode { episode_id } => vec![episode_id.clone()],
            SubmissionScope::EpisodeSet { episode_ids } => episode_ids.clone(),
            SubmissionScope::Collection { collection_id } => self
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
        grabbed_episode_ids.sort();
        grabbed_episode_ids.dedup();
        let canonical_result = self
            .submit_canonical_download(CanonicalDownloadSubmissionIntent {
                automatic: true,
                http_release: best.http.as_deref().cloned(),
                request: DownloadClientAddRequest {
                    http: None,
                    title: title.clone(),
                    search_facet: Some(subject.search_facet.clone()),
                    purpose: crate::DownloadSubmissionPurpose::Standard,
                    download_id: Some(download_id),
                    source_hint: source_hint.clone(),
                    staged_nzb: None,
                    resolved_download_artifact: None,
                    source_kind: canonical_source_kind,
                    source_title: source_title.clone(),
                    source_password: source_password.clone(),
                    category: Some(download_cat),
                    queue_priority: None,
                    download_directory: None,
                    release_title: Some(best.title.clone()),
                    indexer_name: Some(best.source.clone()),
                    indexer_id: best.indexer_id.clone(),
                    info_hash_hint: info_hash_hint.clone(),
                    seed_goal_ratio: None,
                    seed_goal_seconds: None,
                    seed_never_remove: false,
                    tracker_min_seed_ratio: seed_minimums.min_seed_ratio,
                    tracker_min_seed_time_minutes: seed_minimums.min_seed_time_minutes,
                    season_pack_seed_ratio: seed_minimums.season_pack_seed_ratio,
                    season_pack_seed_time_minutes: seed_minimums.season_pack_seed_time_minutes,
                    is_recent,
                    season_pack: is_season_pack.then_some(true),
                    pinned_download_client_id: None,
                },
                scope: submission_scope.clone(),
                conflict_policy: SubmissionConflictPolicy::Skip,
                request_signature: request_signature.clone(),
                source_provider_name: Some(best.source.clone()),
                release_size_bytes: best.size_bytes,
                release_listing_json: release_listing_json.clone(),
                profile_slot: wanted.profile_slot.clone(),
            })
            .await;

        let grab_indexer = self
            .grab_indexer_name(best.indexer_id.as_deref(), Some(best.source.as_str()))
            .await;
        record_grab_submission_outcome(
            GrabTrigger::Rss,
            &title.facet,
            grab_indexer.as_deref(),
            &canonical_result,
        );

        let canonical_submission = match canonical_result {
            Ok(CanonicalDownloadSubmissionOutcome::Accepted(submission)) => Ok(submission),
            Ok(CanonicalDownloadSubmissionOutcome::Deferred) => return,
            Ok(CanonicalDownloadSubmissionOutcome::HeldForOtherProfile) => {
                crate::acquisition_workflow::record_release_decisions(
                    self,
                    &wanted,
                    title,
                    &[(best, ReleaseAutoDecisionCode::HeldForOtherProfile, None)],
                    now,
                )
                .await;
                return;
            }
            Ok(CanonicalDownloadSubmissionOutcome::Conflict(_)) => {
                if let Some(outcome) = report.external_outcome_for(&wanted.profile_slot) {
                    outcome.reasons = vec!["An active download already covers this release".into()];
                }
                return;
            }
            Err(error) => {
                if let Some(outcome) = report.external_outcome_for(&wanted.profile_slot) {
                    outcome.reasons = vec![error.to_string()];
                }
                Err(error)
            }
        };

        match canonical_submission {
            Ok(canonical_submission) => {
                if let Some(outcome) = report.external_outcome_for(&wanted.profile_slot) {
                    outcome.status = if canonical_submission.newly_submitted {
                        external::ExternalReleaseStatus::Queued
                    } else {
                        external::ExternalReleaseStatus::Duplicate
                    };
                    outcome.download_id = Some(
                        canonical_submission
                            .grab
                            .download_id
                            .unwrap_or(download_id)
                            .to_string(),
                    );
                    outcome.reasons = if canonical_submission.newly_submitted {
                        vec![]
                    } else {
                        vec!["Release already submitted".into()]
                    };
                }
                if report.external_outcome.is_some() {
                    report
                        .external_grabbed_for
                        .get_or_insert_with(|| wanted.profile_slot.clone());
                }
                pass.hold_release(&title.id, &best.title, &wanted.profile_slot);
                // A reused submission re-attached to an existing download; the
                // indexer was not asked for the release again, so it is not a
                // grab — the same rule `scryer_grabs_total` applies.
                if canonical_submission.newly_submitted {
                    self.record_indexer_grab(best.indexer_id.as_deref(), grab_indexer.as_deref());
                }

                let _ = self
                    .services
                    .workflow
                    .release_attempts
                    .record_release_attempt(
                        Some(title.id.clone()),
                        source_hint_for_attempt,
                        source_title_for_attempt,
                        ReleaseDownloadAttemptOutcome::Success,
                        None,
                        source_password,
                    )
                    .await;

                let grabbed_json = serde_json::json!({
                    "title": best.title,
                    "score": candidate_score,
                    "grabbed_at": now.to_rfc3339(),
                    "download_id": canonical_submission.grab.download_id,
                    "source": if best.extra.contains_key("external_announcement") { "external_release" } else { "rss_sync" },
                    "release_listing_json": release_listing_json,
                })
                .to_string();

                let _ = self
                    .services
                    .workflow
                    .acquisition_scope_states
                    .transition_acquisition_scope_to_grabbed(&AcquisitionScopeGrabTransition {
                        id: wanted.id.clone(),
                        last_search_at: Some(now.to_rfc3339()),
                        grabbed_release: grabbed_json,
                    })
                    .await;

                let release_facts = self
                    .grabbed_release_facts(
                        &best.title,
                        best.parsed_release_metadata.as_deref(),
                        best.size_bytes,
                        canonical_source_kind,
                        grab_indexer.clone(),
                        canonical_submission.grab.client_id.as_deref(),
                    )
                    .await
                    .with_scoring(crate::quality::grab_scoring::from_listing(
                        release_listing_json.as_deref(),
                    ));
                let _ = self
                    .append_domain_event(new_title_domain_event(
                        report.external_actor.as_ref().map_or_else(
                            crate::domain_events::DomainEventActor::system,
                            crate::domain_events::DomainEventActor::user,
                        ),
                        title,
                        DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                            title: title_context_snapshot(title),
                            source_title: Some(best.title.clone()),
                            source_hint: Some(best.source.clone()),
                            source_provider: Some(best.source.clone()),
                            download_id: None,
                            episode_ids: grabbed_episode_ids,
                            release_facts: Some(release_facts),
                            profile_slot: wanted.profile_slot.clone(),
                        }),
                    ))
                    .await;

                let winner_tier = best
                    .quality_profile_decision
                    .as_ref()
                    .and_then(|decision| decision.tier_index);
                let winner_revision = best
                    .parsed_release_metadata
                    .as_deref()
                    .map_or_default(crate::acquisition::scoring::revision_rank);
                let winner_pending = pending_scopes
                    .iter()
                    .find(|(pending, scope)| {
                        rss_pending_is_active(pending.status)
                            && rss_pending_matches_candidate(
                                pending,
                                scope,
                                best,
                                &submission_scope,
                                &catalog_episodes,
                            )
                    })
                    .map(|(pending, _)| *pending);
                let lower_or_equal_ids = pending_scopes
                    .iter()
                    .filter(|(pending, scope)| {
                        rss_pending_can_be_retired(pending.status)
                            && winner_pending.is_none_or(|winner| winner.id != pending.id)
                            && rss_scopes_overlap(&submission_scope, scope, &catalog_episodes)
                    })
                    .filter_map(|(pending, scope)| {
                        let pending_candidate = scored.iter().find(|candidate| {
                            rss_pending_matches_candidate(
                                pending,
                                scope,
                                candidate,
                                scope,
                                &catalog_episodes,
                            )
                        })?;
                        let pending_tier = pending_candidate
                            .quality_profile_decision
                            .as_ref()
                            .and_then(|decision| decision.tier_index);
                        let pending_revision = pending_candidate
                            .parsed_release_metadata
                            .as_deref()
                            .map_or_default(crate::acquisition::scoring::revision_rank);
                        let lower_or_equal = match (winner_tier, pending_tier) {
                            (Some(winner), Some(pending)) => {
                                winner < pending
                                    || (winner == pending && winner_revision >= pending_revision)
                            }
                            (Some(_), None) => true,
                            (None, _) => false,
                        };
                        lower_or_equal.then(|| pending.id.clone())
                    })
                    .collect::<Vec<_>>();
                if let Some(winner) = winner_pending
                    && let Err(error) = self
                        .services
                        .workflow
                        .pending_releases
                        .compare_and_set_pending_release_status(
                            &winner.id,
                            winner.status,
                            PendingReleaseStatus::Grabbed,
                            Some(&now.to_rfc3339()),
                        )
                        .await
                {
                    warn!(
                        error = %error,
                        pending_id = winner.id.as_str(),
                        release = best.title.as_str(),
                        "RSS sync: failed to mark grabbed pending winner"
                    );
                }
                if !lower_or_equal_ids.is_empty()
                    && let Err(error) = self
                        .services
                        .workflow
                        .pending_releases
                        .retire_lower_or_equal_overlapping_pending_releases(&lower_or_equal_ids)
                        .await
                {
                    warn!(
                        error = %error,
                        release = best.title.as_str(),
                        "RSS sync: failed to retire lower-or-equal pending overlaps after grab"
                    );
                }

                report.releases_grabbed += 1;
            }
            Err(err) if err.is_indexer_monthly_limit_refusal() => {
                // Nothing was sent, so this says nothing about the release:
                // no failed attempt, no blocklist entry. The rest of the pass
                // skips this indexer and the walk continues with the others.
                // Everything up to the refused release is already decided and
                // recorded, so only what follows it is walked again.
                debug!(
                    title = title.name.as_str(),
                    release = best.title.as_str(),
                    indexer_id = ?best.indexer_id,
                    reason = err.reason().unwrap_or_default(),
                    "RSS sync: grab refused by the indexer's monthly limit"
                );
                pass.mark_indexer_limit_refused(best.indexer_id.as_deref());
                self.forget_rss_seen_guid(best).await;
                Box::pin(self.try_grab_rss_release(
                    reads,
                    title,
                    &wanted,
                    &scored[best_index + 1..],
                    _category,
                    scope_override,
                    dl_snapshot,
                    queue,
                    delay_profiles,
                    pass,
                    report,
                    now,
                ))
                .await;
            }
            Err(err) => {
                warn!(
                    title = title.name.as_str(),
                    release = best.title.as_str(),
                    error = %err,
                    "RSS sync: download submission failed"
                );

                // Transient (client unavailable) and ambiguous (request may have
                // been accepted, response lost) submits are deferred: Pending
                // attempt, never blocklisted. Only a definitive failure burns
                // the release for this title.
                let defer = is_download_submit_unavailable_error(&err)
                    || err.is_download_submit_ambiguous();
                if err.is_download_source_gone() {
                    debug!(
                        release = best.title.as_str(),
                        "RSS download source gone; leaving it unblocked and retiring its pending row"
                    );
                }
                let _ = self
                    .services
                    .workflow
                    .release_attempts
                    .record_release_attempt(
                        Some(title.id.clone()),
                        source_hint_for_attempt.clone(),
                        source_title_for_attempt.clone(),
                        if defer {
                            ReleaseDownloadAttemptOutcome::Pending
                        } else {
                            ReleaseDownloadAttemptOutcome::Failed
                        },
                        Some(err.to_string()),
                        source_password,
                    )
                    .await;
                if is_download_submit_unavailable_error(&err) {
                    if let Some(route) =
                        crate::acquisition_workflow::DownloadRouteKey::for_candidate(best)
                    {
                        pass.grabbed_urls
                            .insert(format!("__rss_failed_route:{route:?}"));
                    }
                    // Walk the failed head again only to persist its temporary
                    // route-unavailable observation; the marker makes the
                    // evaluator skip that route and continue to another one.
                    Box::pin(self.try_grab_rss_release(
                        reads,
                        title,
                        &wanted,
                        &scored[best_index..],
                        _category,
                        scope_override,
                        dl_snapshot,
                        queue,
                        delay_profiles,
                        pass,
                        report,
                        now,
                    ))
                    .await;
                    return;
                }
                if defer {
                    return;
                }
                // A vanished artifact is not a verdict about the release
                // itself, so it is not blocklisted. Its pending row is retired
                // all the same: the indexer will not serve it again, and a row
                // left waiting would fetch the missing artifact every cycle.
                let source_gone = err.is_download_source_gone();
                let expiry_code = if source_gone {
                    ReleaseAutoDecisionCode::DownloadSourceGone
                } else {
                    ReleaseAutoDecisionCode::DbBlocklisted
                };
                if !source_gone
                    && let Some(release_name) = source_title_for_attempt
                    && let Err(error) = self
                        .services
                        .workflow
                        .blocklist_repo
                        .block(&NewBlocklistEntry {
                            title_id: title.id.clone(),
                            release_name,
                            indexer_id: best.indexer_id.clone().unwrap_or_default(),
                            info_hash: best.info_hash().map(str::to_string),
                            reason: Some(format!("grab failed: {err}")),
                        })
                        .await
                {
                    warn!(
                        error = %error,
                        title_id = title.id.as_str(),
                        release = best.title.as_str(),
                        "failed to persist blocklist entry for failed RSS grab"
                    );
                }
                for pending in pending_scopes.iter().filter_map(|(pending, scope)| {
                    (rss_pending_is_active(pending.status)
                        && rss_pending_matches_candidate(
                            pending,
                            scope,
                            best,
                            &submission_scope,
                            &catalog_episodes,
                        ))
                    .then_some(*pending)
                }) {
                    if let Err(error) = self
                        .services
                        .workflow
                        .pending_releases
                        .expire_pending_release(&pending.id, expiry_code.as_str())
                        .await
                    {
                        warn!(
                            error = %error,
                            pending_id = pending.id.as_str(),
                            release = best.title.as_str(),
                            decision = expiry_code.as_str(),
                            "RSS sync: failed to expire pending release after grab failure"
                        );
                    }
                }
                Box::pin(self.try_grab_rss_release(
                    reads,
                    title,
                    &wanted,
                    &scored[best_index + 1..],
                    _category,
                    scope_override,
                    dl_snapshot,
                    queue,
                    delay_profiles,
                    pass,
                    report,
                    now,
                ))
                .await;
            }
        }
    }
}

/// What one RSS grab pass remembers across the titles it walks.
#[derive(Default)]
pub(crate) struct RssPassState {
    /// Download sources already submitted in this pass.
    grabbed_urls: HashSet<String>,
    /// Indexers whose monthly limit refuses a grab. Their remaining releases
    /// are passed over for the rest of the pass and stay eligible.
    limit_refused_indexers: HashSet<String>,
    /// Whether the Movie facet is off for the instance. A series movie paired
    /// with a monitored movie title then grabs for itself, as the wanted walk
    /// does.
    pub(crate) movie_facet_disabled: bool,
    /// The series movies that follow a paired movie title, read once for
    /// every title of the pass before the walk.
    following_series_movies: FollowingSeriesMovies,
    /// Releases grabbed in this pass, by title id and release key, with the
    /// quality profile that grabbed each. Another quality profile of the same
    /// title passes over them.
    held_releases: HashMap<(String, u64), scryer_domain::ProfileSlot>,
    /// The scene numbering of the pass's series, read once for every title
    /// before the walk. `None` when nothing was read ahead.
    scene_numbering: Option<SceneNumberingReadAhead>,
}

/// The scene numbering an RSS pass read ahead of the walk.
struct SceneNumberingReadAhead {
    /// Every TVDB id the read asked for.
    asked: HashSet<i64>,
    /// The bundle's scene numbering of each asked id that has one.
    shows: HashMap<i64, crate::reference_bundle::SceneNumberingShow>,
}

impl SceneNumberingReadAhead {
    /// The read-ahead answer for `tvdb_id`, or `None` when it was not asked
    /// for and the title reads its own.
    fn get(&self, tvdb_id: i64) -> Option<Option<crate::reference_bundle::SceneNumberingShow>> {
        self.asked
            .contains(&tvdb_id)
            .then(|| self.shows.get(&tvdb_id).cloned())
    }
}

/// What an RSS pass read ahead of the walk about series movies that follow a
/// paired movie title.
#[derive(Default)]
enum FollowingSeriesMovies {
    /// Nothing was read ahead; each title reads its own.
    #[default]
    NotRead,
    /// The following series movies of every title of the pass, by series
    /// title id; a title with none is absent.
    Read(HashMap<String, HashSet<String>>),
    /// The read ahead failed.
    Failed,
}

impl RssPassState {
    fn indexer_limit_refused(&self, indexer_id: Option<&str>) -> bool {
        indexer_id.is_some_and(|id| self.limit_refused_indexers.contains(id))
    }

    fn mark_indexer_limit_refused(&mut self, indexer_id: Option<&str>) {
        if let Some(id) = indexer_id {
            self.limit_refused_indexers.insert(id.to_string());
        }
    }

    /// Whether another quality profile of `title_id` grabbed this release in
    /// this pass.
    fn release_held_for_other_profile(
        &self,
        title_id: &str,
        release_title: &str,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> bool {
        crate::admission::release_key(release_title)
            .and_then(|key| self.held_releases.get(&(title_id.to_string(), key)))
            .is_some_and(|holder| holder != profile_slot)
    }

    fn hold_release(
        &mut self,
        title_id: &str,
        release_title: &str,
        profile_slot: &scryer_domain::ProfileSlot,
    ) {
        if let Some(key) = crate::admission::release_key(release_title) {
            self.held_releases
                .entry((title_id.to_string(), key))
                .or_insert_with(|| profile_slot.clone());
        }
    }
}

#[derive(Default, Debug)]
pub struct RssSyncReport {
    pub releases_fetched: usize,
    pub releases_matched: usize,
    pub releases_grabbed: usize,
    pub releases_held: usize,
    external_outcome: Option<external::ExternalReleaseOutcome>,
    external_actor: Option<User>,
    /// The quality profile whose grab settled the external outcome. The first
    /// grab wins; another quality profile's later judgement leaves it alone.
    external_grabbed_for: Option<scryer_domain::ProfileSlot>,
}

impl RssSyncReport {
    /// The external outcome `profile_slot` may still write, or `None` once
    /// another quality profile's grab settled it.
    fn external_outcome_for(
        &mut self,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> Option<&mut external::ExternalReleaseOutcome> {
        if self
            .external_grabbed_for
            .as_ref()
            .is_some_and(|holder| holder != profile_slot)
        {
            return None;
        }
        self.external_outcome.as_mut()
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;
    use crate::acquisition_release_search::canonical_title_evidence;
    use scryer_domain::{MediaFacet, Title};

    fn feed_guids(indexer: &str, page: usize, count: usize) -> Vec<String> {
        Vec::from_fn(count, |index| format!("{indexer}-page-{page}-guid-{index}"))
    }

    /// Runs one cycle that polls each listed indexer, returning how many of
    /// the observed GUIDs were new.
    fn poll_cycle(seen: &mut RssSeenGuids, polls: &[(&str, Vec<String>)]) -> usize {
        seen.begin_cycle();
        let mut new_count = 0;
        for (indexer, guids) in polls {
            for guid in guids {
                if seen.observe(indexer, guid) {
                    new_count += 1;
                }
            }
        }
        seen.cap_polled_indexers();
        new_count
    }

    #[test]
    fn capping_seen_guids_never_evicts_the_current_poll() {
        let mut seen = RssSeenGuids::default();
        poll_cycle(
            &mut seen,
            &[("fixture-indexer", feed_guids("fixture-indexer", 0, 300))],
        );
        let current = feed_guids("fixture-indexer", 1, RSS_SEEN_GUIDS_PER_INDEXER + 500);

        poll_cycle(&mut seen, &[("fixture-indexer", current.clone())]);

        assert_eq!(seen.len(), current.len());
        assert_eq!(
            poll_cycle(&mut seen, &[("fixture-indexer", current.clone())]),
            0,
            "a caught-up poll larger than the cap must not re-match its own items"
        );
    }

    #[test]
    fn capping_seen_guids_evicts_only_earlier_polls_oldest_first() {
        let mut seen = RssSeenGuids::default();
        let oldest = feed_guids("fixture-indexer", 0, RSS_SEEN_GUIDS_PER_INDEXER);
        let older = feed_guids("fixture-indexer", 1, 50);
        let current = feed_guids("fixture-indexer", 2, 10);
        poll_cycle(&mut seen, &[("fixture-indexer", oldest.clone())]);
        poll_cycle(&mut seen, &[("fixture-indexer", older.clone())]);

        poll_cycle(&mut seen, &[("fixture-indexer", current.clone())]);

        assert_eq!(seen.len(), RSS_SEEN_GUIDS_PER_INDEXER);
        let kept = |guids: &[String]| {
            let by_indexer = &seen.by_indexer["fixture-indexer"];
            guids
                .iter()
                .filter(|guid| by_indexer.contains_key(*guid))
                .count()
        };
        assert_eq!(kept(&current), current.len());
        assert_eq!(kept(&older), older.len());
        assert_eq!(kept(&oldest), RSS_SEEN_GUIDS_PER_INDEXER - 60);
    }

    #[test]
    fn capping_seen_guids_keeps_indexers_not_polled_this_cycle() {
        // Forty indexers with a full hundred-item page each hold more live
        // GUIDs than one shared cap ever allowed.
        let indexers: Vec<String> = Vec::from_fn(40, |index| format!("indexer-{index}"));
        let first_pages: Vec<(&str, Vec<String>)> = indexers
            .iter()
            .map(|indexer| (indexer.as_str(), feed_guids(indexer, 0, 100)))
            .collect();
        let mut seen = RssSeenGuids::default();
        assert_eq!(poll_cycle(&mut seen, &first_pages), 4000);

        // Only the first half is due, and each of their feeds has rolled
        // over completely, several times.
        for page in 1..=10 {
            let rolled: Vec<(&str, Vec<String>)> = indexers[..20]
                .iter()
                .map(|indexer| (indexer.as_str(), feed_guids(indexer, page, 100)))
                .collect();
            assert_eq!(poll_cycle(&mut seen, &rolled), 2000);
        }

        // The second half's feeds are unchanged, so nothing in them is new.
        assert_eq!(poll_cycle(&mut seen, &first_pages[20..]), 0);
        for indexer in &indexers[..20] {
            assert_eq!(seen.by_indexer[indexer].len(), RSS_SEEN_GUIDS_PER_INDEXER);
        }
        assert_eq!(seen.len(), 20 * RSS_SEEN_GUIDS_PER_INDEXER + 20 * 100);
    }

    #[test]
    fn a_guid_another_indexer_returned_is_not_new() {
        let mut seen = RssSeenGuids::default();
        let shared = vec!["shared-fixture-guid".to_string()];
        assert_eq!(poll_cycle(&mut seen, &[("indexer-a", shared.clone())]), 1);
        assert_eq!(poll_cycle(&mut seen, &[("indexer-b", shared.clone())]), 0);
    }

    #[test]
    fn the_sync_worker_keeps_its_shipped_tick_without_an_override() {
        assert_eq!(
            std::env::var(RSS_TARGET_INTERVAL_ENV).ok().as_deref(),
            None,
            "this test asserts the unset default; the suite must not set the override"
        );
        assert_eq!(
            std::env::var(RSS_SYNC_TICK_ENV).ok().as_deref(),
            None,
            "this test asserts the unset default; the suite must not set the override"
        );
        assert_eq!(DEFAULT_RSS_SYNC_TICK, std::time::Duration::from_mins(15));
        assert_eq!(rss_sync_tick_period(), DEFAULT_RSS_SYNC_TICK);
        assert_eq!(
            rss_sync_tick_period_for(DEFAULT_RSS_TARGET_INTERVAL, DEFAULT_RSS_SYNC_TICK),
            DEFAULT_RSS_SYNC_TICK
        );
    }

    #[test]
    fn a_cadence_longer_than_the_tick_never_slows_the_worker_down() {
        assert_eq!(
            rss_sync_tick_period_for(std::time::Duration::from_hours(1), DEFAULT_RSS_SYNC_TICK),
            DEFAULT_RSS_SYNC_TICK,
            "how often an indexer is due is the scheduler's decision, not the worker's"
        );
    }

    #[test]
    fn a_cadence_shorter_than_the_tick_pulls_the_worker_tick_down_with_it() {
        assert_eq!(
            rss_sync_tick_period_for(std::time::Duration::from_secs(5), DEFAULT_RSS_SYNC_TICK),
            std::time::Duration::from_secs(5),
            "a cadence the worker never wakes to honour is not a cadence"
        );
        assert_eq!(
            rss_sync_tick_period_for(std::time::Duration::from_secs(30), DEFAULT_RSS_SYNC_TICK),
            std::time::Duration::from_secs(30)
        );
    }

    #[test]
    fn the_worker_tick_keeps_the_cadence_floor() {
        assert_eq!(
            rss_sync_tick_period_for(std::time::Duration::from_secs(1), DEFAULT_RSS_SYNC_TICK),
            MINIMUM_RSS_TARGET_INTERVAL,
            "the floor that stops the scheduler hot-looping must stop the worker spinning too"
        );
        assert_eq!(
            rss_sync_tick_period_for(std::time::Duration::ZERO, DEFAULT_RSS_SYNC_TICK),
            MINIMUM_RSS_TARGET_INTERVAL
        );
        assert_eq!(
            rss_sync_tick_period_for(
                DEFAULT_RSS_TARGET_INTERVAL,
                std::time::Duration::from_secs(1)
            ),
            MINIMUM_RSS_TARGET_INTERVAL,
            "an over-eager tick override is floored like the cadence itself"
        );
    }

    #[test]
    fn the_tick_override_is_honoured_and_never_outruns_the_cadence() {
        assert_eq!(
            rss_sync_tick_period_for(
                DEFAULT_RSS_TARGET_INTERVAL,
                std::time::Duration::from_secs(15)
            ),
            std::time::Duration::from_secs(15),
            "a shortened tick samples the scheduler more often without changing the cadence"
        );
        assert_eq!(
            rss_sync_tick_period_for(
                std::time::Duration::from_secs(30),
                std::time::Duration::from_mins(15)
            ),
            std::time::Duration::from_secs(30),
            "a cadence shorter than the tick still pulls the tick down"
        );
    }

    #[test]
    fn an_absent_or_unusable_tick_override_falls_back_to_the_shipped_default() {
        assert_eq!(parse_rss_sync_tick(None), DEFAULT_RSS_SYNC_TICK);
        assert_eq!(parse_rss_sync_tick(Some("   ")), DEFAULT_RSS_SYNC_TICK);
        assert_eq!(
            parse_rss_sync_tick(Some("not-a-number")),
            DEFAULT_RSS_SYNC_TICK
        );
        assert_eq!(parse_rss_sync_tick(Some("-30")), DEFAULT_RSS_SYNC_TICK);
        assert_eq!(parse_rss_sync_tick(Some("0")), DEFAULT_RSS_SYNC_TICK);
    }

    #[test]
    fn a_usable_tick_override_is_parsed_and_floored() {
        assert_eq!(
            parse_rss_sync_tick(Some(" 15 ")),
            std::time::Duration::from_secs(15)
        );
        assert_eq!(
            parse_rss_sync_tick(Some("1")),
            MINIMUM_RSS_TARGET_INTERVAL,
            "the floor that stops the scheduler hot-looping must stop the worker spinning too"
        );
        assert_eq!(
            parse_rss_sync_tick(Some("7200")),
            std::time::Duration::from_hours(2)
        );
    }

    #[tokio::test]
    async fn recoverable_scores_agree_in_search_rss_and_pending_reevaluation() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = app
            .add_title(
                &user,
                scryer_domain::NewTitle {
                    name: "Score Movie".into(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    options: scryer_domain::TitleOptions::from_tag_bag(&[
                        "scryer:quality-profile:1080p".to_string(),
                    ]),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let raw = "Score.Movie.2024.1080p.WEB-DL.H.264-GROUP";
        let release = IndexerSearchResult {
            http: None,
            indexer_id: None,
            source: "fixture".into(),
            title: raw.into(),
            link: None,
            download_url: None,
            // This scoring fixture has no configured download client.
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
        let parse_context = crate::release_parser::build_release_parse_context_for_title(
            &title,
            &[],
            Some("movie"),
        );
        let profile = app.resolve_quality_profile_for_title(&title).await.unwrap();
        let rss_now = Utc::now();
        for rescued in [false, true] {
            let mut policies = vec![scryer_rules::UserPolicy {
                id: "pack".into(),
                name: "Pack".into(),
                applied_facets: vec![],
                origin: scryer_rules::PolicyOrigin::System,
                rego_source: scryer_rules::rewrite_package_declaration(
                    "score_entry[\"penalty\"] := scryer.block_score()",
                    "pack",
                ),
            }];
            if rescued {
                policies.push(scryer_rules::UserPolicy {
                    id: "boost".into(), name: "Boost".into(), applied_facets: vec![],
                    origin: scryer_rules::PolicyOrigin::User,
                    rego_source: scryer_rules::rewrite_package_declaration("score_entry[\"boost\"] := 20000 if { lower(input.release.release_group) == \"group\" }", "boost"),
                });
            }
            *app.services.customization.user_rules.write().unwrap() =
                scryer_rules::UserRulesEngine::build(&policies).unwrap();
            let rss = app
                .score_rss_releases(
                    &mut RssTitleContext::new(&title.id),
                    std::slice::from_ref(&release),
                    &title.id,
                    &title.library_id,
                    None,
                    None,
                    Some("movie".into()),
                    title.options.quality_profile_id.as_deref(),
                    title.runtime_minutes,
                    &parse_context,
                    None,
                    None,
                    None,
                    None,
                    &scryer_domain::ProfileSlot::main(),
                    rss_now,
                )
                .await
                .unwrap();
            let search = app
                .score_release_results(
                    vec![release.clone()],
                    &profile,
                    &title.id,
                    None,
                    title.runtime_minutes,
                    &parse_context,
                    None,
                    None,
                    None,
                    rss_now,
                )
                .await
                .unwrap();
            let context = app
                .resolve_canonical_scoring_context(&title, &profile)
                .await;
            let parked = crate::quality::canonical_context::score_parked_release_title(
                &title,
                raw,
                None,
                None,
                &[],
                &[],
                &context,
            );
            let rss_decision = rss[0].quality_profile_decision.as_ref().unwrap();
            assert_eq!(rss_decision.allowed, rescued, "{rss_decision:?}");
            assert_eq!(
                search[0].quality_profile_decision.as_ref().unwrap(),
                rss_decision
            );
            assert_eq!(parked.allowed, rescued);
            assert_eq!(parked.score, rss_decision.release_score);
        }
    }

    #[test]
    fn an_episode_of_an_unknown_type_is_not_an_rss_target() {
        let mut episode = Episode {
            layout: None,
            id: "lantern-e1".to_string(),
            title_id: "lantern".to_string(),
            collection_id: Some("lantern-s1".to_string()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: None,
            title: None,
            air_date: None,
            duration_seconds: None,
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
            created_at: Utc::now(),
        };
        let monitored = HashSet::from(["lantern-s1".to_string()]);
        assert!(AppUseCase::rss_episode_scope_is_target(
            &episode, &monitored
        ));
        episode.episode_type = scryer_domain::EpisodeType::Unknown;
        assert!(!AppUseCase::rss_episode_scope_is_target(
            &episode, &monitored
        ));
    }

    #[tokio::test]
    async fn multilingual_spelling_rss_swedish_unique_alias_and_local_collision() {
        let mut title = make_title("swedish-show", "Over the Atlantic", Some(2019));
        title.facet = MediaFacet::Series;
        title.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "Över Atlanten".into(),
            language: "swe".into(),
            country: None,
        }];
        let raw = "Over.Atlanten.S11E02.SWEDiSH.1080p.WEB.h264-INGRID";
        let attributes = IndexerResponseAttributes::default();
        let bank = build_title_context_bank(std::slice::from_ref(&title));
        assert_eq!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .unwrap()
                .unwrap()
                .title_id,
            title.id
        );
        let mut rival = make_title("other-show", "Over Atlanten", Some(2019));
        rival.facet = MediaFacet::Series;
        rival.monitored = false;
        let bank = build_title_context_bank(&[title, rival]);
        assert!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn multilingual_spelling_rss_retains_raw_id_proof() {
        let mut title = make_title("popes", "Die zwei Päpste", Some(2019));
        title.metadata_language = Some("deu".into());
        title.imdb_id = Some("tt8404614".into());
        let bank = build_title_context_bank(std::slice::from_ref(&title));
        let raw = "Die.zwei.Paepste.1080p.WEB.H265.IMDB.tt8404614-GRP";
        let mut attributes = IndexerResponseAttributes::default();
        assert_eq!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .expect("match release")
                .expect("raw ID")
                .title_id,
            title.id
        );
        attributes.imdb_id = Some("tt0000001".into());
        assert!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .expect("match release")
                .is_none()
        );
    }

    #[tokio::test]
    async fn multilingual_spelling_rss_rejects_a_different_roman_volume() {
        let mut title = make_title("volume-one", "Nymphomaniac Volume I", Some(2013));
        title.metadata_language = Some("eng".into());
        let bank = build_title_context_bank(&[title]);
        assert!(
            match_release_to_title_context(
                "Nymphomaniac.Volume.II.2013.1080p.BluRay.x264-GROUP",
                &IndexerResponseAttributes::default(),
                &bank
            )
            .await
            .expect("match release")
            .is_none()
        );
    }

    #[tokio::test]
    async fn multilingual_spelling_rss_discovers_german_release_and_rejects_collision() {
        let mut title = make_title("popes", "Die zwei Päpste", Some(2019));
        title.metadata_language = Some("deu".to_string());
        let raw = "Die.zwei.Paepste.2019.GERMAN.DL.1080p.HDR.WEB.H265-TSCC";
        let bank = build_title_context_bank(std::slice::from_ref(&title));
        let attributes = IndexerResponseAttributes::default();
        assert_eq!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .expect("match release")
                .expect("RSS spelling match")
                .title_id,
            title.id
        );
        let mut rival = make_title("other", "Die zwei Paepste", Some(2019));
        rival.monitored = false;
        let bank = build_title_context_bank(&[title, rival]);
        assert!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .expect("match release")
                .is_none()
        );
    }

    #[tokio::test]
    async fn multilingual_spelling_rss_native_typo_requires_consistent_ids() {
        let mut title = make_title("native", "静かな夜に遠い空を見上げる物語", Some(2019));
        title.metadata_language = Some("jpn".to_string());
        title.imdb_id = Some("tt1234567".to_string());
        title.external_ids.push(scryer_domain::ExternalId::new(
            "tmdb".to_string(),
            "42".to_string(),
        ));
        let bank = build_title_context_bank(std::slice::from_ref(&title));
        let raw = "静かな夜に遠い海を見上げる物語.2019.1080p.WEB.H265-GRP";
        let mut attributes = IndexerResponseAttributes::default();
        assert!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .expect("match release")
                .is_none()
        );
        attributes.imdb_id = title.imdb_id.clone();
        assert!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .expect("match release")
                .is_some()
        );
        attributes.tmdb_id = Some("99".to_string());
        assert!(
            match_release_to_title_context(raw, &attributes, &bank)
                .await
                .expect("match release")
                .is_none()
        );
    }

    fn make_title(id: &str, name: &str, year: Option<i32>) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: id.to_string(),
            name: name.to_string(),
            facet: MediaFacet::Movie,
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![],
            created_by: None,
            created_at: chrono::Utc::now(),
            year,
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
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
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn make_title_with_aliases(
        id: &str,
        name: &str,
        year: Option<i32>,
        aliases: Vec<&str>,
    ) -> Title {
        let mut t = make_title(id, name, year);
        t.aliases = aliases.into_iter().map(|s| s.to_string()).collect();
        t
    }

    fn make_unmonitored(id: &str, name: &str) -> Title {
        let mut t = make_title(id, name, None);
        t.monitored = false;
        t
    }

    fn rss_routing_plan(entries: &[(&str, bool, &[&str], i64)]) -> Option<IndexerRoutingPlan> {
        Some(IndexerRoutingPlan {
            entries: entries
                .iter()
                .map(|(id, enabled, categories, priority)| {
                    (
                        (*id).to_string(),
                        IndexerRoutingEntry {
                            enabled: *enabled,
                            categories: categories.iter().map(|cat| (*cat).to_string()).collect(),
                            priority: *priority,
                        },
                    )
                })
                .collect(),
        })
    }

    #[test]
    fn rss_routing_preserves_category_ownership_and_scope_exclusions() {
        let plan = merge_rss_indexer_routing([
            (
                "movie",
                rss_routing_plan(&[
                    ("a", true, &["2000"], 2),
                    ("b", false, &["2000"], 1),
                    ("disabled", false, &["2000"], 1),
                ]),
            ),
            (
                "series",
                rss_routing_plan(&[
                    ("a", false, &["5000"], 1),
                    ("b", true, &["5070", "5000", "5000"], 3),
                    ("disabled", false, &[], 1),
                ]),
            ),
            (
                "anime",
                rss_routing_plan(&[
                    ("a", false, &[], 1),
                    ("b", true, &["5070"], 2),
                    ("disabled", false, &[], 1),
                ]),
            ),
        ])
        .expect("configured RSS routing");

        assert_eq!(plan.entries["a"].categories, ["2000"]);
        assert_eq!(plan.entries["b"].categories, ["5000", "5070"]);
        assert!(plan.entries["a"].enabled);
        assert!(plan.entries["b"].enabled);
        assert_eq!(plan.entries["a"].priority, 2);
        assert_eq!(plan.entries["b"].priority, 2);
        assert!(!plan.entries["disabled"].enabled);
        assert!(plan.entries["disabled"].categories.is_empty());
        assert_eq!(
            crate::indexer_search_eligibility(Some(&plan), None, "disabled"),
            crate::IndexerSearchEligibility::DisabledForScope,
        );
        assert_eq!(
            crate::indexer_search_eligibility(Some(&plan), None, "unconfigured"),
            crate::IndexerSearchEligibility::Eligible,
        );
    }

    #[test]
    fn rss_routing_expands_defaults_only_for_the_owning_indexer() {
        let plan = merge_rss_indexer_routing([
            (
                "movie",
                rss_routing_plan(&[("a", true, &[], 1), ("b", false, &[], 1)]),
            ),
            (
                "series",
                rss_routing_plan(&[("a", false, &[], 1), ("b", true, &[], 1)]),
            ),
            (
                "anime",
                rss_routing_plan(&[("a", false, &[], 1), ("b", true, &[], 1)]),
            ),
        ])
        .expect("configured RSS routing");

        assert_eq!(plan.entries["a"].categories, ["2000"]);
        assert_eq!(plan.entries["b"].categories, ["5000", "5070"]);
    }

    #[test]
    fn rss_routing_retains_an_all_disabled_plan() {
        let plan = merge_rss_indexer_routing([
            ("movie", rss_routing_plan(&[("a", false, &[], 1)])),
            ("series", rss_routing_plan(&[("a", false, &[], 1)])),
            ("anime", rss_routing_plan(&[("a", false, &[], 1)])),
        ])
        .expect("explicit exclusion must survive");

        assert!(!plan.entries["a"].enabled);
        assert!(plan.entries["a"].categories.is_empty());
    }

    #[test]
    fn rss_routing_without_configuration_preserves_default_search() {
        assert!(
            merge_rss_indexer_routing([("movie", None), ("series", None), ("anime", None),])
                .is_none()
        );
    }

    #[test]
    fn rss_routing_inherits_defaults_from_missing_plans_and_entries() {
        for series_plan in [None, rss_routing_plan(&[("other", false, &[], 1)])] {
            let plan = merge_rss_indexer_routing([
                ("movie", rss_routing_plan(&[("a", false, &[], 1)])),
                ("series", series_plan),
                ("anime", rss_routing_plan(&[("a", false, &[], 1)])),
            ])
            .expect("configured RSS routing");

            assert!(plan.entries["a"].enabled);
            assert_eq!(plan.entries["a"].categories, ["5000"]);
            assert_eq!(
                crate::indexer_search_eligibility(Some(&plan), None, "a"),
                crate::IndexerSearchEligibility::Eligible,
            );
        }
    }

    #[test]
    fn rss_categories_expand_empty_routing_entries_to_scope_defaults() {
        let entry = IndexerRoutingEntry {
            enabled: true,
            categories: vec![],
            priority: 0,
        };

        assert_eq!(
            rss_categories_for_routing_entry("movie", &entry),
            vec!["2000"]
        );
        assert_eq!(
            rss_categories_for_routing_entry("series", &entry),
            vec!["5000"]
        );
        assert_eq!(
            rss_categories_for_routing_entry("anime", &entry),
            vec!["5070"]
        );
    }

    #[test]
    fn rss_categories_preserve_explicit_routing_categories() {
        let entry = IndexerRoutingEntry {
            enabled: true,
            categories: vec!["5040".to_string()],
            priority: 0,
        };

        assert_eq!(
            rss_categories_for_routing_entry("series", &entry),
            vec!["5040"]
        );
    }

    // ── normalize_for_matching ──────────────────────────────────────

    #[test]
    fn normalize_basic_title() {
        assert_eq!(
            normalize_for_matching("The Silver Harbor"),
            "the silver harbor"
        );
    }

    #[test]
    fn normalize_dots_and_dashes() {
        assert_eq!(
            normalize_for_matching("The.Silver.Harbor-2008"),
            "the silver harbor 2008"
        );
    }

    #[test]
    fn normalize_underscores() {
        assert_eq!(
            normalize_for_matching("the_silver_harbor"),
            "the silver harbor"
        );
    }

    #[test]
    fn normalize_strips_special_chars() {
        assert_eq!(
            normalize_for_matching("Sky-Rider: Beyond the Silent City"),
            "sky rider beyond the silent city"
        );
    }

    #[test]
    fn normalize_collapses_whitespace() {
        assert_eq!(
            normalize_for_matching("  The   Silver   Harbor  "),
            "the silver harbor"
        );
    }

    #[test]
    fn normalize_empty() {
        assert_eq!(normalize_for_matching(""), "");
    }

    #[test]
    fn normalize_unicode_alphanumeric() {
        // A diacritic on a Latin letter is dropped, as release names often do.
        assert_eq!(normalize_for_matching("café"), "cafe");
    }

    // ── build_title_context_bank ────────────────────────────────────

    /// The evidence the bank builds for one title, as the poll builds it.
    async fn bank_candidate(bank: &TitleContextBank, title: &Title) -> TitleContextCandidate {
        let spelling = Arc::new(
            crate::title_matching::relaxed::SpellingCandidates::from_titles(std::slice::from_ref(
                title,
            )),
        );
        let facts = bank
            .matcher
            .match_facts(&[title])
            .await
            .expect("match facts");
        bank.candidates(&[title], &spelling, &facts)
            .await
            .expect("bank candidate")
            .remove(0)
    }

    #[tokio::test]
    async fn context_bank_indexes_by_primary_name() {
        let titles = vec![make_title("t1", "Neon Cipher", Some(2010))];
        let bank = build_title_context_bank(&titles);
        let candidate = bank_candidate(&bank, &titles[0]).await;
        assert_eq!(candidate.info.title_id, "t1");
        assert!(
            candidate
                .evidence
                .lookup_keys
                .iter()
                .any(|key| key == "neon cipher")
        );
        assert_eq!(
            match_release("Neon.Cipher.2010.1080p.BluRay.x264", &bank)
                .await
                .expect("primary name is discoverable")
                .title_id,
            "t1"
        );
    }

    #[test]
    fn a_scope_only_leaves_rss_when_every_indexer_is_explicitly_excluded() {
        let known = |ids: &[&str]| ids.iter().map(|id| (*id).to_string()).collect::<Vec<_>>();
        assert!(
            scope_polls_any_rss_indexer(None, &known(&["a"])),
            "no routing override means the facet defaults still poll"
        );
        let all_excluded = rss_routing_plan(&[("a", false, &["2000"], 1)]);
        assert!(!scope_polls_any_rss_indexer(
            all_excluded.as_ref(),
            &known(&["a"])
        ));
        assert!(
            scope_polls_any_rss_indexer(all_excluded.as_ref(), &known(&["a", "unnamed"])),
            "an indexer the plan never names inherits the facet defaults and still polls"
        );
        assert!(
            scope_polls_any_rss_indexer(all_excluded.as_ref(), &[]),
            "an unknown indexer set can never rule a scope out"
        );
        let one_enabled = rss_routing_plan(&[("a", false, &["2000"], 1), ("b", true, &[], 1)]);
        assert!(scope_polls_any_rss_indexer(
            one_enabled.as_ref(),
            &known(&["a", "b"])
        ));
    }

    #[tokio::test]
    async fn the_bank_narrows_to_scoped_titles_but_ambiguity_stays_global() {
        let covered = make_title("t1", "Tide Chart", Some(2023));
        let mut out_of_scope = make_title("t2", "Tide Chart", Some(1999));
        out_of_scope.library_id = "library-out-of-scope".to_string();

        let titles = vec![covered.clone(), out_of_scope.clone()];
        // The matcher always sees the whole catalog; only the scope test narrows.
        let scoped = TitleContextBank::new(
            crate::import_title_resolution::MonitoredTitleMatcher::over_titles(titles.clone()),
            |title| title.id == "t1",
        );

        assert_eq!(
            match_release("Tide.Chart.2023.1080p.WEB.H264-GRP", &scoped)
                .await
                .expect("the covered title still matches")
                .title_id,
            "t1"
        );
        assert!(
            match_release("Tide.Chart.1999.1080p.WEB.H264-GRP", &scoped)
                .await
                .is_none(),
            "an unrouted scope contributes no candidate"
        );

        let scoped_ambiguity = bank_candidate(&scoped, &covered)
            .await
            .evidence
            .ambiguity
            .shared_lookup_keys;
        assert!(
            !scoped_ambiguity.is_empty(),
            "an out-of-scope title is still a collider: dropping it would turn an \
             ambiguous match into a confident one"
        );

        let unscoped = build_title_context_bank(&titles);
        assert_eq!(
            bank_candidate(&unscoped, &covered)
                .await
                .evidence
                .ambiguity
                .shared_lookup_keys,
            scoped_ambiguity,
            "scoping must not change what the guard sees"
        );
    }

    #[test]
    fn a_library_refuses_only_the_indexers_it_explicitly_excludes() {
        let plan = rss_routing_plan(&[("torrent", false, &[], 1), ("newznab", true, &[], 1)]);
        assert!(!library_routing_admits_indexer(
            plan.as_ref(),
            "torrent",
            &[]
        ));
        assert!(library_routing_admits_indexer(
            plan.as_ref(),
            "newznab",
            &[]
        ));
        assert!(
            library_routing_admits_indexer(plan.as_ref(), "unnamed", &[]),
            "an indexer the plan never names inherits the facet defaults"
        );
        assert!(
            library_routing_admits_indexer(None, "torrent", &[]),
            "no routing override admits every indexer"
        );
    }

    #[test]
    fn a_library_with_named_categories_takes_only_items_filed_under_them() {
        let cats = |values: &[&str]| values.iter().map(|v| (*v).to_string()).collect::<Vec<_>>();
        let plan = rss_routing_plan(&[("newznab", true, &["2040", "100100"], 1)]);
        assert!(library_routing_admits_indexer(
            plan.as_ref(),
            "newznab",
            &cats(&["2000", "2040"])
        ));
        assert!(
            !library_routing_admits_indexer(plan.as_ref(), "newznab", &cats(&["2045"])),
            "a sibling subcategory the library does not name is refused"
        );
        assert!(
            !library_routing_admits_indexer(plan.as_ref(), "newznab", &cats(&["2000"])),
            "a parent does not stand in for the subcategory the library named"
        );
        assert!(
            library_routing_admits_indexer(plan.as_ref(), "newznab", &cats(&["100100"])),
            "custom categories match exactly"
        );
        assert!(
            library_routing_admits_indexer(plan.as_ref(), "newznab", &[]),
            "an uncategorized item is judged on the indexer alone"
        );

        let parent = rss_routing_plan(&[("newznab", true, &["2000"], 1)]);
        assert!(
            library_routing_admits_indexer(parent.as_ref(), "newznab", &cats(&["2040"])),
            "a standard parent family includes its subcategories"
        );
        let defaults = rss_routing_plan(&[("newznab", true, &[], 1)]);
        assert!(
            library_routing_admits_indexer(defaults.as_ref(), "newznab", &cats(&["5040"])),
            "a library on the facet defaults does not narrow by category"
        );
    }

    #[tokio::test]
    async fn a_feed_item_only_matches_titles_whose_library_routes_its_indexer() {
        let mut stream = make_title("stream-title", "Harbor Signal", Some(2021));
        stream.library_id = "library-stream".to_string();
        let mut local = make_title("local-title", "Quiet Orchard", Some(2019));
        local.library_id = "library-local".to_string();

        let mut plans = HashMap::new();
        plans.insert(
            "library-stream".to_string(),
            rss_routing_plan(&[("torrent", false, &[], 1), ("newznab", true, &[], 1)]),
        );
        plans.insert("library-local".to_string(), None);
        let bank = TitleContextBank::new(
            crate::import_title_resolution::MonitoredTitleMatcher::over_titles(vec![stream, local]),
            |_| true,
        )
        .with_indexer_admission(move |title, indexer_id, categories| {
            plans.get(&title.library_id).is_some_and(|plan| {
                library_routing_admits_indexer(plan.as_ref(), indexer_id, categories)
            })
        });

        let attributes = IndexerResponseAttributes::default();
        let matched = |release_title: &'static str, indexer_id: Option<&'static str>| {
            let attributes = &attributes;
            let bank = &bank;
            async move {
                match_releases_to_title_context(
                    &[ReleaseMatchRequest {
                        release_title,
                        response_attributes: attributes,
                        indexer_id,
                        posted_year: None,
                    }],
                    bank,
                )
                .await
                .expect("matching runs")
                .pop()
                .flatten()
                .map(|info| info.title_id)
            }
        };

        let stream_release = "Harbor.Signal.2021.1080p.WEB.H264-GRP";
        assert_eq!(
            matched(stream_release, Some("torrent")).await,
            None,
            "the stream library excludes the torrent indexer"
        );
        assert_eq!(
            matched(stream_release, Some("newznab")).await.as_deref(),
            Some("stream-title")
        );
        assert_eq!(
            matched(stream_release, Some("unnamed")).await.as_deref(),
            Some("stream-title"),
            "an indexer the library never names keeps the facet defaults"
        );
        assert_eq!(
            matched(stream_release, None).await.as_deref(),
            Some("stream-title"),
            "an item with no indexer is judged on scope alone"
        );
        assert_eq!(
            matched("Quiet.Orchard.2019.1080p.WEB.H264-GRP", Some("torrent"))
                .await
                .as_deref(),
            Some("local-title"),
            "a library without overrides still takes the torrent feed"
        );
    }

    #[tokio::test]
    async fn context_bank_skips_unmonitored() {
        let titles = vec![make_unmonitored("t1", "Neon Cipher")];
        let bank = build_title_context_bank(&titles);
        assert!(
            match_release("Neon.Cipher.2010.1080p.BluRay.x264", &bank)
                .await
                .is_none(),
            "an unmonitored title is never a candidate"
        );
    }

    #[tokio::test]
    async fn context_bank_indexes_aliases() {
        let titles = vec![make_title_with_aliases(
            "t1",
            "Lantern Tide",
            Some(2001),
            vec!["Lantern Tide: Hidden Current"],
        )];
        let bank = build_title_context_bank(&titles);
        let candidate = bank_candidate(&bank, &titles[0]).await;
        assert!(
            candidate
                .evidence
                .lookup_keys
                .iter()
                .any(|key| key == "lantern tide")
        );
        assert!(
            candidate
                .evidence
                .lookup_keys
                .iter()
                .any(|key| key == "lantern tide hidden current")
        );
        for raw in [
            "Lantern.Tide.2001.1080p.WEB.H264-GRP",
            "Lantern.Tide.Hidden.Current.2001.1080p.WEB.H264-GRP",
        ] {
            assert_eq!(
                match_release(raw, &bank)
                    .await
                    .unwrap_or_else(|| panic!("{raw} should match through the alias index"))
                    .title_id,
                "t1"
            );
        }
    }

    #[tokio::test]
    async fn context_bank_keeps_multiple_titles_same_normalized_name() {
        let titles = vec![
            make_title("t1", "Glass Harbor", Some(1984)),
            make_title("t2", "Glass Harbor", Some(2021)),
        ];
        let bank = build_title_context_bank(&titles);
        for (year, expected) in [(1984, "t1"), (2021, "t2")] {
            assert_eq!(
                match_release(&format!("Glass.Harbor.{year}.1080p.WEB.H264-GRP"), &bank)
                    .await
                    .unwrap_or_else(|| panic!("{year} twin should stay discoverable"))
                    .title_id,
                expected,
                "both same-name titles remain candidates"
            );
        }
    }

    // ── match_release_to_title_context ──────────────────────────────

    /// Title matching without any indexer id assertion — the shape almost every
    /// matcher test wants. Tests that exercise A2(2) call the real function.
    async fn match_release(
        release_title: &str,
        context_bank: &TitleContextBank,
    ) -> Option<TitleMatchInfo> {
        match_release_to_title_context(
            release_title,
            &IndexerResponseAttributes::default(),
            context_bank,
        )
        .await
        .expect("match release")
    }

    #[tokio::test]
    async fn match_exact_title() {
        let titles = vec![make_title("t1", "Neon Cipher", Some(2010))];
        let bank = build_title_context_bank(&titles);
        let result = match_release("Neon.Cipher.2010.1080p.BluRay.x264", &bank).await;
        assert!(result.is_some(), "exact match should succeed");
        assert_eq!(result.unwrap().title_id, "t1");
    }

    #[tokio::test]
    async fn match_prefers_year_match() {
        let titles = vec![
            make_title("t1", "Glass Harbor", Some(1984)),
            make_title("t2", "Glass Harbor", Some(2021)),
        ];
        let bank = build_title_context_bank(&titles);
        let result = match_release("Glass.Harbor.2021.1080p.BluRay.x264", &bank).await;
        assert!(result.is_some(), "result was None");
        assert_eq!(result.unwrap().title_id, "t2");
    }

    #[tokio::test]
    async fn match_with_year_stripped_from_release() {
        // Release has "Title 2010", lookup only has "Title" (with year in metadata)
        let t = make_title("t1", "Neon Cipher", Some(2010));
        // Name doesn't include the year
        let titles = vec![t];
        let bank = build_title_context_bank(&titles);
        let result = match_release("Neon.Cipher.2010.1080p.BluRay", &bank).await;
        assert!(result.is_some());
        assert_eq!(result.unwrap().title_id, "t1");
    }

    #[tokio::test]
    async fn match_release_title_without_year_finds_title_with_year() {
        // Lookup has "title 2024", release only has "title"
        let titles = vec![make_title("t1", "Glass Harbor 2024", Some(2024))];
        let bank = build_title_context_bank(&titles);
        let result = match_release("Glass Harbor", &bank).await;
        // Should match via the reverse year-addition path
        assert!(result.is_some());
        assert_eq!(result.unwrap().title_id, "t1");
    }

    /// A romanized release name spells the cour alias slightly differently
    /// than the catalog does (`Gasshou wo` against `Gassho o`). The canonical
    /// relaxed matcher knows those are the same romanization, so RSS must not
    /// drop the release.
    #[tokio::test]
    async fn match_romanized_release_to_a_tagged_romaji_alias() {
        let mut title = make_title("t1", "Fullmetal Alchemist Brotherhood", Some(2009));
        title.facet = MediaFacet::Anime;
        title.metadata_language = Some("eng".into());
        title.tagged_aliases = vec![
            scryer_domain::TaggedAlias {
                name: "Hagane no Renkinjutsushi Fullmetal Alchemist Final Chorus".into(),
                language: "x-jat".into(),
                country: None,
            },
            scryer_domain::TaggedAlias {
                name:
                    "Hagane no Renkinjutsushi Saigo no Gassho o Utau Toki no Hikari to Kage no Uta"
                        .into(),
                language: "x-jat".into(),
                country: None,
            },
        ];
        let titles = vec![title];
        let bank = build_title_context_bank(&titles);

        let result = match_release(
            "Hagane no Renkinjutsushi Saigo no Gasshou wo Utau Toki no Hikari to Kage no Uta - 23.720p.WEB-DL.AV1.AAC2.0-NTb",
            &bank,
        ).await;

        assert_eq!(
            result.map(|info| info.title_id).as_deref(),
            Some("t1"),
            "a romanized cour alias spelling must still resolve to the title"
        );
    }

    /// The catalog's aliases carry the series name; a cour's own name lives
    /// only in the anime numbering bridge. A release named after the cour has
    /// to reach title matching with that name in evidence, or it is dropped
    /// before numbering is ever consulted.
    #[tokio::test]
    async fn match_romanized_release_to_a_bridge_cour_title() {
        let mut title = make_title("t1", "Fullmetal Alchemist Brotherhood", Some(2009));
        title.facet = MediaFacet::Anime;
        title.metadata_language = Some("eng".into());
        let bridge = scryer_domain::AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-01-01".into(),
            corroborating_order: None,
            seasons: vec![scryer_domain::AnimeCommunitySeason {
                index: 4,
                titles: vec![
                    "Hagane no Renkinjutsushi Fullmetal Alchemist Final Chorus".into(),
                    "Hagane no Renkinjutsushi Saigo no Gassho o Utau Toki no Hikari to Kage no Uta"
                        .into(),
                ],
                ..Default::default()
            }],
        };
        let titles = vec![title_with_bridge_cour_titles(&title, Some(&bridge))];
        let bank = build_title_context_bank(&titles);

        let result = match_release(
            "Hagane no Renkinjutsushi Saigo no Gasshou wo Utau Toki no Hikari to Kage no Uta - 23.720p.WEB-DL.AV1.AAC2.0-NTb",
            &bank,
        ).await;

        assert_eq!(
            result.map(|info| info.title_id).as_deref(),
            Some("t1"),
            "a bridge cour name must be title-matching evidence for its title"
        );
    }

    /// The bridge is the only source allowed to add these names: a title with
    /// no bridge keeps exactly the aliases the catalog gave it, and a release
    /// named after a cour it does not carry still matches nothing.
    #[tokio::test]
    async fn a_title_without_a_bridge_keeps_its_own_aliases_only() {
        let mut title = make_title("t1", "Fullmetal Alchemist Brotherhood", Some(2009));
        title.facet = MediaFacet::Anime;
        let bridged = title_with_bridge_cour_titles(&title, None);
        assert_eq!(bridged.aliases, title.aliases);
        assert_eq!(bridged.tagged_aliases, title.tagged_aliases);

        let bank = build_title_context_bank(&[bridged]);
        let result = match_release(
            "Hagane no Renkinjutsushi Saigo no Gasshou wo Utau Toki no Hikari to Kage no Uta - 23.720p.WEB-DL.AV1.AAC2.0-NTb",
            &bank,
        ).await;
        assert!(
            result.is_none(),
            "without a bridge there is no cour name to match on"
        );
    }

    #[tokio::test]
    async fn match_no_match_returns_none() {
        let titles = vec![make_title("t1", "Neon Cipher", Some(2010))];
        let bank = build_title_context_bank(&titles);
        let result = match_release("Totally.Unknown.Movie.2024.1080p", &bank).await;
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn match_empty_release_title_returns_none() {
        let titles = vec![make_title("t1", "Neon Cipher", Some(2010))];
        let bank = build_title_context_bank(&titles);
        let result = match_release("", &bank).await;
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn match_via_alias() {
        let titles = vec![make_title_with_aliases(
            "t1",
            "Lantern Tide",
            Some(2001),
            vec!["Hoshi to Kaze no Shirabe"],
        )];
        let bank = build_title_context_bank(&titles);
        let result = match_release("Hoshi.to.Kaze.no.Shirabe", &bank).await;
        assert!(result.is_some());
        assert_eq!(result.unwrap().title_id, "t1");
    }

    #[tokio::test]
    async fn match_via_release_aka_title_variant() {
        let titles = vec![make_title_with_aliases(
            "t1",
            "My Lighthouse",
            Some(2020),
            vec!["Mon Phare"],
        )];
        let bank = build_title_context_bank(&titles);
        let result = match_release(
            "Mon.Phare.A.K.A.My.Lighthouse.2020.1080p.BluRay.x264-GRP",
            &bank,
        )
        .await;
        assert!(result.is_some());
        assert_eq!(result.unwrap().title_id, "t1");
    }

    #[tokio::test]
    async fn match_via_release_slash_title_variant() {
        let titles = vec![make_title_with_aliases(
            "t1",
            "My Lighthouse",
            Some(2020),
            vec!["Mon Phare"],
        )];
        let bank = build_title_context_bank(&titles);
        let result = match_release(
            "Mon Phare / My Lighthouse 2020 1080p BluRay x264-GRP",
            &bank,
        )
        .await;
        assert!(result.is_some());
        assert_eq!(result.unwrap().title_id, "t1");
    }

    // ── single-token containment junk (prod regression: title "Pals") ──

    fn make_series_title(id: &str, name: &str, year: Option<i32>) -> Title {
        let mut t = make_title(id, name, year);
        t.facet = MediaFacet::Series;
        t.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        t
    }

    #[tokio::test]
    async fn single_token_title_rejects_mid_name_containment_junk() {
        let titles = vec![make_series_title("pals", "Pals", Some(1994))];
        let bank = build_title_context_bank(&titles);
        for junk in [
            "Puppy.Harbor.Days.S02E23E24.Heroes.and.Pals.The.Cookie.Crumbles.1080p.PMTP.WEB-DL.AAC2.0.x264-AndreMor",
            "Wardens.of.the.Shadow.Reef.S01E14.Family.and.Pals.1080p.CR.WEB-DL.MULTi.AAC2.0.H264.Msubs-ToonsHub",
            "Suburban.Dad.S09E05.Why.Cant.We.Be.Pals.1080p.DSNP.WEB-DL.DDP5.1.H.264-AndreMor",
            "Kalou.S01E10.Kalous.Pals.720p.PLUTO.WEB-DL.AAC2.0.x264-AndreMor",
            "ToonsHub.My.Pals.Little.Cousin.Has.A.Grudge.S01E09.1080p.CR.WEB-DL.AAC2.0.H264",
        ] {
            assert!(
                match_release(junk, &bank).await.is_none(),
                "containment junk must not match single-token title: {junk}"
            );
        }
    }

    #[tokio::test]
    async fn single_token_title_still_matches_head_anchored_release() {
        let titles = vec![make_series_title("pals", "Pals", Some(1994))];
        let bank = build_title_context_bank(&titles);
        let result = match_release(
            "Pals.S01E10.The.One.With.The.Parrot.1080p.BluRay.x264-GRP",
            &bank,
        )
        .await;
        assert!(result.is_some(), "head-anchored release must still match");
        assert_eq!(result.unwrap().title_id, "pals");
    }

    #[tokio::test]
    async fn single_token_title_matches_with_year_corroboration() {
        let titles = vec![make_series_title("pals", "Pals", Some(1994))];
        let bank = build_title_context_bank(&titles);
        let result = match_release("Pals.1994.S02E14.1080p.WEB-DL.x264-GRP", &bank).await;
        assert!(result.is_some(), "year-corroborated release must match");
    }

    // ── RSS collision conservatism (Sonarr parity) ───────────────────────────

    /// The incident pair on the RSS path: the live-action `Tide Chart` (2023)
    /// and the anime (1999) share the bare canonical key in one library.
    fn tide_chart_rss_bank() -> TitleContextBank {
        let mut anime = make_series_title("tide-chart-anime", "Tide Chart", Some(1999));
        anime.facet = MediaFacet::Anime;
        build_title_context_bank(&[
            make_series_title("tide-chart-live", "Tide Chart", Some(2023)),
            anime,
        ])
    }

    #[tokio::test]
    async fn shared_bare_key_collision_skips_release_without_disambiguator() {
        // Two library titles answer to the same bare key and nothing separates
        // them, so assigning by score/title-id tiebreak would be a coin flip.
        let bank = tide_chart_rss_bank();
        assert!(
            match_release("Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP", &bank)
                .await
                .is_none(),
            "colliding bare key with no disambiguator must skip the release"
        );
    }

    #[tokio::test]
    async fn shared_bare_key_collision_assigns_when_a_response_id_disambiguates() {
        // A2(2) on the RSS lane: the release name is the same coin flip, but the
        // indexer asserted the live-action title's own TVDB id.
        let mut live_action = make_series_title("tide-chart-live", "Tide Chart", Some(2023));
        live_action.external_ids = vec![scryer_domain::ExternalId::new(
            "tvdb".to_string(),
            "393199".to_string(),
        )];
        let mut anime = make_series_title("tide-chart-anime", "Tide Chart", Some(1999));
        anime.facet = MediaFacet::Anime;
        let bank = build_title_context_bank(&[live_action, anime]);

        let result = match_release_to_title_context(
            "Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP",
            &IndexerResponseAttributes {
                tvdb_id: Some("393199".to_string()),
                ..Default::default()
            },
            &bank,
        )
        .await
        .expect("match release");

        assert_eq!(
            result.map(|info| info.title_id).as_deref(),
            Some("tide-chart-live"),
            "an indexer-asserted id resolves the collision instead of skipping"
        );
    }

    #[tokio::test]
    async fn trailing_group_word_matches_the_feed_only_on_external_id_agreement() {
        let mut base = make_series_title("hoshikage", "Hoshikage Kiroku", Some(2014));
        base.external_ids = vec![scryer_domain::ExternalId::new(
            "tvdb".to_string(),
            "900010".to_string(),
        )];
        let bank = build_title_context_bank(&[base]);
        let release = "Hoshikage.Kiroku.TQX.S01E21.1080p.WEB-DL";
        let asserted = |tvdb_id: &str| IndexerResponseAttributes {
            tvdb_id: Some(tvdb_id.to_string()),
            ..Default::default()
        };

        let agreeing = match_release_to_title_context(release, &asserted("900010"), &bank)
            .await
            .expect("match release");
        assert_eq!(
            agreeing.map(|info| info.title_id).as_deref(),
            Some("hoshikage")
        );
        assert!(match_release(release, &bank).await.is_none());
        assert!(
            match_release_to_title_context(
                "Hoshikage.Kiroku.Shippuden.S01E21.1080p.WEB-DL",
                &asserted("900011"),
                &bank,
            )
            .await
            .expect("match release")
            .is_none(),
            "a spin-off carrying its own id never resolves to the base show"
        );
    }

    #[tokio::test]
    async fn shared_bare_key_collision_assigns_when_year_disambiguates() {
        let bank = tide_chart_rss_bank();
        let result = match_release("Tide.Chart.2023.S02E01.1080p.WEB-DL.x264-GRP", &bank).await;
        assert_eq!(
            result.map(|info| info.title_id).as_deref(),
            Some("tide-chart-live"),
            "a year-stamped release names exactly one of the colliding titles"
        );
    }

    #[test]
    fn validator_rejects_target_biased_containment_projection() {
        // The target-biased parse projects "PALS" out of this name even
        // though the release is a different show whose episode title merely
        // contains the word; the validator must not accept that projection.
        let title = make_series_title("pals", "Pals", Some(1994));
        let evidence = canonical_title_evidence(&title);
        let junk = "Puppy.Harbor.Days.S02E23E24.Heroes.and.Pals.The.Cookie.Crumbles.1080p.PMTP.WEB-DL.AAC2.0.x264-AndreMor";
        let parsed = crate::parse_release_metadata_for_target(junk, &evidence.parse_context);
        assert!(!parsed_release_matches_title_evidence(&parsed, &evidence));
    }

    #[tokio::test]
    async fn electric_bloom_cannot_prove_the_bloom_alias() {
        let titles = vec![make_title_with_aliases(
            "quiet-meadow",
            "The Quiet Meadow Blooms with Splendor",
            Some(2025),
            vec!["BLOOM"],
        )];
        let bank = build_title_context_bank(&titles);
        let release = "Electric.Bloom.S01E09.How.it.all.came.out.of.the.wash.MULTI.1080p.DSNP.WEB-DL.DDP5.1.H.264";

        assert!(
            match_release(release, &bank).await.is_none(),
            "a partial alias must not project the target over an unexplained title token"
        );
    }

    #[tokio::test]
    async fn one_word_alias_requires_year_or_external_id() {
        let titles = vec![make_title_with_aliases(
            "quiet-meadow",
            "The Quiet Meadow Blooms with Splendor",
            Some(2025),
            vec!["BLOOM"],
        )];
        let bank = build_title_context_bank(&titles);

        assert!(
            match_release("Bloom.S01E01.1080p.WEB-DL", &bank)
                .await
                .is_none()
        );
        assert_eq!(
            match_release("Bloom.2025.S01E01.1080p.WEB-DL", &bank)
                .await
                .map(|info| info.title_id)
                .as_deref(),
            Some("quiet-meadow")
        );
    }

    #[test]
    fn validator_accepts_head_anchored_release_without_year() {
        let title = make_series_title("pals", "Pals", Some(1994));
        let evidence = canonical_title_evidence(&title);
        let legit = "Pals.S05E03.The.Hundredth.One.1080p.BluRay.x264-GRP";
        let parsed = crate::parse_release_metadata_for_target(legit, &evidence.parse_context);
        assert!(parsed_release_matches_title_evidence(&parsed, &evidence));
    }

    #[tokio::test]
    async fn multi_token_title_matches_with_unbracketed_group_prefix() {
        // One leading release-group token before the title, no year in the
        // release name — must still head-anchor within the tolerance window.
        let titles = vec![make_series_title("cookxfamily", "Cook x Family", None)];
        let bank = build_title_context_bank(&titles);
        let candidate = bank_candidate(&bank, &titles[0]).await;
        let parsed = crate::parse_release_metadata_for_target(
            "ToonsHub.Cook.x.Family.S03E07.1080p.AMZN.WEB-DL.DDP2.0.H264",
            &candidate.evidence.parse_context,
        );
        assert!(parsed_release_matches_title_evidence(
            &parsed,
            &candidate.evidence
        ));
        let result = match_release(
            "ToonsHub.Cook.x.Family.S03E07.1080p.AMZN.WEB-DL.DDP2.0.H264",
            &bank,
        )
        .await;
        assert!(result.is_some(), "group-prefixed release must still match");
        assert_eq!(result.unwrap().title_id, "cookxfamily");
    }

    #[tokio::test]
    async fn unknown_unbracketed_prefix_does_not_count_as_a_release_group() {
        let titles = vec![make_series_title("cookxfamily", "Cook x Family", None)];
        let bank = build_title_context_bank(&titles);

        assert!(
            match_release(
                "RandomTag.Cook.x.Family.S03E07.1080p.AMZN.WEB-DL.DDP2.0.H264",
                &bank,
            )
            .await
            .is_none()
        );
    }

    #[tokio::test]
    async fn title_matches_with_bracketed_group_prefix() {
        let titles = vec![make_series_title(
            "kagerou",
            "Kagerou Kanmuri no Koubou",
            None,
        )];
        let bank = build_title_context_bank(&titles);
        let result = match_release(
            "[SubsPlease] Kagerou Kanmuri no Koubou - 12 (720p) [53B226F0]",
            &bank,
        )
        .await;
        assert!(
            result.is_some(),
            "bracket-group release must strip to a head-anchored title"
        );
        assert_eq!(result.unwrap().title_id, "kagerou");
    }

    #[tokio::test]
    async fn hyphenated_bracket_group_prefix_matches() {
        let titles = vec![make_series_title(
            "hoshiba",
            "Hoshiba Kaisei Nameless Wanderer",
            None,
        )];
        let bank = build_title_context_bank(&titles);
        let result = match_release(
            "[Erai-raws] Hoshiba Kaisei Nameless Wanderer S03E05 [1080p CR WEB-DL AVC AAC][MultiSub]",
            &bank,
        ).await;
        assert!(
            result.is_some(),
            "multi-token bracket group must strip out of the title span"
        );
        assert_eq!(result.unwrap().title_id, "hoshiba");
    }

    #[tokio::test]
    async fn two_token_bracket_group_prefix_matches() {
        let titles = vec![make_series_title(
            "silver-vale",
            "Silver Horizon Distant Vale",
            None,
        )];
        let bank = build_title_context_bank(&titles);
        let result = match_release(
            "[Anime Time] Silver Horizon Distant Vale - 05 [1080p][HEVC 10bit x265][AAC][Multi Sub]",
            &bank,
        ).await;
        assert!(
            result.is_some(),
            "space-separated bracket group must strip out of the title span"
        );
        assert_eq!(result.unwrap().title_id, "silver-vale");
    }

    #[tokio::test]
    async fn known_release_group_dotted_prefix_matches() {
        let titles = vec![make_series_title(
            "hoshiba",
            "Hoshiba Kaisei Nameless Wanderer",
            None,
        )];
        let bank = build_title_context_bank(&titles);
        let result = match_release(
            "Erai-raws.Hoshiba.Kaisei.Nameless.Wanderer.S03E05.1080p.CR.WEB-DL",
            &bank,
        )
        .await;
        assert!(
            result.is_some(),
            "an unbracketed known release-group run must anchor past the prefix"
        );
        assert_eq!(result.unwrap().title_id, "hoshiba");
    }

    #[tokio::test]
    async fn unknown_multi_token_prefix_still_rejects() {
        let titles = vec![make_series_title(
            "hoshiba",
            "Hoshiba Kaisei Nameless Wanderer",
            None,
        )];
        let bank = build_title_context_bank(&titles);
        assert!(
            match_release(
                "Totally.Unknown.Grp.Hoshiba.Kaisei.Nameless.Wanderer.S03E05.1080p.WEB-DL",
                &bank,
            )
            .await
            .is_none(),
            "an unknown multi-token prefix is containment junk, not a group tag"
        );
    }

    #[tokio::test]
    async fn bare_release_between_year_twins_keeps_deterministic_winner() {
        // A bare release naming two year-distinguished twins must resolve the
        // same way it always has — smallest title id — so the ambiguity
        // parking downstream has a stable subject. The year-suffixed lookup
        // key must not make one twin "more specific" than the other when the
        // release itself carries no year.
        let classic = make_series_title("harbortales-1987", "HarborTales", Some(1987));
        let reboot = make_series_title("harbortales-2017", "HarborTales (2017)", Some(2017));
        for titles in [
            vec![classic.clone(), reboot.clone()],
            vec![reboot.clone(), classic.clone()],
        ] {
            let bank = build_title_context_bank(&titles);
            let result = match_release("HarborTales.S01E01.1080p.WEB-DL.AAC2.0.H.264", &bank).await;
            assert_eq!(
                result.map(|info| info.title_id).as_deref(),
                Some("harbortales-1987"),
                "bare twin release must keep the deterministic title-id tiebreak"
            );
        }

        // The year-stamped control still resolves by year, not by tiebreak.
        let bank = build_title_context_bank(&[classic, reboot]);
        let result = match_release("HarborTales.2017.S01E03.1080p.WEB-DL", &bank).await;
        assert_eq!(
            result.map(|info| info.title_id).as_deref(),
            Some("harbortales-2017"),
        );
    }

    #[tokio::test]
    async fn same_name_twins_refuse_when_one_only_adds_an_accented_alias() {
        // Two movies share a name and a year; one also carries the name with
        // marks. A release that writes the plain name must not pick the
        // other twin because the marked alias is only an equivalent.
        let edition = make_title_with_aliases(
            "ironclad-a",
            "Ironclad",
            Some(2014),
            vec!["ironclad extended", "írönclad (2014)"],
        );
        let plain = make_title_with_aliases("ironclad-b", "Ironclad", Some(2014), vec![]);
        let bank = build_title_context_bank(&[edition, plain]);
        let raw = "Ironclad.2014.Extended.BluRay.1080p.DTS-HD.MA.7.1.AVC.REMUX-GRP";
        assert!(
            match_release_to_title_context(raw, &IndexerResponseAttributes::default(), &bank)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn bracket_styled_title_matches() {
        let titles = vec![make_series_title("nagi-no-ko", "Nagi no Ko", None)];
        let bank = build_title_context_bank(&titles);
        let result = match_release("[Nagi no Ko].S02E01.1080p.WEB-DL.AAC2.0.H.264", &bank).await;
        assert!(
            result.is_some(),
            "a bracket-styled title with no title text after the brackets must match"
        );
        assert_eq!(result.unwrap().title_id, "nagi-no-ko");
    }

    #[tokio::test]
    async fn bracket_group_before_unknown_title_still_rejects() {
        let titles = vec![make_series_title("judas", "Judas", Some(2021))];
        let bank = build_title_context_bank(&titles);
        assert!(
            match_release("[Judas].Some.Other.Show.S01E01.1080p.WEB-DL", &bank)
                .await
                .is_none(),
            "a bracket group followed by another show's title text is a tag, not the subject"
        );
    }

    #[tokio::test]
    async fn stacked_alias_release_matches_via_bank() {
        let mut title = make_series_title("vale", "Silver Horizon Beyond the Vale", Some(2023));
        title.aliases = vec!["Sora no Vale".to_string()];
        let bank = build_title_context_bank(&[title]);
        let result = match_release(
            "[SubsPlease] Sora.no.Vale.Silver.Horizon.Beyond.the.Vale.-.01.[1080p].[HEVC]",
            &bank,
        )
        .await;
        assert!(
            result.is_some(),
            "a name stacking two alias forms of the same subject must anchor"
        );
        assert_eq!(result.unwrap().title_id, "vale");
    }

    #[tokio::test]
    async fn trailing_year_title_matches_with_and_without_release_year() {
        let titles = vec![make_series_title(
            "sr2049",
            "Signal Runner 2049",
            Some(2017),
        )];
        let bank = build_title_context_bank(&titles);
        for release in [
            "Signal.Runner.2049.2017.2160p.WEB-DL.DDP5.1.HDR.HEVC",
            "Signal.Runner.2049.1080p.BluRay.x264",
        ] {
            let result = match_release(release, &bank).await;
            assert!(
                result.is_some(),
                "year-suffixed title must anchor even when the boundary heuristic splits it: {release}"
            );
            assert_eq!(result.unwrap().title_id, "sr2049");
        }
    }

    #[test]
    fn parsed_release_matches_series_title_when_library_title_includes_year() {
        let title = make_title("t1", "Harbor Pals (2018)", Some(2018));
        let parsed = crate::parse_release_metadata("Harbor.Pals.S01E01.720p.WEB-DL.AV1.AAC2.0-NTb");

        assert!(parsed_release_matches_title(&parsed, &title));
    }

    #[test]
    fn parsed_release_does_not_match_unrelated_series_title() {
        let title = make_title("t1", "Harbor Pals (2018)", Some(2018));
        let parsed =
            crate::parse_release_metadata("Azure.Warden.S01E01.720p.WEB-DL.AV1.AAC2.0-NTb");

        assert!(!parsed_release_matches_title(&parsed, &title));
    }

    // ── extract_title_from_release ──────────────────────────────────

    #[test]
    fn extract_title_normalizes() {
        let parsed = crate::parse_release_metadata("The.Grey.Harbor.2008.1080p.BluRay");
        let title = extract_title_from_release(&parsed);
        assert_eq!(title, "the grey harbor");
    }

    #[test]
    fn extract_title_variants_returns_canonical_then_alternates() {
        let parsed =
            crate::parse_release_metadata("Portmere.A.K.A.Hard.Nine.1996.1080p.WEB-DL.H.264");
        let titles = extract_titles_from_release(&parsed);
        assert_eq!(
            titles,
            vec![
                "portmere aka hard nine".to_string(),
                "portmere".to_string(),
                "hard nine".to_string()
            ]
        );
    }

    /// **B2, as amended by D8.** A partial multi-episode batch is judged against
    /// the episodes it covers; a full season against the season. Both are
    /// per-member subjects at grab, so the scope choice decides *which* episodes
    /// are in play and nothing else.
    ///
    /// Routing `EpisodeSet` through the Collection scope refused every batch for
    /// a currently-airing season (`SeasonIncomplete` counts the whole season's
    /// unaired members), and in the other direction admitted a five-episode
    /// batch because episode 11 of the season was missing.
    #[test]
    fn a_partial_batch_is_scoped_to_its_own_episodes_and_a_full_season_to_the_season() {
        use crate::acquisition_coverage::ReleaseCoverage;

        let batch = ReleaseCoverage::EpisodeSet(vec!["ep-01".to_string(), "ep-05".to_string()]);
        assert_eq!(
            AppUseCase::pack_submission_scope(&batch),
            SubmissionScope::EpisodeSet {
                episode_ids: vec!["ep-01".to_string(), "ep-05".to_string()],
            },
            "a partial batch is judged against the episodes it covers, not the season"
        );

        let season = ReleaseCoverage::Collection("season-1".to_string());
        assert_eq!(
            AppUseCase::pack_submission_scope(&season),
            SubmissionScope::Collection {
                collection_id: "season-1".to_string(),
            }
        );
    }

    #[test]
    fn rss_pending_status_filters_keep_active_fallbacks_without_retiring_processing() {
        assert!(rss_pending_counts_for_oldest(PendingReleaseStatus::Waiting));
        assert!(rss_pending_counts_for_oldest(PendingReleaseStatus::Standby));
        assert!(rss_pending_counts_for_oldest(
            PendingReleaseStatus::Processing
        ));
        assert!(!rss_pending_counts_for_oldest(
            PendingReleaseStatus::NeedsReview
        ));

        assert!(rss_pending_can_be_retired(PendingReleaseStatus::Waiting));
        assert!(rss_pending_can_be_retired(PendingReleaseStatus::Standby));
        assert!(!rss_pending_can_be_retired(
            PendingReleaseStatus::Processing
        ));

        for status in [
            PendingReleaseStatus::Waiting,
            PendingReleaseStatus::Standby,
            PendingReleaseStatus::Processing,
            PendingReleaseStatus::NeedsReview,
        ] {
            assert!(rss_pending_is_active(status));
        }
        assert!(!rss_pending_is_active(PendingReleaseStatus::Grabbed));
        assert!(!rss_pending_is_active(PendingReleaseStatus::Expired));
        assert!(!rss_pending_is_active(PendingReleaseStatus::Superseded));
    }

    #[test]
    fn rss_only_expires_narrow_permanent_policy_rejections() {
        for code in [
            ReleaseAutoDecisionCode::QualityBlocked,
            ReleaseAutoDecisionCode::ProtocolDisabled,
            ReleaseAutoDecisionCode::DbBlocklisted,
            ReleaseAutoDecisionCode::CategoryMismatch,
            ReleaseAutoDecisionCode::TitleMismatch,
            ReleaseAutoDecisionCode::EpisodeMismatch,
            ReleaseAutoDecisionCode::EpisodeNotMonitored,
            ReleaseAutoDecisionCode::SubtitlesOnly,
        ] {
            assert!(rss_is_permanent_rejection(code));
        }
        for code in [
            ReleaseAutoDecisionCode::QueuedBetterOrEqual,
            ReleaseAutoDecisionCode::AlreadyActive,
            ReleaseAutoDecisionCode::PendingDelay,
            ReleaseAutoDecisionCode::MinimumAge,
            ReleaseAutoDecisionCode::ReleaseAgeUnknown,
            ReleaseAutoDecisionCode::DownloadClientUnavailable,
            ReleaseAutoDecisionCode::EpisodeAvailabilityBlocked,
        ] {
            assert!(!rss_is_permanent_rejection(code));
        }
    }

    #[test]
    fn rss_unknown_listing_identity_matches_a_hydrated_candidate() {
        let pending = PendingRelease {
            http_release: None,
            id: "pending-1".to_string(),
            wanted_item_id: "wanted-1".to_string(),
            title_id: "title-1".to_string(),
            release_title: "Example.Release.1080p".to_string(),
            release_url: None,
            source_kind: None,
            release_size_bytes: None,
            release_score: 0,
            scoring_log_json: None,
            indexer_source: Some("Example Indexer".to_string()),
            indexer_id: Some("indexer-1".to_string()),
            release_guid: None,
            added_at: "2026-08-01T00:00:00Z".to_string(),
            last_observed_at: "2026-08-01T00:00:00Z".to_string(),
            delay_until: "2026-08-02T00:00:00Z".to_string(),
            status: PendingReleaseStatus::NeedsReview,
            grabbed_at: None,
            source_password: None,
            published_at: None,
            info_hash: None,
            seed_minimums: crate::ReleaseSeedMinimums::default(),
            seeders: None,
            release_identity: "listing:indexer-1:example.release.1080p:unknown".to_string(),
            coverage_identity: "title".to_string(),
            role: PendingReleaseRole::Primary,
            last_decision_code: Some("release_age_unknown".to_string()),
            release_age_unknown: true,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        let mut hydrated = pending_release_as_rss_result(&pending);
        hydrated.published_at = Some("not-a-timestamp".to_string());
        assert_eq!(normalized_rss_published_at(&hydrated), None);
        assert_eq!(rss_release_identity(&hydrated), pending.release_identity);

        let mut unrelated_guidless = hydrated.clone();
        unrelated_guidless.title = "Different.Release.1080p".to_string();
        assert!(!rss_pending_matches_candidate(
            &pending,
            &SubmissionScope::Title,
            &unrelated_guidless,
            &SubmissionScope::Title,
            &[],
        ));

        hydrated.guid = Some("now-has-a-guid".to_string());
        hydrated.published_at = Some("2026-08-01T01:00:00Z".to_string());

        assert_ne!(
            rss_release_identity(&hydrated),
            pending.release_identity,
            "the indexer can change the stable identity once it supplies a GUID"
        );
        assert!(rss_pending_matches_candidate(
            &pending,
            &SubmissionScope::Title,
            &hydrated,
            &SubmissionScope::Title,
            &[],
        ));

        hydrated.indexer_id = Some("different-indexer".to_string());
        assert!(!rss_pending_matches_candidate(
            &pending,
            &SubmissionScope::Title,
            &hydrated,
            &SubmissionScope::Title,
            &[],
        ));
    }

    // Sonarr 465b5192, Download/Pending/PendingReleaseService.cs retains
    // the release object across delayed-grab reconstruction.
    #[test]
    fn rss_pending_round_trip_preserves_http_resolution_and_expiry() {
        let mut pending = listing_pending(None);
        pending.http_release = Some(scryer_plugin_sdk::PluginHttpRelease {
            provider: "synthetic".into(),
            item_id: "item".into(),
            page_url: "https://provider.invalid/item".into(),
            resolve: Some(scryer_plugin_sdk::PluginHttpResolve {
                action: "resolve".into(),
                ttl_seconds: Some(60),
            }),
            resources: vec![
                serde_json::from_value(serde_json::json!({
                    "transport": "direct_file", "role": "muxed",
                    "url": "https://provider.invalid/media",
                    "expires_at": "2026-01-01T00:00:00Z"
                }))
                .unwrap(),
            ],
            ..Default::default()
        });
        let mut restored = pending.clone();
        restored.http_release =
            serde_json::from_value(serde_json::to_value(&pending.http_release).unwrap()).unwrap();
        let candidate = pending_release_as_rss_result(&restored);
        assert_eq!(candidate.http.as_deref(), pending.http_release.as_ref());
        assert!(candidate.parsed_release_metadata.is_none());
        assert!(candidate.quality_profile_decision.is_none());
    }

    fn listing_pending(release_listing_json: Option<&str>) -> PendingRelease {
        PendingRelease {
            http_release: None,
            id: "pending-listing".to_string(),
            wanted_item_id: "wanted-1".to_string(),
            title_id: "title-1".to_string(),
            release_title: "Synthetic.Release.1080p.WEB-DL-GRP".to_string(),
            release_url: Some("https://example.invalid/synthetic.nzb".to_string()),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            release_size_bytes: None,
            release_score: 0,
            scoring_log_json: None,
            indexer_source: Some("Synthetic Indexer".to_string()),
            indexer_id: Some("indexer-1".to_string()),
            release_guid: Some("synthetic-guid".to_string()),
            added_at: "2026-08-01T00:00:00Z".to_string(),
            last_observed_at: "2026-08-01T00:00:00Z".to_string(),
            delay_until: "2026-08-02T00:00:00Z".to_string(),
            status: PendingReleaseStatus::Waiting,
            grabbed_at: None,
            source_password: None,
            published_at: Some("2026-07-31T00:00:00Z".to_string()),
            info_hash: None,
            seed_minimums: crate::ReleaseSeedMinimums::default(),
            seeders: None,
            release_identity: "guid:indexer-1:synthetic-guid".to_string(),
            coverage_identity: "title".to_string(),
            role: PendingReleaseRole::Primary,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: release_listing_json.map(str::to_string),
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn rss_listing_snapshot_is_captured_only_from_a_fresh_listing() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-08-03T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let frozen = r#"{"v":1,"thumbs_up":2,"captured_at":"2026-08-01T00:00:00Z"}"#;

        // A fresh listing is a new sighting: captured now, whatever row it matches.
        let with_snapshot = listing_pending(Some(frozen));
        let mut fresh = pending_release_as_rss_result(&with_snapshot);
        fresh.extra.remove("_rss_reconstructed_pending");
        fresh.extra.remove("_rss_reconstructed_pending_id");
        fresh.thumbs_up = Some(9);
        let fresh_capture = ReleaseListingSnapshot::capture_json_from_search_result(&fresh, now);
        assert_eq!(
            rss_park_listing_json(&fresh, Some(&with_snapshot), now),
            fresh_capture
        );
        assert_eq!(
            rss_grab_listing_json(&fresh, Some(&with_snapshot), now),
            fresh_capture
        );

        // A replayed row re-parks with the snapshot frozen when it was parked,
        // and grabs with the same facts stamped at the grab, as a promotion does.
        let frozen_at_grab = ReleaseListingSnapshot::json_for_pending_release(&with_snapshot, now);
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(frozen_at_grab.as_deref().unwrap()),
            Some(ReleaseListingSnapshot {
                captured_at: now,
                ..ReleaseListingSnapshot::from_json_str(frozen).unwrap()
            })
        );
        let replayed = pending_release_as_rss_result(&with_snapshot);
        assert_eq!(
            rss_park_listing_json(&replayed, Some(&with_snapshot), now).as_deref(),
            Some(frozen)
        );
        assert_eq!(
            rss_grab_listing_json(&replayed, Some(&with_snapshot), now),
            frozen_at_grab
        );

        // Once scored, a candidate grabs and parks with exactly the snapshot
        // its scoring pass attached.
        let scored_at = now - chrono::Duration::minutes(5);
        let mut scored_fresh = fresh.clone();
        scored_fresh.release_listing_json =
            Some(ReleaseListingSnapshot::for_scoring(&scored_fresh, scored_at).to_json_string());
        assert_eq!(
            rss_grab_listing_json(&scored_fresh, Some(&with_snapshot), now),
            scored_fresh.release_listing_json
        );
        assert_eq!(
            rss_park_listing_json(&scored_fresh, Some(&with_snapshot), now),
            scored_fresh.release_listing_json
        );
        let mut scored_replay = replayed.clone();
        scored_replay.release_listing_json = frozen_at_grab.clone();
        scored_replay.release_listing_json =
            Some(ReleaseListingSnapshot::for_scoring(&scored_replay, scored_at).to_json_string());
        assert_eq!(
            rss_grab_listing_json(&scored_replay, Some(&with_snapshot), now),
            scored_replay.release_listing_json
        );

        // A replayed row saved before snapshots existed: re-parking leaves the
        // column alone, and a grab falls back to a capture from the row.
        let mut legacy = listing_pending(None);
        legacy.id = "pending-legacy".to_string();
        let replayed_legacy = pending_release_as_rss_result(&legacy);
        assert_eq!(
            rss_park_listing_json(&replayed_legacy, Some(&legacy), now),
            None
        );
        assert_eq!(
            rss_grab_listing_json(&replayed_legacy, Some(&legacy), now),
            Some(
                ReleaseListingSnapshot::capture_from_pending_release(&legacy, now).to_json_string()
            )
        );

        // Never a capture of the replay's own synthetic listing.
        assert_eq!(rss_park_listing_json(&replayed, None, now), None);
        assert_eq!(rss_grab_listing_json(&replayed, None, now), None);

        // A replay that no longer matches its row by scope still finds it by
        // the id the rebuild stamped.
        let title_pending = vec![legacy.clone(), with_snapshot.clone()];
        let found = rss_replayed_pending(&replayed, None, &title_pending);
        assert_eq!(
            found.map(|pending| pending.id.as_str()),
            Some("pending-listing")
        );
        assert_eq!(rss_grab_listing_json(&replayed, found, now), frozen_at_grab);
        assert!(rss_replayed_pending(&replayed, None, &[]).is_none());
        assert_eq!(
            rss_replayed_pending(&fresh, Some(&legacy), &title_pending).map(|p| p.id.as_str()),
            Some("pending-legacy"),
            "a fresh listing keeps the row it matched"
        );
    }

    #[test]
    fn scene_numbering_read_ahead_answers_only_what_it_asked() {
        let show = crate::reference_bundle::SceneNumberingShow {
            tvdb_id: 900001,
            follows_tvdb: false,
            names: Vec::new(),
            ranges: Vec::new(),
        };
        let read_ahead = SceneNumberingReadAhead {
            asked: HashSet::from([900001, 900002]),
            shows: HashMap::from([(900001, show.clone())]),
        };
        // Asked and held: the show.
        assert_eq!(read_ahead.get(900001), Some(Some(show)));
        // Asked and absent from the bundle: no show, and no read of its own.
        assert_eq!(read_ahead.get(900002), Some(None));
        // Never asked (a title whose ids changed during the pass): the title
        // reads its own.
        assert_eq!(read_ahead.get(900003), None);
    }

    #[test]
    fn proc_status_kib_reads_resident_fields() {
        let status = "Name:\tscryer\nVmHWM:\t  812344 kB\nVmRSS:\t  402112 kB\nThreads:\t42\n";
        assert_eq!(proc_status_kib(status, "VmRSS:"), Some(402_112));
        assert_eq!(proc_status_kib(status, "VmHWM:"), Some(812_344));
        assert_eq!(proc_status_kib(status, "VmSwap:"), None);
        assert_eq!(proc_status_kib("VmRSS:\tlots kB\n", "VmRSS:"), None);
    }
}
