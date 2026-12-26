//! In-memory interactive release-search jobs (hotfix 0.17.1).
//!
//! The searches themselves live in an owner-scoped in-memory registry with
//! TTL eviction, not in the job-run store: they are concurrent, per user, and
//! carry heavy result payloads. Results stream into the snapshot as each
//! indexer completes so one slow or broken indexer no longer blanks or delays
//! the whole interactive search. Each search is also recorded as a job run
//! beside it (see `job_run`), which never holds the search up.

use super::*;

mod job_run;
pub(crate) mod memory;
mod raw;
pub(crate) mod scope_filter;
mod scoped;
pub(crate) use raw::RawSearchSource;
pub use raw::{
    RAW_SEARCH_PAGE_SIZE, RawSearchOutputLease, RawSearchPage, RawSearchRow,
    RawSearchSourceProgress,
};

use super::release_search::{
    QualityProfileLookup, compare_release_search_results, dedupe_cross_indexer_release_results,
    incomplete_indexer_reason,
};
use crate::acquisition::submission::{GrabTrigger, record_direct_grab_outcome};
use crate::acquisition_release_search::ResolvedReleaseSearchSubject;
use crate::domain_events::{new_global_domain_event, title_context_snapshot};
use crate::quality::release_listing::ReleaseListingSnapshot;
use scryer_domain::{DomainEventPayload, ReleaseGrabbedEventData};
use scryer_logging::{ActorContext, LogContext, ResourceContext, WorkflowContext, context_span};
use std::sync::Arc;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;
use tracing::{Instrument, debug, info};

/// Overall deadline for a job; stragglers past this are marked failed.
const INTERACTIVE_RELEASE_SEARCH_DEADLINE: std::time::Duration =
    scryer_outbound_http::INDEXER_HTTP_TIMEOUT;
/// Terminal jobs are evicted this long after completion.
const COMPLETED_JOB_TTL_MINUTES: i64 = 5;
/// Defensive cap: running jobs older than this are cancelled and evicted.
const RUNNING_JOB_TTL_MINUTES: i64 = 10;
/// Per-actor cap on concurrently running jobs.
pub(crate) const MAX_RUNNING_JOBS_PER_ACTOR: usize = 8;
/// Releases one browser download may bundle. Each one is a separate
/// upstream fetch, so the cap bounds how long a single request can hold.
const MAX_INTERACTIVE_SEARCH_ARTIFACT_DOWNLOADS: usize = 50;
/// Page size each indexer is asked for by a raw text search, and its ceiling.
const RAW_QUERY_DEFAULT_PAGE_SIZE: i32 = 100;
const RAW_QUERY_MAX_PAGE_SIZE: i32 = 500;
/// Results a title search lists when the request names no limit, and the cap.
const TITLE_DEFAULT_RESULT_LIMIT: i32 = 50;
const TITLE_MAX_RESULT_LIMIT: i32 = 200;
/// Total retained payload before archive construction (individual fetches are also capped).
const MAX_INTERACTIVE_SEARCH_ARTIFACT_BYTES: usize = 64 * 1024 * 1024;
/// Room for the extension and a dedupe suffix inside every filesystem's limit.
const ARTIFACT_FILE_NAME_STEM_MAX_BYTES: usize = 180;

/// One release the browser asked for, addressed by the job that produced it.
/// "Retry failed" merges a second job's rows into the same table, so one
/// selection can span several jobs and still has to come back as one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractiveSearchArtifactTarget {
    pub search_id: String,
    pub download_url: String,
}

/// One file for the browser: a release's own artifact, or the `tar.gz` holding
/// several of them.
pub struct InteractiveSearchArtifactBundle {
    pub file_name: String,
    pub content_type: String,
    pub bytes: crate::ArtifactBytes,
}

/// Summarises the payload rather than dumping it: a bundle carries megabytes.
impl std::fmt::Debug for InteractiveSearchArtifactBundle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("InteractiveSearchArtifactBundle")
            .field("file_name", &self.file_name)
            .field("content_type", &self.content_type)
            .field("bytes", &self.bytes.len())
            .finish()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InteractiveReleaseSearchState {
    Running,
    Completed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InteractiveReleaseSearchIndexerStatus {
    Pending,
    Searching,
    Completed,
    Failed,
    Skipped,
}

/// Per-indexer progress inside an interactive release-search job.
#[derive(Clone, Debug)]
pub struct InteractiveReleaseSearchIndexerView {
    pub indexer_id: String,
    pub name: String,
    /// Routing priority for this indexer, `0` when routing states none.
    pub priority: i64,
    pub status: InteractiveReleaseSearchIndexerStatus,
    /// The indexer's result count. A title search counts its own batch, before
    /// cross-indexer dedup; a query search counts what it contributed to the
    /// listing, after exact duplicates are removed.
    pub result_count: usize,
    /// Wall time of this indexer's own call, once it has answered.
    pub elapsed_ms: Option<i64>,
    pub failure_reason: Option<String>,
    /// Stable code beside `failure_reason` for a failure the operator must
    /// act on, such as an indexer whose plugin client could not be built.
    pub failure_reason_code: Option<&'static str>,
    pub caps: Option<crate::IndexerCapsDiagnostic>,
    /// The indexer asked Scryer to slow down rather than failing. It is a
    /// cooldown that lifts on its own, so the UI reads it as "cooling down"
    /// instead of an error.
    pub rate_limited: bool,
    /// Why a `Skipped` indexer was not asked. `failure_reason` carries the
    /// same reason as plain text.
    pub skip_reason: Option<InteractiveIndexerSkipReason>,
    /// When a skip that lifts on its own ends, if known.
    pub skipped_until: Option<DateTime<Utc>>,
    /// How long until the indexer can be asked again, when its answer said:
    /// the next slot of its query budget, or a rate limit's retry delay.
    pub retry_after: Option<std::time::Duration>,
    /// Releases this indexer returned that a title search removed because no
    /// enabled download client accepts their source kind, by reason code.
    /// They are not part of `result_count`.
    pub unroutable_results: super::release_search::UnroutableReleaseCounts,
}

/// Why an interactive search did not ask an indexer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InteractiveIndexerSkipReason {
    /// The indexer is switched off.
    IndexerDisabled,
    /// The indexer's own configuration disables it for a while.
    TemporarilyDisabled,
    /// The indexer is in a backoff after recent failures.
    BackedOff,
    /// The indexer takes no text query.
    NoTextSearch,
    /// A local monthly limit on the indexer refused the search, or its usage
    /// could not be checked. `code` is the stable reason of the refusal.
    MonthlyLimit {
        code: crate::IndexerUsageLimitReason,
    },
    /// The indexer's next query-budget slot lay beyond the longest wait an
    /// interactive search allows, so nothing was sent to it.
    QueryBudget,
}

impl InteractiveIndexerSkipReason {
    /// The stable code beside the reason, when the reason carries one.
    pub fn code(self) -> Option<&'static str> {
        match self {
            Self::MonthlyLimit { code } => Some(code.code()),
            Self::QueryBudget => Some(crate::IndexerQueryBudgetReason::NotSearched.code()),
            _ => None,
        }
    }

    /// Whether the skip is a wait that lifts on its own rather than an
    /// operator setting or a failure.
    fn is_rate_limit(self) -> bool {
        matches!(self, Self::QueryBudget)
    }

    /// Plain-text form of the reason, for logs and API clients that do not
    /// read the structured reason.
    fn describe(self, until: Option<DateTime<Utc>>) -> String {
        match self {
            Self::IndexerDisabled => "indexer is disabled".to_string(),
            Self::TemporarilyDisabled => "temporarily disabled".to_string(),
            Self::BackedOff => match until {
                Some(until) => format!("in backoff until {}", until.to_rfc3339()),
                None => "in backoff after recent failures".to_string(),
            },
            Self::NoTextSearch => "does not support text search".to_string(),
            Self::MonthlyLimit { .. } => "not asked because of a local monthly limit".to_string(),
            Self::QueryBudget => match until {
                Some(until) => format!(
                    "not asked: over its query budget until {}",
                    until.to_rfc3339()
                ),
                None => "not asked: over its query budget".to_string(),
            },
        }
    }

    /// The skip a raw search outcome reports, if the indexer was never asked.
    fn from_outcome(
        outcome: crate::IndexerSearchOutcome,
        now: DateTime<Utc>,
    ) -> Option<IndexerSkip> {
        match outcome {
            crate::IndexerSearchOutcome::Unsupported => Some((Self::NoTextSearch, None)),
            crate::IndexerSearchOutcome::BackedOff { until } => Some((Self::BackedOff, until)),
            crate::IndexerSearchOutcome::LocalLimit { reason } => {
                Some((Self::MonthlyLimit { code: reason }, None))
            }
            crate::IndexerSearchOutcome::Partial {
                reason: Some(crate::IndexerSearchIncompleteReason::QueryBudgetExhausted),
                retry_after,
                ..
            } => Some((
                Self::QueryBudget,
                retry_after.and_then(|delay| until_after(now, delay)),
            )),
            _ => None,
        }
    }
}

/// The instant `delay` after `now`, when it can be represented.
fn until_after(now: DateTime<Utc>, delay: std::time::Duration) -> Option<DateTime<Utc>> {
    chrono::Duration::from_std(delay)
        .ok()
        .and_then(|delay| now.checked_add_signed(delay))
}

/// A skip reported for one indexer: the reason and when it lifts, if known.
type IndexerSkip = (InteractiveIndexerSkipReason, Option<DateTime<Utc>>);

/// Drops exact duplicates: a release whose download URL was already listed,
/// or whose GUID the same indexer already listed. The first copy stays.
/// GUIDs are only compared within an indexer, since two indexers may number
/// their releases alike.
fn dedupe_exact_duplicate_releases(results: Vec<IndexerSearchResult>) -> Vec<IndexerSearchResult> {
    let mut seen_urls = HashSet::new();
    let mut seen_guids = HashSet::new();
    results
        .into_iter()
        .filter(|result| {
            let url = result
                .download_url
                .as_deref()
                .map(str::trim)
                .filter(|url| !url.is_empty());
            let guid = result
                .guid
                .as_deref()
                .map(str::trim)
                .filter(|guid| !guid.is_empty())
                .map(|guid| {
                    (
                        result.indexer_id.clone().unwrap_or_default(),
                        guid.to_string(),
                    )
                });
            let url_duplicate = url.is_some_and(|url| seen_urls.contains(url));
            let guid_duplicate = guid.as_ref().is_some_and(|key| seen_guids.contains(key));
            if url_duplicate || guid_duplicate {
                return false;
            }
            if let Some(url) = url {
                seen_urls.insert(url.to_string());
            }
            if let Some(key) = guid {
                seen_guids.insert(key);
            }
            true
        })
        .collect()
}

/// A listing's publish time, if it parses.
fn published_instant(result: &IndexerSearchResult) -> Option<DateTime<Utc>> {
    scryer_domain::publish_time::parse_publish_time(result.published_at.as_deref()?)
}

/// Newest listing first; undated listings last. Ties go by indexer name,
/// then title, so the order does not depend on which indexer answered first.
fn compare_newest_first(
    left: &IndexerSearchResult,
    right: &IndexerSearchResult,
) -> std::cmp::Ordering {
    let left_at = published_instant(left);
    let right_at = published_instant(right);
    right_at
        .is_some()
        .cmp(&left_at.is_some())
        .then_with(|| right_at.cmp(&left_at))
        .then_with(|| left.source.cmp(&right.source))
        .then_with(|| left.title.cmp(&right.title))
}

/// Point-in-time snapshot of an interactive release-search job. `results` is
/// the merge of every completed indexer batch, scored for the main quality
/// profile; `profile_results` holds the same answers scored for each added
/// quality profile the title has switched on.
#[derive(Clone, Debug)]
pub struct InteractiveReleaseSearchSnapshot {
    pub id: String,
    pub state: InteractiveReleaseSearchState,
    pub results: Vec<IndexerSearchResult>,
    /// One entry per enabled added quality profile of a title search, in the
    /// library's order; empty for a query search or a main-only title.
    pub profile_results: Vec<InteractiveProfileResults>,
    /// The main quality profile's name, when a title search also scores
    /// added profiles and the name could be read.
    pub main_profile_name: Option<String>,
    /// Raw pages share their original payload and its reservation. The legacy
    /// vector remains the scored title-search representation only.
    pub raw_page: Option<Arc<RawSearchPage>>,
    pub raw_failure_reason: Option<&'static str>,
    pub indexers: Vec<InteractiveReleaseSearchIndexerView>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    /// How many results the payload lists: a title search's capped limit, or
    /// `None` for a raw query, whose limit is the per-indexer page size.
    pub limit: Option<i32>,
}

/// A title search's merged results scored for one added quality profile.
#[derive(Clone, Debug)]
pub struct InteractiveProfileResults {
    pub profile_slot: scryer_domain::ProfileSlot,
    /// The quality profile's name, when it could be read.
    pub quality_profile_name: Option<String>,
    pub results: Vec<IndexerSearchResult>,
}

impl InteractiveReleaseSearchSnapshot {
    /// The results scored for `profile_slot`: `results` for the main one,
    /// else that added profile's list. `None` when the search did not score
    /// that profile.
    pub fn results_for_profile(
        &self,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> Option<&[IndexerSearchResult]> {
        if profile_slot.is_main() {
            return Some(&self.results);
        }
        self.profile_results
            .iter()
            .find(|profile| &profile.profile_slot == profile_slot)
            .map(|profile| profile.results.as_slice())
    }

    pub fn result_iter(&self) -> impl Iterator<Item = &IndexerSearchResult> {
        self.results.iter().chain(
            self.raw_page
                .iter()
                .flat_map(|page| page.rows.iter().map(RawSearchRow::result)),
        )
    }

    pub fn raw_continuation(&self) -> Option<String> {
        use base64::Engine;
        let page = self.raw_page.as_ref().filter(|page| !page.terminal)?;
        let next = page.offset.checked_add(page.rows.len())?;
        Some(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(format!("{}:{next}", self.id)))
    }
}

/// Start request — mirrors `SearchReleasesInput` field-for-field. Exactly one
/// of `title_id` (a catalog title) and `query` (an operator's raw text) names
/// the subject; the query fields are ignored by a title search and vice versa.
#[derive(Clone, Debug, Default)]
pub struct InteractiveReleaseSearchRequest {
    pub title_id: Option<String>,
    pub series_movie_link_id: Option<String>,
    pub season: Option<String>,
    pub episode: Option<String>,
    /// A title search's result limit, or a raw query's per-indexer page size.
    pub limit: Option<i32>,
    /// Displayed raw-search page size; independent of the source page hint.
    pub aggregate_page_size: Option<i32>,
    /// Raw operator query; required (and only meaningful) without a title.
    pub query: Option<String>,
    /// Restricts the fan-out to these indexer config ids (both subjects).
    pub indexer_ids: Option<Vec<String>>,
    /// Newznab categories a query subject sends; none when omitted.
    pub categories: Option<Vec<String>>,
}

/// What an unlinked grab reports back: the download the client accepted,
/// the client that took it and the release name Activity will show.
#[derive(Clone, Debug)]
pub struct QueueUnlinkedReleaseOutcome {
    /// The download client's own item id — the key Activity and the
    /// tracked-download poller surface this download under.
    pub download_id: String,
    pub client_name: String,
    /// Release name exactly as the indexer announced it.
    pub source_title: String,
}

/// Search ownership is independent of user authentication. Indexer clients
/// carry their own key and grant generations and never impersonate a user.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SearchPrincipal {
    User {
        user_id: String,
    },
    IndexerClient {
        client_id: String,
        key_generation: u64,
        grants_generation: String,
    },
}

impl SearchPrincipal {
    fn is_user(&self, id: &str) -> bool {
        matches!(self, Self::User { user_id } if user_id == id)
    }
}

pub(crate) struct InteractiveReleaseSearchJobEntry {
    pub(crate) snapshot: InteractiveReleaseSearchSnapshot,
    pub(crate) principal: SearchPrincipal,
    pub(crate) scope_key: String,
    pub(crate) cancel: CancellationToken,
    pub(crate) raw: Option<Arc<raw::RawSearchGeneration>>,
    raw_page_request: u64,
    raw_starts_at_zero: bool,
    _raw_registry_charge: Option<memory::MemoryCharge>,
}

type InteractiveReleaseSearchRegistry =
    tokio::sync::Mutex<HashMap<String, InteractiveReleaseSearchJobEntry>>;

/// Evict stale registry entries: terminal jobs past their TTL, plus (defensive)
/// running jobs older than the running TTL, whose tokens are cancelled first.
fn evict_stale_entries(
    entries: &mut HashMap<String, InteractiveReleaseSearchJobEntry>,
    now: DateTime<Utc>,
) {
    let previous_len = entries.len();
    entries.retain(|_, entry| match (&entry.raw, entry.snapshot.state) {
        (Some(raw), _) => {
            if raw.idle_expired(tokio::time::Instant::now()) {
                // Source tasks retain the generation while awaiting admission.
                // Removing lookup ownership alone does not release their work.
                entry.cancel.cancel();
                false
            } else {
                true
            }
        }
        (None, InteractiveReleaseSearchState::Running) => {
            if now - entry.snapshot.started_at > Duration::minutes(RUNNING_JOB_TTL_MINUTES) {
                entry.cancel.cancel();
                false
            } else {
                true
            }
        }
        _ => entry.snapshot.completed_at.is_some_and(|completed| {
            now - completed <= Duration::minutes(COMPLETED_JOB_TTL_MINUTES)
        }),
    });
    if entries.len() != previous_len {
        entries.shrink_to_fit();
    }
}

/// Replace key: starting a search cancels the actor's running job for the same
/// subject. A query subject is the same subject when the text and the
/// restricted indexer set both match.
fn interactive_release_search_scope_key(request: &InteractiveReleaseSearchRequest) -> String {
    let mut indexer_ids = request.indexer_ids.clone().unwrap_or_default();
    indexer_ids.sort();
    indexer_ids.dedup();
    match request.query.as_deref() {
        Some(query) => format!("q|{}|{}", query.trim(), indexer_ids.join(",")),
        None => format!(
            "{}|{}|{}|{}",
            request.title_id.as_deref().unwrap_or("-"),
            request.series_movie_link_id.as_deref().unwrap_or("-"),
            request.season.as_deref().unwrap_or("-"),
            request.episode.as_deref().unwrap_or("-"),
        ),
    }
}

/// The two subjects one job can search for. Everything downstream of the
/// per-indexer call — merge, dedupe, status, registry, TTLs, cancel, poll — is
/// shared; only the call itself branches.
enum InteractiveReleaseSearchSubject {
    /// A catalog title: the existing scored, token-attaching path.
    Title {
        /// For series-movie searches this is the synthesized movie search title.
        /// Boxed: a `Title` dwarfs the query variant, and the subject is moved
        /// into the job context once and then only borrowed.
        title_for_search: Box<Title>,
        subject: Box<ResolvedReleaseSearchSubject>,
        preserve_subject_scope: bool,
        /// The title's quality profiles, main first. Each indexer answer is
        /// scored for the main profile and then for each enabled added one,
        /// without asking again.
        title_profiles: Vec<crate::TitleQualityProfileView>,
    },
    /// An operator's raw query (Prowlarr's manual search): sent verbatim with
    /// the operator's categories, never judged against a title or profile.
    Query {
        query: String,
        categories: Vec<String>,
        page_size: u32,
    },
}

/// What one indexer's task hands back to the job.
struct IndexerBatch {
    /// Scored for the main quality profile (or the raw listing of a query).
    results: Vec<IndexerSearchResult>,
    /// The same answer scored for each added quality profile.
    profile_results: Vec<(scryer_domain::ProfileSlot, Vec<IndexerSearchResult>)>,
    failure_reason: Option<super::release_search::IncompleteIndexerReason>,
    skip: Option<(InteractiveIndexerSkipReason, Option<DateTime<Utc>>)>,
    unroutable: super::release_search::UnroutableReleaseCounts,
}

/// Everything the spawned runner needs, resolved once at start.
struct InteractiveReleaseSearchJobContext {
    job_id: String,
    actor: User,
    subject: InteractiveReleaseSearchSubject,
    /// Indexer config ids to fan out to (skipped ones excluded).
    dispatch: Vec<String>,
    indexer_priority_by_name: HashMap<String, i64>,
    preferred_source_kind: String,
    cancel: CancellationToken,
}

impl AppUseCase {
    pub async fn start_interactive_release_search(
        &self,
        actor: &User,
        request: InteractiveReleaseSearchRequest,
    ) -> AppResult<InteractiveReleaseSearchSnapshot> {
        // Resolve the subject once per job, not once per indexer, together with
        // the routing plan its cross-indexer dedup metadata is derived from.
        // Best-effort routing: an unresolved plan degrades to an empty priority
        // map, never a failed job.
        let (subject, indexer_routing) = match (
            request.title_id.as_deref(),
            request.query.as_deref().map(str::trim),
        ) {
            (Some(title_id), None) => {
                validate_interactive_search_subject_shape(
                    request.series_movie_link_id.as_deref(),
                    request.season.as_deref(),
                    request.episode.as_deref(),
                )?;
                let title = self
                    .services
                    .catalog
                    .titles
                    .get_by_id(title_id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::error_reasons::catalog::TITLE_NOT_FOUND,
                            format!("title {title_id}"),
                        )
                    })?;
                self.require_library_permission(
                    actor,
                    &title.library_id,
                    scryer_domain::LibraryPermission::ManageTitles,
                )
                .await?;
                let (title_for_search, subject, preserve_subject_scope) = self
                    .resolve_interactive_search_title_subject(
                        &title,
                        request.series_movie_link_id.as_deref(),
                        request.season.as_deref(),
                        request.episode.as_deref(),
                    )
                    .await?;
                let title_profiles = self
                    .title_quality_profiles(actor, std::slice::from_ref(&title.id))
                    .await?
                    .remove(&title.id)
                    .unwrap_or_default();

                let lookup = QualityProfileLookup {
                    title_quality_profile_id: subject.title_quality_profile_id.as_deref(),
                    library_id: Some(title_for_search.library_id.as_str()),
                    imdb_id: subject.imdb_id.as_deref(),
                    tvdb_id: subject.tvdb_id.as_deref(),
                    category_hint: Some(subject.owner_facet.as_str()),
                };
                let scope_id = self.quality_profile_scope_id(lookup);
                let indexer_routing = self
                    .resolve_indexer_routing(
                        Some(title_for_search.library_id.as_str()),
                        scope_id.as_deref(),
                    )
                    .await;
                (
                    InteractiveReleaseSearchSubject::Title {
                        title_for_search: Box::new(title_for_search),
                        subject: Box::new(subject),
                        preserve_subject_scope,
                        title_profiles,
                    },
                    indexer_routing,
                )
            }
            (None, Some(query)) if !query.is_empty() => {
                // The Indexers page's own gate: a title-less search
                // reaches every configured indexer regardless of library.
                self.require_app_permission(
                    actor,
                    scryer_domain::AppPermission::ManageSystemSettings,
                )
                .await?;
                let categories = request
                    .categories
                    .iter()
                    .flatten()
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .collect();
                let page_size = request
                    .limit
                    .unwrap_or(RAW_QUERY_DEFAULT_PAGE_SIZE)
                    .clamp(1, RAW_QUERY_MAX_PAGE_SIZE) as u32;
                (
                    InteractiveReleaseSearchSubject::Query {
                        query: query.to_string(),
                        categories,
                        page_size,
                    },
                    None,
                )
            }
            (None, Some(_)) => {
                return Err(AppError::validation_refused(
                    crate::error_reasons::catalog::SEARCH_QUERY_REQUIRED,
                    "search query is required".to_string(),
                ));
            }
            _ => {
                return Err(AppError::validation_refused(
                    crate::error_reasons::catalog::PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY,
                    "provide exactly one of title id or query".to_string(),
                ));
            }
        };

        let indexer_priority_by_name = self
            .build_indexer_priority_by_name(indexer_routing.as_ref())
            .await;
        let preferred_source_kind = self.download_source_capabilities().await.preferred;

        let configs = self
            .services
            .integrations
            .indexer_configs
            .list(None)
            .await?;
        if let Some(requested) = request.indexer_ids.as_deref().filter(|ids| !ids.is_empty()) {
            let known = configs
                .iter()
                .map(|config| config.id.as_str())
                .collect::<HashSet<_>>();
            if let Some(unknown) = requested.iter().find(|id| !known.contains(id.as_str())) {
                return Err(AppError::validation_refused(
                    crate::error_reasons::catalog::INDEXER_UNKNOWN,
                    format!("unknown indexer {unknown}"),
                ));
            }
        }

        // Dispatch enabled configs within the requested set; a title search
        // also needs the interactive-search flag. Explicitly selected
        // disabled configs and config cooldowns remain visible as Skipped;
        // routing-disabled indexers are omitted. Backoff is reported by the
        // search client.
        let is_query = matches!(subject, InteractiveReleaseSearchSubject::Query { .. });
        let (profile_results, main_profile_name) = match &subject {
            InteractiveReleaseSearchSubject::Title { title_profiles, .. } => {
                let added = title_profiles
                    .iter()
                    .filter(|profile| !profile.profile_slot.is_main() && profile.enabled)
                    .map(|profile| InteractiveProfileResults {
                        profile_slot: profile.profile_slot.clone(),
                        quality_profile_name: profile.quality_profile_name.clone(),
                        results: Vec::new(),
                    })
                    .collect::<Vec<_>>();
                let main_name = (!added.is_empty())
                    .then(|| {
                        title_profiles
                            .iter()
                            .find(|profile| profile.profile_slot.is_main())
                            .and_then(|profile| profile.quality_profile_name.clone())
                    })
                    .flatten();
                (added, main_name)
            }
            InteractiveReleaseSearchSubject::Query { .. } => (Vec::new(), None),
        };
        let now = self.runtime.environment.now();
        let mut indexer_views = Vec::new();
        let mut dispatch = Vec::new();
        let mut raw_sources = Vec::new();
        let requested_indexers = request
            .indexer_ids
            .as_ref()
            .filter(|ids| !ids.is_empty())
            .map(|ids| ids.iter().cloned().collect::<HashSet<String>>());
        for config in configs {
            let skip = if !config.is_enabled {
                Some((InteractiveIndexerSkipReason::IndexerDisabled, None))
            } else if !is_query && !config.enable_interactive_search {
                continue;
            } else {
                config
                    .disabled_until
                    .filter(|until| *until > now)
                    .map(|until| {
                        (
                            InteractiveIndexerSkipReason::TemporarilyDisabled,
                            Some(until),
                        )
                    })
            };
            // A routing-disabled indexer and one the request did not name are
            // both ineligible; the shared contract decides, so this stays in
            // step with the search client's own dispatch rule. A disabled
            // indexer shows only when the operator named it.
            let eligible = if config.is_enabled {
                crate::contracts::indexer_search_eligibility(
                    indexer_routing.as_ref(),
                    requested_indexers.as_ref(),
                    &config.id,
                ) == crate::contracts::IndexerSearchEligibility::Eligible
            } else {
                requested_indexers
                    .as_ref()
                    .is_some_and(|ids| ids.contains(&config.id))
            };
            if !eligible {
                continue;
            }
            if skip.is_none() {
                dispatch.push(config.id.clone());
                if let InteractiveReleaseSearchSubject::Query {
                    query,
                    categories,
                    page_size,
                } = &subject
                {
                    let paged = self
                        .services
                        .integrations
                        .plugin_provider
                        .available()
                        .is_some_and(|provider| {
                            provider
                                .capabilities_for_provider(&config.provider_type)
                                .limits
                                .is_some_and(|limits| limits.paged_search)
                        });
                    raw_sources.push(raw::RawSearchSource {
                        id: config.id.clone(),
                        paged,
                        result_scope: Default::default(),
                        request: crate::RawTextSearchRequest {
                            query: query.clone(),
                            categories: categories.clone(),
                            limit: Some(*page_size),
                            ..Default::default()
                        },
                    });
                }
            }
            indexer_views.push(InteractiveReleaseSearchIndexerView {
                priority: indexer_priority_by_name
                    .get(config.name.as_str())
                    .copied()
                    .unwrap_or(0),
                indexer_id: config.id,
                name: config.name,
                status: if skip.is_some() {
                    InteractiveReleaseSearchIndexerStatus::Skipped
                } else {
                    InteractiveReleaseSearchIndexerStatus::Pending
                },
                result_count: 0,
                elapsed_ms: None,
                failure_reason: skip.map(|(reason, _)| reason.describe(None)),
                failure_reason_code: skip.and_then(|(reason, _)| reason.code()),
                caps: None,
                rate_limited: false,
                skip_reason: skip.map(|(reason, _)| reason),
                skipped_until: skip.and_then(|(_, until)| until),
                retry_after: None,
                unroutable_results: Default::default(),
            });
        }

        let job_id = Id::new().0;
        let scope_key = interactive_release_search_scope_key(&request);
        let cancel = self.restore_coordinator().shutdown_workers.child_token();
        let raw = if is_query {
            Some(
                raw::RawSearchGeneration::new(
                    raw_sources,
                    self.services.integrations.indexer_client.clone(),
                    self.runtime.acquisition.raw_search_budget.clone(),
                    cancel.clone(),
                    Some(Arc::downgrade(
                        &self.runtime.acquisition.interactive_release_searches,
                    )),
                    self.restore_coordinator().clone(),
                )
                .await?,
            )
        } else {
            None
        };
        let snapshot = InteractiveReleaseSearchSnapshot {
            id: job_id.clone(),
            state: InteractiveReleaseSearchState::Running,
            results: Vec::new(),
            profile_results,
            main_profile_name,
            raw_page: None,
            raw_failure_reason: None,
            indexers: indexer_views,
            started_at: now,
            completed_at: None,
            limit: (!is_query).then(|| {
                request
                    .limit
                    .unwrap_or(TITLE_DEFAULT_RESULT_LIMIT)
                    .clamp(1, TITLE_MAX_RESULT_LIMIT)
            }),
        };

        let raw_registry_charge = if is_query {
            let bytes = std::mem::size_of::<InteractiveReleaseSearchJobEntry>()
                + 1024
                + job_id.capacity() * 3
                + actor.id.len()
                + scope_key.capacity()
                + snapshot.indexers.capacity()
                    * (std::mem::size_of::<InteractiveReleaseSearchIndexerView>() + 1024)
                + snapshot
                    .indexers
                    .iter()
                    .map(|view| {
                        view.indexer_id.capacity()
                            + view.name.capacity()
                            + view
                                .failure_reason
                                .as_ref()
                                .map_or_default(String::capacity)
                    })
                    .sum::<usize>();
            Some(
                raw::RawSearchGeneration::reserve_reclaiming(
                    &self.runtime.acquisition.raw_search_budget,
                    bytes,
                    Some(&Arc::downgrade(
                        &self.runtime.acquisition.interactive_release_searches,
                    )),
                )
                .await
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::error_reasons::raw_search::RETAINED_STATE_FULL,
                        "Raw search retained-state capacity is full; retry the search",
                    )
                })?,
            )
        } else {
            None
        };

        {
            let mut registry = self
                .runtime
                .acquisition
                .interactive_release_searches
                .lock()
                .await;
            evict_stale_entries(&mut registry, now);
            // Replace semantics: a running job for the same actor+scope is
            // cancelled before the new one is inserted.
            for entry in registry.values_mut() {
                if entry.snapshot.state == InteractiveReleaseSearchState::Running
                    && entry.principal.is_user(&actor.id)
                    && entry.scope_key == scope_key
                {
                    entry.cancel.cancel();
                    entry.snapshot.state = InteractiveReleaseSearchState::Cancelled;
                    entry.snapshot.completed_at = Some(now);
                }
            }
            let running_for_actor = registry
                .values()
                .filter(|entry| {
                    entry.principal.is_user(&actor.id)
                        && entry.snapshot.state == InteractiveReleaseSearchState::Running
                })
                .count();
            if running_for_actor >= MAX_RUNNING_JOBS_PER_ACTOR {
                return Err(AppError::validation_refused(
                    crate::error_reasons::catalog::TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES,
                    "too many concurrent interactive searches".to_string(),
                ));
            }
            registry.insert(
                job_id.clone(),
                InteractiveReleaseSearchJobEntry {
                    snapshot: snapshot.clone(),
                    principal: SearchPrincipal::User {
                        user_id: actor.id.clone(),
                    },
                    scope_key,
                    cancel: cancel.clone(),
                    raw: raw.clone(),
                    raw_page_request: 0,
                    raw_starts_at_zero: true,
                    _raw_registry_charge: raw_registry_charge,
                },
            );
        }

        // The run is recorded on its own task; the search never waits on it.
        let (search_ended, search_ended_rx) = tokio::sync::oneshot::channel::<()>();
        self.record_interactive_search_run(job_run::InteractiveSearchRunStart {
            search_id: job_id.clone(),
            owner_user_id: actor.id.clone(),
            title_id: request.title_id.clone(),
            search_ended: search_ended_rx,
        });

        if let Some(raw) = raw {
            let page_size = request.aggregate_page_size.unwrap_or(100).clamp(1, 100) as usize;
            let app = self.clone();
            // The entry stays Running, and so counts toward the actor's cap
            // and replace key, until this page task writes its outcome.
            self.restore_coordinator().spawn_task(async move {
                app.run_raw_search_page(job_id, raw, 0, page_size, 0).await;
                let _ = search_ended.send(());
            });
            return Ok(snapshot);
        }

        let context = InteractiveReleaseSearchJobContext {
            job_id,
            actor: actor.clone(),
            subject,
            dispatch,
            indexer_priority_by_name,
            preferred_source_kind,
            cancel,
        };
        // A query subject has no title to name in the log context.
        let (title_id, logged_query, category) = match &context.subject {
            InteractiveReleaseSearchSubject::Title {
                title_for_search,
                subject,
                ..
            } => (
                Some(title_for_search.id.clone()),
                subject.queries.first().map_or_default(String::as_str),
                subject.category.as_str(),
            ),
            InteractiveReleaseSearchSubject::Query { query, .. } => (None, query.as_str(), "raw"),
        };
        let log_span = context_span(
            LogContext::workflow(WorkflowContext {
                kind: "interactive_release_search".to_owned(),
                id: context.job_id.clone(),
            })
            .with_actor(ActorContext {
                kind: if context.actor.is_system_execution_actor() {
                    "system".to_owned()
                } else {
                    "user".to_owned()
                },
                id: Some(context.actor.id.clone()),
                display_name: Some(context.actor.username.clone()),
                source: None,
            })
            .with_resource(ResourceContext {
                title_id: title_id.clone(),
                job_id: Some(context.job_id.clone()),
                ..ResourceContext::default()
            }),
        );
        log_span.in_scope(|| {
            info!(
                actor = context.actor.id.as_str(),
                title_id = title_id.as_deref().unwrap_or(""),
                job_id = context.job_id.as_str(),
                query = logged_query,
                category = category,
                indexers = context.dispatch.len(),
                "starting interactive release search"
            );
            debug!(
                job_id = context.job_id.as_str(),
                search_text = logged_query,
                "starting interactive release search"
            );
        });
        let app = self.clone();
        self.restore_coordinator().spawn_task(
            async move {
                app.run_interactive_release_search_job(context).await;
                let _ = search_ended.send(());
            }
            .instrument(log_span),
        );

        Ok(snapshot)
    }

    async fn run_raw_search_page(
        &self,
        id: String,
        generation: Arc<raw::RawSearchGeneration>,
        offset: usize,
        limit: usize,
        page_request: u64,
    ) {
        let response = generation.page_or_rebuild(offset, limit).await;
        let active_generation = response
            .as_ref()
            .map(|(rebuilt, _)| rebuilt)
            .unwrap_or(&generation);
        let progress = active_generation.source_progress().await;
        let mut registry = self
            .runtime
            .acquisition
            .interactive_release_searches
            .lock()
            .await;
        let Some(entry) = registry.get_mut(&id) else {
            return;
        };
        // A cancelled or replaced job keeps its terminal state, and a page
        // superseded by a later continuation leaves the job to that page.
        if entry.cancel.is_cancelled()
            || entry.raw_page_request != page_request
            || entry.snapshot.state != InteractiveReleaseSearchState::Running
        {
            return;
        }
        let now = self.runtime.environment.now();
        entry.snapshot.state = InteractiveReleaseSearchState::Completed;
        entry.snapshot.completed_at = Some(now);
        match response {
            Ok((generation, page)) => {
                entry.raw = Some(generation);
                entry.snapshot.raw_failure_reason = None;
                entry.snapshot.raw_page = Some(Arc::new(page));
            }
            Err(error) => {
                entry.snapshot.raw_failure_reason = Some(
                    error
                        .reason()
                        .unwrap_or(crate::error_reasons::raw_search::SEARCH_FAILED),
                );
                entry.snapshot.raw_page = None;
            }
        }
        for source in progress {
            let Some(view) = entry
                .snapshot
                .indexers
                .iter_mut()
                .find(|view| view.indexer_id == source.indexer_id)
            else {
                continue;
            };
            // Every row the source has handed the generation so far, whether
            // or not it has reached the page being shown.
            view.result_count = source.delivered;
            view.elapsed_ms = source
                .elapsed_ms
                .map(|elapsed| elapsed.min(i64::MAX as u64) as i64);
            view.caps = source.page.as_ref().and_then(|page| page.caps);
            // A later page that found the indexer over its query budget does
            // not undo the pages it already answered: the indexer was searched
            // in part, and its delivered rows stay listed.
            let outcome = match source.outcome {
                Some(crate::IndexerSearchOutcome::Partial {
                    empty,
                    reason: Some(crate::IndexerSearchIncompleteReason::QueryBudgetExhausted),
                    retry_after,
                }) if source.delivered > 0 => Some(crate::IndexerSearchOutcome::Partial {
                    empty,
                    reason: Some(crate::IndexerSearchIncompleteReason::QueryBudgetPartial),
                    retry_after,
                }),
                outcome => outcome,
            };
            let skip = outcome
                .and_then(|outcome| InteractiveIndexerSkipReason::from_outcome(outcome, now));
            view.skip_reason = skip.map(|(reason, _)| reason);
            view.skipped_until = skip.and_then(|(_, until)| until);
            view.rate_limited = matches!(
                outcome,
                Some(
                    crate::IndexerSearchOutcome::Deferred { .. }
                        | crate::IndexerSearchOutcome::Skipped { .. }
                        | crate::IndexerSearchOutcome::Partial {
                            reason: Some(
                                crate::IndexerSearchIncompleteReason::RateLimited
                                    | crate::IndexerSearchIncompleteReason::QueryBudgetExhausted
                                    | crate::IndexerSearchIncompleteReason::QueryBudgetPartial
                            ),
                            ..
                        }
                )
            );
            view.retry_after = source.retry_after;
            let incomplete = if skip.is_some() {
                None
            } else {
                outcome.and_then(incomplete_indexer_reason)
            };
            let answered_short = incomplete.as_ref().is_some_and(|reason| {
                reason.is_partly_searched()
                    || (source.delivered > 0 && reason.answered_when_rows_delivered())
            });
            view.status = if source.pending {
                InteractiveReleaseSearchIndexerStatus::Searching
            } else if skip.is_some() {
                InteractiveReleaseSearchIndexerStatus::Skipped
            } else if source.stopped && !answered_short {
                InteractiveReleaseSearchIndexerStatus::Failed
            } else {
                InteractiveReleaseSearchIndexerStatus::Completed
            };
            view.failure_reason_code = skip
                .and_then(|(reason, _)| reason.code())
                .or_else(|| incomplete.as_ref().and_then(|reason| reason.code));
            view.failure_reason = skip
                .map(|(reason, until)| reason.describe(until))
                .or_else(|| incomplete.map(|reason| reason.message));
        }
    }

    /// Continue one owner's raw generation through the same background/poll
    /// lifecycle as its initial page. The caller never handles source cursors.
    pub async fn continue_interactive_release_search(
        &self,
        actor: &User,
        id: &str,
        offset: usize,
        limit: usize,
    ) -> AppResult<InteractiveReleaseSearchSnapshot> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let mut registry = self
            .runtime
            .acquisition
            .interactive_release_searches
            .lock()
            .await;
        evict_stale_entries(&mut registry, self.runtime.environment.now());
        let entry = registry
            .get_mut(id)
            .filter(|entry| {
                entry.principal.is_user(&actor.id)
                    && entry.raw.is_some()
                    && !entry.cancel.is_cancelled()
            })
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::INTERACTIVE_RELEASE_SEARCH_NOT_FOUND,
                    "Raw search is no longer available",
                )
            })?;
        let generation = entry.raw.as_ref().expect("checked raw generation").clone();
        entry.raw_page_request = entry.raw_page_request.checked_add(1).ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::raw_search::RETAINED_STATE_FULL,
                "Raw search continuation capacity is full; retry the search",
            )
        })?;
        let page_request = entry.raw_page_request;
        entry.snapshot.state = InteractiveReleaseSearchState::Running;
        entry.snapshot.completed_at = None;
        let snapshot = entry.snapshot.clone();
        let app = self.clone();
        let id = id.to_owned();
        self.restore_coordinator().spawn_task(async move {
            app.run_raw_search_page(id, generation, offset, limit, page_request)
                .await;
        });
        Ok(snapshot)
    }

    pub async fn continue_interactive_release_search_cursor(
        &self,
        actor: &User,
        continuation: &str,
        limit: usize,
    ) -> AppResult<InteractiveReleaseSearchSnapshot> {
        use base64::Engine;
        let invalid = || {
            AppError::validation_refused(
                crate::error_reasons::raw_search::OFFSET_INVALID,
                "Raw search continuation is invalid",
            )
        };
        let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(continuation)
            .map_err(|_| invalid())?;
        let decoded = std::str::from_utf8(&decoded).map_err(|_| invalid())?;
        let (id, offset) = decoded.rsplit_once(':').ok_or_else(invalid)?;
        let offset = offset.parse::<usize>().map_err(|_| invalid())?;
        self.continue_interactive_release_search(actor, id, offset, limit)
            .await
    }

    /// Poll a job snapshot. `None` for unknown, evicted, or another actor's
    /// job (no information leak).
    pub async fn interactive_release_search(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<Option<InteractiveReleaseSearchSnapshot>> {
        let mut registry = self
            .runtime
            .acquisition
            .interactive_release_searches
            .lock()
            .await;
        evict_stale_entries(&mut registry, self.runtime.environment.now());
        Ok(registry
            .get(id)
            .filter(|entry| entry.principal.is_user(&actor.id))
            .map(|entry| {
                if let Some(raw) = &entry.raw {
                    raw.touch();
                }
                entry.snapshot.clone()
            }))
    }

    /// Retained coordinator state; excludes transport and plugin execution memory.
    pub fn raw_search_retained_bytes(&self) -> usize {
        self.runtime.acquisition.raw_search_budget.used()
    }

    /// Cancel a job, including source reads still pending after a raw page's
    /// response deadline. Unknown, foreign or already-cancelled jobs return false.
    pub async fn cancel_interactive_release_search(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<bool> {
        Ok(self
            .cancel_owned_interactive_release_search(&actor.id, id)
            .await)
    }

    /// Cancel `owner_user_id`'s search `id`, as its owner's cancel does.
    pub(crate) async fn cancel_owned_interactive_release_search(
        &self,
        owner_user_id: &str,
        id: &str,
    ) -> bool {
        let now = self.runtime.environment.now();
        let token = {
            let mut registry = self
                .runtime
                .acquisition
                .interactive_release_searches
                .lock()
                .await;
            evict_stale_entries(&mut registry, now);
            let Some(entry) = registry.get_mut(id) else {
                return false;
            };
            if !entry.principal.is_user(owner_user_id)
                || entry.cancel.is_cancelled()
                || (entry.raw.is_none()
                    && entry.snapshot.state != InteractiveReleaseSearchState::Running)
            {
                return false;
            }
            entry.snapshot.state = InteractiveReleaseSearchState::Cancelled;
            entry.snapshot.completed_at = Some(now);
            entry.cancel.clone()
        };
        token.cancel();
        true
    }

    async fn run_interactive_release_search_job(
        &self,
        context: InteractiveReleaseSearchJobContext,
    ) {
        let InteractiveReleaseSearchJobContext {
            job_id,
            actor,
            subject,
            dispatch,
            indexer_priority_by_name,
            preferred_source_kind,
            cancel,
        } = context;
        let query_listing = matches!(subject, InteractiveReleaseSearchSubject::Query { .. });
        // Shared rather than cloned per task: the title subject carries a whole
        // Title and its resolved search subject.
        let subject = Arc::new(subject);

        let mut set = JoinSet::new();
        for indexer_id in dispatch {
            let app = self.clone();
            let actor = actor.clone();
            let subject = Arc::clone(&subject);
            let job_id = job_id.clone();
            let child_token = cancel.child_token();
            set.spawn(async move {
                app.set_interactive_indexer_status(
                    &job_id,
                    &indexer_id,
                    InteractiveReleaseSearchIndexerStatus::Searching,
                    None,
                    None,
                )
                .await;
                let began = std::time::Instant::now();
                let outcome = match subject.as_ref() {
                    InteractiveReleaseSearchSubject::Title {
                        title_for_search,
                        subject,
                        preserve_subject_scope,
                        title_profiles,
                    } => {
                        let added_profile_slots = title_profiles
                            .iter()
                            .filter(|profile| !profile.profile_slot.is_main() && profile.enabled)
                            .map(|profile| profile.profile_slot.clone())
                            .collect::<Vec<_>>();
                        app.search_title_subject_on_indexer(
                            &actor,
                            title_for_search,
                            subject,
                            *preserve_subject_scope,
                            &added_profile_slots,
                            &indexer_id,
                            child_token,
                        )
                        .await
                    }
                    InteractiveReleaseSearchSubject::Query {
                        query,
                        categories,
                        page_size,
                    } => app
                        .search_query_subject_on_indexer(
                            query,
                            categories,
                            *page_size,
                            &indexer_id,
                            child_token,
                        )
                        .await
                        .map(|(results, failure_reason, skip)| IndexerBatch {
                            results,
                            profile_results: Vec::new(),
                            failure_reason,
                            skip,
                            unroutable: Default::default(),
                        }),
                };
                let elapsed_ms = i64::try_from(began.elapsed().as_millis()).unwrap_or(i64::MAX);
                (indexer_id, elapsed_ms, outcome)
            });
        }

        let drain = async {
            while let Some(joined) = set.join_next().await {
                let (indexer_id, elapsed_ms, outcome) = match joined {
                    Ok(joined) => joined,
                    Err(error) => {
                        tracing::warn!(
                            job_id = job_id.as_str(),
                            error = %error,
                            "interactive release search indexer task panicked"
                        );
                        continue;
                    }
                };
                match outcome {
                    Ok(IndexerBatch {
                        failure_reason,
                        skip: Some((reason, until)),
                        ..
                    }) => {
                        self.set_interactive_indexer_skipped(
                            &job_id,
                            &indexer_id,
                            reason,
                            until,
                            failure_reason.and_then(|reason| reason.retry_after),
                            elapsed_ms,
                        )
                        .await;
                    }
                    Ok(IndexerBatch {
                        results: batch,
                        profile_results,
                        failure_reason,
                        skip: None,
                        unroutable,
                    }) => {
                        let delivered_rows =
                            !batch.is_empty() || unroutable.values().any(|count| *count > 0);
                        self.merge_interactive_indexer_batch(
                            &job_id,
                            &indexer_id,
                            query_listing,
                            batch,
                            profile_results,
                            unroutable,
                            &indexer_priority_by_name,
                            &preferred_source_kind,
                            elapsed_ms,
                        )
                        .await;
                        match failure_reason {
                            // Never asked: its query budget had no slot
                            // within the wait an interactive search allows.
                            Some(reason) if reason.is_not_searched_for_query_budget() => {
                                let until = reason.retry_after.and_then(|delay| {
                                    until_after(self.runtime.environment.now(), delay)
                                });
                                self.set_interactive_indexer_skipped(
                                    &job_id,
                                    &indexer_id,
                                    InteractiveIndexerSkipReason::QueryBudget,
                                    until,
                                    reason.retry_after,
                                    elapsed_ms,
                                )
                                .await;
                            }
                            // Searched in part, or stopped short at a rate
                            // limit or the provider's result limit after
                            // delivering rows: the merged results stay and
                            // the indexer reads as answered, with the reason
                            // and the delay beside it. What it delivered
                            // decides this, not which of its queries' reasons
                            // was kept.
                            Some(reason)
                                if reason.is_partly_searched()
                                    || (delivered_rows
                                        && reason.answered_when_rows_delivered()) =>
                            {
                                self.set_interactive_indexer_status(
                                    &job_id,
                                    &indexer_id,
                                    InteractiveReleaseSearchIndexerStatus::Completed,
                                    Some(reason),
                                    Some(elapsed_ms),
                                )
                                .await;
                            }
                            Some(reason) => {
                                self.set_interactive_indexer_status(
                                    &job_id,
                                    &indexer_id,
                                    InteractiveReleaseSearchIndexerStatus::Failed,
                                    Some(reason),
                                    Some(elapsed_ms),
                                )
                                .await;
                            }
                            None => {}
                        }
                    }
                    Err(error) if error.is_canceled() => {
                        // Job is being cancelled; leave the status as-is.
                    }
                    Err(error) => {
                        self.set_interactive_indexer_status(
                            &job_id,
                            &indexer_id,
                            InteractiveReleaseSearchIndexerStatus::Failed,
                            Some(super::release_search::IncompleteIndexerReason::failed_with(
                                &error,
                            )),
                            Some(elapsed_ms),
                        )
                        .await;
                    }
                }
            }
        };
        let timed_out = tokio::time::timeout(INTERACTIVE_RELEASE_SEARCH_DEADLINE, drain)
            .await
            .is_err();
        if timed_out {
            cancel.cancel();
            set.abort_all();
        }

        let now = self.runtime.environment.now();
        {
            let mut registry = self
                .runtime
                .acquisition
                .interactive_release_searches
                .lock()
                .await;
            let Some(entry) = registry.get_mut(&job_id) else {
                return;
            };
            if timed_out {
                for indexer in entry.snapshot.indexers.iter_mut() {
                    if matches!(
                        indexer.status,
                        InteractiveReleaseSearchIndexerStatus::Pending
                            | InteractiveReleaseSearchIndexerStatus::Searching
                    ) {
                        indexer.status = InteractiveReleaseSearchIndexerStatus::Failed;
                        indexer.failure_reason = Some("timed out".to_string());
                        indexer.failure_reason_code = None;
                        indexer.rate_limited = false;
                    }
                }
            }
            if entry.snapshot.state == InteractiveReleaseSearchState::Running {
                entry.snapshot.state = InteractiveReleaseSearchState::Completed;
                entry.snapshot.completed_at = Some(now);
            }
        }
    }

    async fn set_interactive_indexer_status(
        &self,
        job_id: &str,
        indexer_id: &str,
        status: InteractiveReleaseSearchIndexerStatus,
        failure_reason: Option<super::release_search::IncompleteIndexerReason>,
        elapsed_ms: Option<i64>,
    ) {
        let mut registry = self
            .runtime
            .acquisition
            .interactive_release_searches
            .lock()
            .await;
        let Some(entry) = registry.get_mut(job_id) else {
            return;
        };
        if entry.snapshot.state != InteractiveReleaseSearchState::Running {
            return;
        }
        if let Some(indexer) = entry
            .snapshot
            .indexers
            .iter_mut()
            .find(|indexer| indexer.indexer_id == indexer_id)
        {
            indexer.status = status;
            indexer.rate_limited = failure_reason
                .as_ref()
                .is_some_and(super::release_search::reason_is_rate_limit);
            indexer.failure_reason_code = failure_reason.as_ref().and_then(|reason| reason.code);
            indexer.retry_after = failure_reason
                .as_ref()
                .and_then(|reason| reason.retry_after);
            indexer.failure_reason = failure_reason.map(|reason| reason.message);
            if elapsed_ms.is_some() {
                indexer.elapsed_ms = elapsed_ms;
            }
        }
    }

    /// Mark an indexer the search never asked as skipped, with the reason.
    async fn set_interactive_indexer_skipped(
        &self,
        job_id: &str,
        indexer_id: &str,
        reason: InteractiveIndexerSkipReason,
        until: Option<DateTime<Utc>>,
        retry_after: Option<std::time::Duration>,
        elapsed_ms: i64,
    ) {
        let mut registry = self
            .runtime
            .acquisition
            .interactive_release_searches
            .lock()
            .await;
        let Some(entry) = registry.get_mut(job_id) else {
            return;
        };
        if entry.snapshot.state != InteractiveReleaseSearchState::Running {
            return;
        }
        if let Some(indexer) = entry
            .snapshot
            .indexers
            .iter_mut()
            .find(|indexer| indexer.indexer_id == indexer_id)
        {
            indexer.status = InteractiveReleaseSearchIndexerStatus::Skipped;
            indexer.result_count = 0;
            indexer.elapsed_ms = Some(elapsed_ms);
            indexer.failure_reason = Some(reason.describe(until));
            indexer.failure_reason_code = reason.code();
            indexer.rate_limited = reason.is_rate_limit();
            indexer.skip_reason = Some(reason);
            indexer.skipped_until = until;
            indexer.retry_after = retry_after;
        }
    }

    /// Merge one indexer's batch into the job snapshot and re-run dedup over
    /// the merged set (per-indexer restricted calls only dedup within
    /// themselves). Late batches for a non-running job are dropped.
    #[expect(
        clippy::too_many_arguments,
        reason = "the merge needs the job, the batch and every ordering input"
    )]
    async fn merge_interactive_indexer_batch(
        &self,
        job_id: &str,
        indexer_id: &str,
        query_listing: bool,
        batch: Vec<IndexerSearchResult>,
        profile_batches: Vec<(scryer_domain::ProfileSlot, Vec<IndexerSearchResult>)>,
        unroutable: super::release_search::UnroutableReleaseCounts,
        indexer_priority_by_name: &HashMap<String, i64>,
        preferred_source_kind: &str,
        elapsed_ms: i64,
    ) {
        let mut registry = self
            .runtime
            .acquisition
            .interactive_release_searches
            .lock()
            .await;
        let Some(entry) = registry.get_mut(job_id) else {
            return;
        };
        if entry.snapshot.state != InteractiveReleaseSearchState::Running {
            return;
        }
        let batch_len = batch.len();
        let mut merged = std::mem::take(&mut entry.snapshot.results);
        merged.extend(batch);
        entry.snapshot.results = if query_listing {
            // Distinct releases that parse alike are separate listings to an
            // operator browsing a catalogue: only exact duplicates go.
            let mut merged = dedupe_exact_duplicate_releases(merged);
            merged.sort_by(compare_newest_first);
            merged
        } else {
            let mut merged = dedupe_cross_indexer_release_results(
                merged,
                indexer_priority_by_name,
                preferred_source_kind,
            );
            // Re-sort the merged set with the one-shot path's comparator: the
            // GraphQL payload truncates to the requested limit, and without a
            // global re-sort a later indexer's top-scored releases would be
            // cut in arrival order.
            merged.sort_by(compare_release_search_results);
            merged
        };
        // Each added profile's list merges the same way as the main one; a
        // batch for a profile the search does not hold is dropped.
        for (profile_slot, profile_batch) in profile_batches {
            let Some(profile) = entry
                .snapshot
                .profile_results
                .iter_mut()
                .find(|profile| profile.profile_slot == profile_slot)
            else {
                continue;
            };
            let mut merged = std::mem::take(&mut profile.results);
            merged.extend(profile_batch);
            let mut merged = dedupe_cross_indexer_release_results(
                merged,
                indexer_priority_by_name,
                preferred_source_kind,
            );
            merged.sort_by(compare_release_search_results);
            profile.results = merged;
        }
        if let Some(indexer) = entry
            .snapshot
            .indexers
            .iter_mut()
            .find(|indexer| indexer.indexer_id == indexer_id)
        {
            indexer.status = InteractiveReleaseSearchIndexerStatus::Completed;
            indexer.result_count = batch_len;
            indexer.elapsed_ms = Some(elapsed_ms);
            indexer.failure_reason = None;
            indexer.failure_reason_code = None;
            indexer.rate_limited = false;
            indexer.retry_after = None;
            indexer.unroutable_results = unroutable;
        }
        if query_listing {
            // A query search counts what each indexer contributed to the
            // listing the operator sees, after duplicates are removed.
            let mut counts = HashMap::<&str, usize>::new();
            for result in &entry.snapshot.results {
                if let Some(id) = result.indexer_id.as_deref() {
                    *counts.entry(id).or_default() += 1;
                }
            }
            for indexer in entry.snapshot.indexers.iter_mut().filter(|indexer| {
                matches!(
                    indexer.status,
                    InteractiveReleaseSearchIndexerStatus::Completed
                        | InteractiveReleaseSearchIndexerStatus::Failed
                )
            }) {
                indexer.result_count = counts
                    .get(indexer.indexer_id.as_str())
                    .copied()
                    .unwrap_or(0);
            }
        }
    }

    /// One indexer's answer to a title subject, scored for the main quality
    /// profile and then, from the same answer, for each added profile in
    /// `added_profile_slots`. The indexer is asked once.
    #[allow(clippy::too_many_arguments)]
    async fn search_title_subject_on_indexer(
        &self,
        actor: &User,
        title_for_search: &Title,
        subject: &ResolvedReleaseSearchSubject,
        preserve_subject_scope: bool,
        added_profile_slots: &[scryer_domain::ProfileSlot],
        indexer_id: &str,
        cancel: CancellationToken,
    ) -> AppResult<IndexerBatch> {
        let now = self.runtime.environment.now();
        let mut context = super::release_search::WalkSearchContext::default();
        context.captured_raw_results = (!added_profile_slots.is_empty()).then(Vec::new);
        let mut search_outcome = self
            .search_and_evaluate_subject_with_context(
                title_for_search,
                subject,
                &actor.id,
                SearchMode::Interactive,
                cancel,
                Some(HashSet::from([indexer_id.to_string()])),
                None,
                now,
                &mut context,
            )
            .await?;
        let failure_reason = search_outcome.incomplete_indexer_reasons.remove(indexer_id);
        let unroutable = search_outcome
            .unroutable_by_indexer
            .remove(indexer_id)
            .unwrap_or_default();
        self.attach_candidate_tokens(
            actor,
            title_for_search,
            subject,
            &mut search_outcome.results,
            preserve_subject_scope,
        )
        .await;
        let raw_results = context.captured_raw_results.take().unwrap_or_default();
        let mut profile_results = Vec::with_capacity(added_profile_slots.len());
        for profile_slot in added_profile_slots {
            let mut profile_subject = subject.clone();
            profile_subject.profile_slot = profile_slot.clone();
            let mut results = self
                .score_shared_scope_results(
                    title_for_search,
                    &profile_subject,
                    raw_results.clone(),
                    SearchMode::Interactive,
                    None,
                    now,
                    &mut context,
                )
                .await?;
            results.sort_by(compare_release_search_results);
            self.attach_candidate_tokens(
                actor,
                title_for_search,
                &profile_subject,
                &mut results,
                preserve_subject_scope,
            )
            .await;
            profile_results.push((profile_slot.clone(), results));
        }
        Ok(IndexerBatch {
            results: search_outcome.results,
            profile_results,
            failure_reason,
            skip: None,
            unroutable,
        })
    }

    /// One indexer's raw answer to a query subject, with each release's name
    /// parsed for display. No candidate tokens: those are minted at grab time,
    /// once a title is chosen.
    async fn search_query_subject_on_indexer(
        &self,
        query: &str,
        categories: &[String],
        page_size: u32,
        indexer_id: &str,
        cancel_token: CancellationToken,
    ) -> AppResult<(
        Vec<IndexerSearchResult>,
        Option<super::release_search::IncompleteIndexerReason>,
        Option<IndexerSkip>,
    )> {
        let response = self
            .services
            .integrations
            .indexer_client
            .search_raw_text(
                crate::RawTextSearchRequest {
                    query: query.to_string(),
                    categories: categories.to_vec(),
                    indexer_ids: Some(HashSet::from([indexer_id.to_string()])),
                    limit: Some(page_size),
                    page: None,
                    ..Default::default()
                },
                cancel_token,
            )
            .await?;
        let own_outcome = response
            .indexer_outcomes
            .iter()
            .find(|outcome| outcome.indexer_id == indexer_id)
            .map(|outcome| outcome.outcome);
        let now = self.runtime.environment.now();
        if let Some(skip) =
            own_outcome.and_then(|outcome| InteractiveIndexerSkipReason::from_outcome(outcome, now))
        {
            return Ok((
                Vec::new(),
                own_outcome.and_then(incomplete_indexer_reason),
                Some(skip),
            ));
        }
        let failure_reason = own_outcome.and_then(incomplete_indexer_reason);
        let results = response
            .results
            .into_iter()
            .map(|mut result| {
                if result
                    .indexer_id
                    .as_deref()
                    .is_none_or(|value| value.trim().is_empty())
                {
                    result.indexer_id = Some(indexer_id.to_string());
                }
                if result.parsed_release_metadata.is_none() {
                    result.parsed_release_metadata =
                        Some(crate::parse_release_metadata(&result.title));
                }
                result
            })
            .collect();
        Ok((results, failure_reason, None))
    }

    /// Mint a candidate token for one release of an existing search.
    ///
    /// The release is named by the download URL the search payload already
    /// handed the browser and must still be in that actor's job snapshot, so a
    /// token can never be minted for a release the operator did not see. The
    /// subject is resolved exactly as a search of the same shape would.
    pub async fn issue_interactive_release_candidate_token(
        &self,
        actor: &User,
        search_id: &str,
        download_url: &str,
        title_id: &str,
        season: Option<String>,
        episode: Option<String>,
    ) -> AppResult<IndexerSearchResult> {
        self.issue_interactive_release_candidate_token_for_profile(
            actor,
            search_id,
            download_url,
            title_id,
            season,
            episode,
            &scryer_domain::ProfileSlot::main(),
        )
        .await
    }

    /// [`Self::issue_interactive_release_candidate_token`] for one of the
    /// title's quality profiles: the release is judged and its token minted
    /// for that profile, so a grab of it lands there.
    #[allow(clippy::too_many_arguments)]
    pub async fn issue_interactive_release_candidate_token_for_profile(
        &self,
        actor: &User,
        search_id: &str,
        download_url: &str,
        title_id: &str,
        season: Option<String>,
        episode: Option<String>,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<IndexerSearchResult> {
        validate_interactive_search_subject_shape(None, season.as_deref(), episode.as_deref())?;
        // The release as it was scored for `profile_slot`: a token for a
        // profile the search did not score would grab what it never saw.
        let mut result = self
            .find_interactive_search_result_for_profile(
                actor,
                search_id,
                download_url,
                profile_slot,
            )
            .await?;

        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let (title_for_search, mut subject, preserve_subject_scope) = self
            .resolve_interactive_search_title_subject(
                &title,
                None,
                season.as_deref(),
                episode.as_deref(),
            )
            .await?;
        self.ensure_title_profile_slot_exists(&title, profile_slot)
            .await?;
        subject.profile_slot = profile_slot.clone();
        self.attach_candidate_tokens(
            actor,
            &title_for_search,
            &subject,
            std::slice::from_mut(&mut result),
            preserve_subject_scope,
        )
        .await;
        Ok(result)
    }

    /// Grab one release of an existing search with no title at all.
    ///
    /// The release is submitted to the client the operator picked and recorded
    /// the way the tracker records an adopted foreign item: title-less, orphan
    /// scope. Nothing claims the download for a catalog title, so the completed
    /// download surfaces in Activity for a manual import instead of being
    /// auto-imported.
    pub async fn indexer_grab_clients(
        &self,
        actor: &User,
        search_id: &str,
        download_url: &str,
        title_id: Option<&str>,
    ) -> AppResult<Vec<crate::IndexerGrabClient>> {
        // Gate like the grab each branch leads to: an assigned grab needs
        // `ManageTitles` on the title's library (checked below), a title-less
        // grab bypasses every library and needs `ManageSystemSettings`.
        if title_id.is_none() {
            self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        }
        let result = self
            .find_interactive_search_result(actor, search_id, download_url)
            .await?;
        let (_, source_kind) = result.canonical_download_source().ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::catalog::RELEASE_NO_USABLE_DOWNLOAD_SOURCE,
                "release has no usable download source",
            )
        })?;
        let title = if let Some(id) = title_id {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::catalog::TITLE_NOT_FOUND,
                        format!("title {id}"),
                    )
                })?;
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
            title
        } else {
            let facet = unlinked_grab_facet(&result);
            unlinked_grab_title(&result.title, facet, self.runtime.environment.now())
        };
        let mut clients = self
            .services
            .integrations
            .download_client
            .indexer_grab_clients(&title, result.indexer_id.as_deref(), source_kind)
            .await?;
        if title_id.is_some() {
            let fallback = self.derive_download_category(&title.facet).await;
            for client in &mut clients {
                if client.category.is_none() {
                    client.category = Some(fallback.clone());
                }
            }
        }
        Ok(clients)
    }

    pub async fn download_client_categories(
        &self,
        actor: &User,
        client_id: &str,
    ) -> AppResult<Option<Vec<String>>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let categories = self
            .services
            .integrations
            .download_client
            .discover_categories(client_id)
            .await?;
        Ok(categories.map(|values| {
            let mut values: Vec<_> = values
                .into_iter()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
                .collect();
            values.sort();
            values.dedup();
            values
        }))
    }

    pub async fn queue_unlinked_release(
        &self,
        actor: &User,
        search_id: &str,
        download_url: &str,
        download_client_id: &str,
    ) -> AppResult<QueueUnlinkedReleaseOutcome> {
        self.queue_unlinked_release_with_category(
            actor,
            search_id,
            download_url,
            download_client_id,
            None,
        )
        .await
    }

    pub async fn queue_unlinked_release_with_category(
        &self,
        actor: &User,
        search_id: &str,
        download_url: &str,
        download_client_id: &str,
        category: Option<String>,
    ) -> AppResult<QueueUnlinkedReleaseOutcome> {
        // The Indexers page's own gate: an unlinked grab bypasses every
        // library, so it is gated on system settings rather than a library.
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        crate::IndexerGrabSelection {
            client_id: download_client_id.to_string(),
            category: category.clone(),
        }
        .validate()?;
        let result = self
            .find_interactive_search_result(actor, search_id, download_url)
            .await?;
        let client = self
            .services
            .integrations
            .download_client_configs
            .get_by_id(download_client_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::catalog::DOWNLOAD_CLIENT_DOES_NOT_EXIST,
                    format!("download client {download_client_id} does not exist"),
                )
            })?;
        if !client.is_enabled {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::DOWNLOAD_CLIENT_DISABLED,
                format!("download client {} is disabled", client.name),
            ));
        }
        let Some((source_hint, source_kind)) = result.canonical_download_source() else {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::RELEASE_NO_USABLE_DOWNLOAD_SOURCE,
                "release has no usable download source".to_string(),
            ));
        };

        // Serialize retries of this exact client/source pair, including retries
        // after the client accepted but catalog persistence failed.
        let claim_key = format!("unlinked:{download_client_id}:{source_hint}");
        let guards = &self.runtime.acquisition.download_submission_guards;
        let _submission_guard = guards.acquire_title(&claim_key).await;
        if let Some(crate::services::UncertainDownloadSubmissionClaim::Accepted {
            submission,
            ..
        }) = guards.uncertain_claim(&claim_key)
        {
            let facet = submitted_facet(&submission)?;
            self.services
                .workflow
                .download_submissions
                .record_submission(submission.clone())
                .await
                .map_err(|error| {
                    AppError::DownloadSubmitAmbiguous(format!(
                        "accepted unlinked download {} is still not durable: {error}",
                        submission.download_id
                    ))
                })?;
            let title = unlinked_grab_title(&result.title, facet, self.runtime.environment.now());
            let release_facts = self
                .unlinked_grab_release_facts(&result, source_kind, &client.name)
                .await;
            self.append_domain_event(new_global_domain_event(
                actor,
                DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                    title: title_context_snapshot(&title),
                    source_title: submission.source_title.clone(),
                    source_hint: submission.source_hint.clone(),
                    source_provider: submission.source_provider_name.clone(),
                    download_id: Some(submission.download_client_item_id.clone()),
                    episode_ids: Vec::new(),
                    release_facts: Some(release_facts),
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
            ))
            .await?;
            guards.clear_uncertain(&claim_key);
            return Ok(QueueUnlinkedReleaseOutcome {
                download_id: submission.download_client_item_id,
                client_name: client.name,
                source_title: result.title,
            });
        }

        // With no title there is no owner facet; the release's parsed shape
        // stands in, the same read the tracked-download reconciler makes.
        let facet = unlinked_grab_facet(&result);
        let now = self.runtime.environment.now();
        let stand_in_title = unlinked_grab_title(&result.title, facet.clone(), now);
        let download_id = scryer_domain::download_identity::DownloadId::new();
        let info_hash_hint = result
            .extra
            .get("info_hash")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string);
        self.admit_indexer_monthly_grab(result.indexer_id.as_deref())
            .await?;
        let grab_indexer = self
            .grab_indexer_name(result.indexer_id.as_deref(), Some(result.source.as_str()))
            .await;
        let mut request = DownloadClientAddRequest {
            http: None,
            title: stand_in_title.clone(),
            search_facet: None,
            purpose: DownloadSubmissionPurpose::OperatorUnlinked,
            download_id: Some(download_id),
            source_hint: Some(source_hint.clone()),
            staged_nzb: None,
            resolved_download_artifact: None,
            source_kind: Some(source_kind),
            source_title: Some(result.title.clone()),
            source_password: result.password_hint.clone(),
            category,
            queue_priority: None,
            download_directory: None,
            release_title: None,
            indexer_name: Some(result.source.clone()),
            indexer_id: result.indexer_id.clone(),
            info_hash_hint: info_hash_hint.clone(),
            seed_goal_ratio: None,
            seed_goal_seconds: None,
            seed_never_remove: false,
            // No title means no quality profile to read tracker-minimum
            // honouring off, so the release's own minimums are not clamped
            // in — the same position the manual queue path takes.
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: None,
            season_pack: None,
            pinned_download_client_id: Some(client.id.clone()),
        };
        // The router refuses an indexer URL it would have to fetch itself, so
        // resolve the artifact here as the canonical path does. The lease
        // keeps the staged file alive until the client has accepted; the
        // request loses the URL, but history below keeps `source_hint`.
        let (grab_result, _prepared_artifact) = match self
            .prepare_indexer_artifact_for_submission(&mut request, None)
            .await
        {
            Ok(prepared) => (
                self.services
                    .integrations
                    .download_client
                    .submit_download(&request)
                    .await,
                prepared,
            ),
            Err(error) => (Err(error), None),
        };
        // Not passing through `submit_canonical_download` also means retiring
        // the cached client snapshots here: a background walk running beside
        // this operator grab must re-read the clients rather than judge a
        // scope on a view taken before the operator claimed it.
        guards.invalidate_client_snapshots();
        // This is the one grab that does not pass through
        // `submit_canonical_download`, so it reports its own outcome; the
        // indexer's grab is counted the moment the client accepts, like every
        // other trigger.
        record_direct_grab_outcome(
            GrabTrigger::Manual,
            &facet,
            grab_indexer.as_deref(),
            &grab_result,
        );
        let grab = grab_result?;
        self.record_indexer_grab(result.indexer_id.as_deref(), grab_indexer.as_deref());

        let submission = DownloadSubmission {
            download_id,
            title_id: String::new(),
            facet: facet.as_str().to_string(),
            download_client_id: grab.client_id.clone(),
            download_client_type: grab.client_type.clone(),
            download_client_item_id: grab.job_id.clone(),
            source_hint: Some(source_hint.clone()),
            source_provider_id: result.indexer_id.clone(),
            source_provider_name: Some(result.source.clone()),
            source_kind: Some(source_kind),
            source_title: Some(result.title.clone()),
            info_hash: info_hash_hint.clone(),
            release_size_bytes: result.size_bytes,
            request_signature: None,
            purpose: DownloadSubmissionPurpose::OperatorUnlinked,
            scope: SubmissionScope::Orphan,
            release_listing_json: ReleaseListingSnapshot::capture_json_from_search_result(
                &result, now,
            ),
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        let wire_id = download_id.to_wire();
        let identity = crate::download_identity::accepted_download_submission_identity(
            crate::download_identity::AcceptedDownloadIdentityInput {
                initial_download_id: Some(&wire_id),
                source_kind: Some(source_kind),
                source_hint: Some(&source_hint),
                info_hash_hint: info_hash_hint.as_deref(),
                client_type: Some(&grab.client_type),
                client_item_id: Some(&grab.job_id),
                accepted_info_hash: grab.info_hash.as_deref(),
            },
        );
        guards.mark_uncertain(
            &claim_key,
            crate::services::UncertainDownloadSubmissionClaim::accepted(
                submission.clone(),
                identity.clone(),
                grab.seed_goals.clone(),
            ),
        );
        // Durable with its identity, exactly as `submit_canonical_download`
        // records an accepted grab. The identity is what a later observation
        // binds back to this submission; recorded without one, the grab is
        // watched by the poller and never transitions, so the operator sees the
        // client finish it and nothing ever reaches the import activity.
        let disposition = match self
            .services
            .workflow
            .download_submissions
            .record_submission_with_identity(submission.clone(), identity, grab.seed_goals.clone())
            .await
        {
            Ok(disposition) => {
                self.runtime
                    .acquisition
                    .invalidate_download_registry_observations();
                self.record_grabbed_file_names(&download_id, &grab).await;
                disposition
            }
            Err(error) => {
                return Err(AppError::DownloadSubmitAmbiguous(format!(
                    "accepted unlinked download {download_id} could not be made durable: {error}"
                )));
            }
        };
        if let crate::CanonicalDownloadIdentityDisposition::AdoptedExisting {
            download_id: effective_download_id,
        } = disposition
        {
            // The client job already belonged to a live submission, so that one
            // owns it: this grab adds nothing durable of its own. There is no
            // title to adopt it into the way a canonical grab does, so say so
            // and leave the existing download alone.
            tracing::info!(
                requested_download_id = %download_id,
                effective_download_id = %effective_download_id,
                client_item_id = %grab.job_id,
                "unlinked grab adopted an existing download for the same client job"
            );
        }

        let release_facts = self
            .unlinked_grab_release_facts(&result, source_kind, &client.name)
            .await;
        self.append_domain_event(new_global_domain_event(
            actor,
            DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                // No catalog title to snapshot: the release name stands in for
                // one so history reads as the operator saw it.
                title: title_context_snapshot(&stand_in_title),
                source_title: Some(result.title.clone()),
                source_hint: Some(source_hint),
                source_provider: Some(result.source.clone()),
                download_id: Some(grab.job_id.clone()),
                episode_ids: Vec::new(),
                release_facts: Some(release_facts),
                profile_slot: scryer_domain::ProfileSlot::main(),
            }),
        ))
        .await?;

        guards.clear_uncertain(&claim_key);
        Ok(QueueUnlinkedReleaseOutcome {
            download_id: grab.job_id,
            client_name: client.name,
            source_title: result.title,
        })
    }

    /// Hand the operator the selected releases' own files.
    ///
    /// A third grab mode next to "assign to a title" and "grab unlinked":
    /// nothing is submitted, queued or tracked, so there is no submission row
    /// to follow — but from the indexer's perspective these are grabs, so each
    /// one lands in History exactly as an unlinked grab does. All or nothing:
    /// one failed fetch fails the whole request and emits no history at all.
    pub async fn download_interactive_search_artifacts(
        &self,
        actor: &User,
        targets: &[InteractiveSearchArtifactTarget],
    ) -> AppResult<InteractiveSearchArtifactBundle> {
        // Same gate as the unlinked grab: this bypasses every library.
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        if targets.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::RELEASE_DOWNLOAD_REQUIRED,
                "select at least one release to download".to_string(),
            ));
        }
        if targets.len() > MAX_INTERACTIVE_SEARCH_ARTIFACT_DOWNLOADS {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::MOST_RELEASES_DOWNLOADED_ONCE,
                format!(
                    "at most {MAX_INTERACTIVE_SEARCH_ARTIFACT_DOWNLOADS} releases can be downloaded at once"
                ),
            ));
        }

        let now = self.runtime.environment.now();
        let mut artifacts: Vec<FetchedSearchArtifact> = Vec::with_capacity(targets.len());
        let mut total_bytes = 0usize;
        for target in targets {
            let result = self
                .find_interactive_search_result(actor, &target.search_id, &target.download_url)
                .await?;
            let Some((source_hint, source_kind)) = result.canonical_download_source() else {
                return Err(AppError::validation_refused(
                    crate::error_reasons::catalog::NO_USABLE_DOWNLOAD_SOURCE,
                    format!("{} has no usable download source", result.title),
                ));
            };
            // With no title there is no owner facet; read one exactly as the
            // unlinked grab does.
            let facet = unlinked_grab_facet(&result);
            let stand_in_title = unlinked_grab_title(&result.title, facet, now);
            let info_hash_hint = result
                .extra
                .get("info_hash")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string);
            self.admit_indexer_monthly_grab(result.indexer_id.as_deref())
                .await?;
            let artifact = self
                .services
                .integrations
                .download_client
                .fetch_release_artifact(&IndexerArtifactResolutionRequest {
                    search_facet: None,
                    title_id: None,
                    source_url: source_hint.clone(),
                    source_kind: Some(source_kind),
                    indexer_id: result.indexer_id.clone(),
                    info_hash_hint,
                    cancellation: CancellationToken::new(),
                })
                .await
                .map_err(|error| prefix_app_error(error, &result.title))?;
            // The indexer served the release file, so this is a grab in exactly
            // the sense the unlinked-queue path counts one — and counted under
            // the configured indexer name, like every other trigger. Recorded
            // per member as the fetch completes, so a later failure in the batch
            // does not discard the grabs that already happened.
            let grab_indexer = self
                .grab_indexer_name(result.indexer_id.as_deref(), Some(result.source.as_str()))
                .await;
            self.record_indexer_grab(result.indexer_id.as_deref(), grab_indexer.as_deref());

            let (extension, default_content_type, bytes, content_type) = match artifact {
                ResolvedDownloadArtifact::Nzb {
                    bytes,
                    content_type,
                    ..
                } => (".nzb", "application/x-nzb", bytes, content_type),
                ResolvedDownloadArtifact::TorrentFile {
                    bytes,
                    content_type,
                    ..
                } => (".torrent", "application/x-bittorrent", bytes, content_type),
                ResolvedDownloadArtifact::Magnet { .. } => {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::catalog::MAGNET_LINK_NO_FILE_DOWNLOAD,
                        format!(
                            "{} is a magnet link and has no file to download",
                            result.title
                        ),
                    ));
                }
            };
            total_bytes = total_bytes.saturating_add(bytes.len());
            if total_bytes > MAX_INTERACTIVE_SEARCH_ARTIFACT_BYTES {
                return Err(AppError::validation_refused(crate::error_reasons::catalog::SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT, "selected release files exceed the 64 MiB download bundle limit".to_string()));
            }
            // Nothing was submitted, so there is no download client to name.
            let release_facts = self
                .grabbed_release_facts(
                    &result.title,
                    result.parsed_release_metadata.as_ref(),
                    result.size_bytes,
                    Some(source_kind),
                    grab_indexer,
                    None,
                )
                .await;
            artifacts.push(FetchedSearchArtifact {
                file_name: artifact_file_name(&result.title, extension),
                content_type: content_type.unwrap_or_else(|| default_content_type.to_string()),
                bytes,
                stand_in_title,
                source_title: result.title,
                source_hint,
                source_provider: result.source,
                release_facts,
            });
        }

        let (artifacts, bundle) = tokio::task::spawn_blocking(move || {
            let bundle = if artifacts.len() == 1 {
                let artifact = &artifacts[0];
                InteractiveSearchArtifactBundle {
                    file_name: artifact.file_name.clone(),
                    content_type: artifact.content_type.clone(),
                    bytes: artifact.bytes.clone(),
                }
            } else {
                InteractiveSearchArtifactBundle {
                    file_name: format!("scryer-releases-{}.tar.gz", now.format("%Y%m%d-%H%M%S")),
                    content_type: "application/gzip".to_string(),
                    bytes: build_release_artifact_archive(&artifacts, now)?.into(),
                }
            };
            Ok::<_, AppError>((artifacts, bundle))
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("release archive worker failed: {error}"))
        })??;

        // Every fetch succeeded, so every release was grabbed as far as the
        // indexer is concerned; a failed bundle above emitted nothing.
        let events = artifacts
            .into_iter()
            .map(|artifact| {
                new_global_domain_event(
                    actor,
                    DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                        title: title_context_snapshot(&artifact.stand_in_title),
                        source_title: Some(artifact.source_title),
                        source_hint: Some(artifact.source_hint),
                        source_provider: Some(artifact.source_provider),
                        // Nothing was submitted, so there is no client item id.
                        download_id: None,
                        episode_ids: Vec::new(),
                        release_facts: Some(artifact.release_facts),
                        profile_slot: scryer_domain::ProfileSlot::main(),
                    }),
                )
            })
            .collect();
        self.append_domain_events(events).await?;

        Ok(bundle)
    }

    /// Grab facts for an unlinked grab, whose download client was already
    /// loaded to validate the request, so its name needs no second lookup.
    async fn unlinked_grab_release_facts(
        &self,
        result: &IndexerSearchResult,
        source_kind: DownloadSourceKind,
        client_name: &str,
    ) -> scryer_domain::GrabbedReleaseFacts {
        let indexer = self
            .grab_indexer_name(result.indexer_id.as_deref(), Some(result.source.as_str()))
            .await;
        let mut facts = self
            .grabbed_release_facts(
                &result.title,
                result.parsed_release_metadata.as_ref(),
                result.size_bytes,
                Some(source_kind),
                indexer,
                None,
            )
            .await;
        facts.download_client_name =
            Some(client_name.to_string()).filter(|name| !name.trim().is_empty());
        facts
    }

    /// Locate one release of the actor's own live search by the download URL
    /// the search payload already handed the browser.
    ///
    /// Shared by candidate-token issuance and the unlinked grab so
    /// neither can act on a release the operator never saw.
    async fn find_interactive_search_result(
        &self,
        actor: &User,
        search_id: &str,
        download_url: &str,
    ) -> AppResult<IndexerSearchResult> {
        self.find_interactive_search_result_for_profile(
            actor,
            search_id,
            download_url,
            &scryer_domain::ProfileSlot::main(),
        )
        .await
    }

    /// [`Self::find_interactive_search_result`] as scored for
    /// `profile_slot`. A profile the search did not score is refused with
    /// `PROFILE_SLOTS_UNKNOWN_KEY`.
    async fn find_interactive_search_result_for_profile(
        &self,
        actor: &User,
        search_id: &str,
        download_url: &str,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<IndexerSearchResult> {
        let mut registry = self
            .runtime
            .acquisition
            .interactive_release_searches
            .lock()
            .await;
        evict_stale_entries(&mut registry, self.runtime.environment.now());
        let entry = registry
            .get(search_id)
            .filter(|entry| entry.principal.is_user(&actor.id))
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::INTERACTIVE_RELEASE_SEARCH_NOT_FOUND,
                    format!("interactive release search {search_id}"),
                )
            })?;
        let matches_url = |result: &&IndexerSearchResult| {
            result
                .download_url
                .as_deref()
                .or(result.link.as_deref())
                .is_some_and(|value| value == download_url)
        };
        let candidate = if profile_slot.is_main() {
            entry.snapshot.result_iter().find(matches_url)
        } else {
            entry
                .snapshot
                .results_for_profile(profile_slot)
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::error_reasons::profile_slots::UNKNOWN_KEY,
                        "This search did not look for that quality profile of the title.",
                    )
                })?
                .iter()
                .find(matches_url)
        };
        let mut result = candidate.cloned().ok_or_else(|| {
            AppError::not_found_reason(
                crate::error_reasons::catalog::RELEASE_NO_LONGER_SEARCH_NOT_FOUND,
                "release is no longer in this search".to_string(),
            )
        })?;
        if result.parsed_release_metadata.is_none() {
            result.parsed_release_metadata = Some(crate::parse_release_metadata(&result.title));
        }
        Ok(result)
    }

    /// Resolve the title-subject search target for `(series_movie_link_id,
    /// season, episode)`, returning the search title, the subject and whether
    /// the subject's own submission scope must be preserved. Shared by the
    /// start path and by candidate-token issuance so a token is minted against
    /// exactly the subject a search of the same shape would have used.
    async fn resolve_interactive_search_title_subject(
        &self,
        title: &Title,
        series_movie_link_id: Option<&str>,
        season: Option<&str>,
        episode: Option<&str>,
    ) -> AppResult<(Title, ResolvedReleaseSearchSubject, bool)> {
        if season.is_some() && !crate::facet_definition(&title.facet).has_episodes {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE,
                "movie searches cannot include season or episode".to_string(),
            ));
        }
        match (series_movie_link_id, season, episode) {
            (Some(series_movie_link_id), None, None) => {
                let link = self
                    .services
                    .catalog
                    .shows
                    .get_series_movie_link_by_id(series_movie_link_id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::error_reasons::catalog::SERIES_MOVIE_NOT_FOUND,
                            format!("series movie {series_movie_link_id}"),
                        )
                    })?;
                if link.series_title_id != title.id {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::catalog::SERIES_MOVIE_DOES_NOT_BELONG_TITLE,
                        "series movie does not belong to title",
                    ));
                }
                let (search_title, subject) = self
                    .resolve_release_search_subject_for_series_movie(title, &link)
                    .await?;
                Ok((search_title, subject, true))
            }
            (None, Some(season), Some(episode)) => {
                let subject = self
                    .resolve_release_search_subject_for_episode(title, season, episode)
                    .await?;
                Ok((title.clone(), subject, false))
            }
            // A whole season searches as a season pack, and its list keeps
            // only releases of several episodes that include the season:
            // season, partial-season and multi-season packs, complete-series
            // packs and batches. Single episodes that answer the season query
            // are dropped. Each kept release still binds to what it parses as
            // covering, so a partial pack stays a grab of its own episodes.
            (None, Some(season), None) => {
                let subject = self
                    .resolve_release_search_subject_for_season(title, season)
                    .await?;
                Ok((title.clone(), subject, false))
            }
            _ => {
                let subject = self.resolve_release_search_subject_for_title(title).await?;
                Ok((title.clone(), subject, false))
            }
        }
    }
}

/// One release's file, held until every release in the request has resolved.
struct FetchedSearchArtifact {
    file_name: String,
    content_type: String,
    bytes: crate::ArtifactBytes,
    stand_in_title: Title,
    source_title: String,
    source_hint: String,
    source_provider: String,
    release_facts: scryer_domain::GrabbedReleaseFacts,
}

/// Restate which release an artifact fetch failed on: the operator picked
/// several and the message is all they see. The kind is flattened to a
/// validation failure because that is what it is for the caller — one of the
/// releases they chose cannot be downloaded. A failure that names a reason
/// keeps it, so the client can still tell, for example, a monthly limit
/// refusal apart from a broken link.
fn prefix_app_error(error: AppError, release_title: &str) -> AppError {
    if error.validation_reason().is_none() && error.reason().is_some() {
        return error;
    }
    let reason = error.validation_reason();
    let rendered = error.to_string();
    let detail = rendered.trim_prefix("validation: ");
    let message = format!("{release_title}: {detail}");
    match reason {
        Some(reason) => AppError::validation_refused(reason, message),
        None => AppError::Validation(message),
    }
}

/// `<sanitized release title><extension>`, safe to put in a
/// `Content-Disposition` header and in a tar entry.
pub(crate) fn artifact_file_name(title: &str, extension: &str) -> String {
    let mut stem = String::new();
    let mut pending_space = false;
    for character in title.chars() {
        // Path separators and control characters would let a release name
        // escape the archive root or forge a header line.
        if character.is_control() || character == '/' || character == '\\' {
            continue;
        }
        if character.is_whitespace() {
            pending_space = !stem.is_empty();
            continue;
        }
        if pending_space {
            stem.push(' ');
            pending_space = false;
        }
        stem.push(character);
    }
    // A leading dot would make the file hidden, and `.`/`..` are directories.
    let mut stem = stem.trim_start_matches('.').trim().to_string();
    while stem.len() > ARTIFACT_FILE_NAME_STEM_MAX_BYTES {
        stem.pop();
    }
    let stem = stem.trim_end();
    if stem.is_empty() {
        return format!("release{extension}");
    }
    format!("{stem}{extension}")
}

/// Keep every archive member's name unique: two indexers routinely answer with
/// the same release name.
pub(crate) fn dedupe_archive_file_name(
    taken: &mut std::collections::HashSet<String>,
    file_name: &str,
) -> String {
    if taken.insert(file_name.to_string()) {
        return file_name.to_string();
    }
    let (stem, extension) = match file_name.rfind('.') {
        Some(index) if index > 0 => file_name.split_at(index),
        _ => (file_name, ""),
    };
    let mut ordinal = 2usize;
    loop {
        let candidate = format!("{stem} ({ordinal}){extension}");
        if taken.insert(candidate.clone()) {
            return candidate;
        }
        ordinal += 1;
    }
}

/// Every file at the archive root, so an extract drops them beside each other.
fn build_release_artifact_archive(
    artifacts: &[FetchedSearchArtifact],
    now: DateTime<Utc>,
) -> AppResult<Vec<u8>> {
    let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut archive = tar::Builder::new(encoder);
    let mut taken = std::collections::HashSet::new();
    let mtime = now.timestamp().max(0) as u64;
    for artifact in artifacts {
        let file_name = dedupe_archive_file_name(&mut taken, &artifact.file_name);
        let mut header = tar::Header::new_gnu();
        header.set_path(&file_name).map_err(|error| {
            AppError::Repository(format!("failed to name {file_name}: {error}"))
        })?;
        header.set_size(artifact.bytes.len() as u64);
        header.set_mode(0o644);
        header.set_mtime(mtime);
        header.set_cksum();
        archive
            .append(&header, artifact.bytes.as_ref())
            .map_err(|error| {
                AppError::Repository(format!("failed to archive {file_name}: {error}"))
            })?;
    }
    archive
        .into_inner()
        .map_err(|error| AppError::Repository(format!("failed to finish archive: {error}")))?
        .finish()
        .map_err(|error| AppError::Repository(format!("failed to compress archive: {error}")))
}

/// The facet a submission was made under, refused when it cannot be read: a
/// guessed one would file the grab under the wrong media type.
fn submitted_facet(submission: &crate::DownloadSubmission) -> AppResult<MediaFacet> {
    MediaFacet::from_stored(&submission.facet).map_err(|error| {
        AppError::validation_refused(
            crate::error_reasons::catalog::TITLE_FACET_UNSUPPORTED,
            error.to_string(),
        )
    })
}

/// The facet a title-less release stands in as: a series when its name parses
/// an episode, otherwise a movie.
fn unlinked_grab_facet(result: &IndexerSearchResult) -> MediaFacet {
    if result
        .parsed_release_metadata
        .as_ref()
        .is_some_and(|parsed| parsed.episode.is_some())
    {
        MediaFacet::Series
    } else {
        MediaFacet::Movie
    }
}

/// The title-less stand-in an unlinked grab submits under.
///
/// Every download client reads the request's title for its own bookkeeping —
/// the file name it falls back to when a release name is missing, the
/// `*scryer_title_id` / `*scryer_facet` parameters, the routing scope the
/// category is read from. An empty id is what the adopted-foreign-item path
/// already records for a title-less download, and the tracked-download
/// reconciler treats an empty `*scryer_title_id` as absent, so the grab stays
/// unowned end to end and lands in Activity for a manual import.
fn unlinked_grab_title(release_title: &str, facet: MediaFacet, now: DateTime<Utc>) -> Title {
    Title {
        options: Default::default(),
        anime_facts: Default::default(),
        id: String::new(),
        library_id: String::new(),
        name: release_title.to_string(),
        facet,
        monitored: false,
        tags: Vec::new(),
        external_ids: Vec::new(),
        root_folder_id: String::new(),
        created_by: None,
        created_at: now,
        year: None,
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
        canonical_tags: Vec::new(),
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

/// Input-shape validation for a title subject. Unlike the one-shot
/// `searchReleases` resolver, a season alone is accepted: it searches the
/// whole season.
fn validate_interactive_search_subject_shape(
    series_movie_link_id: Option<&str>,
    season: Option<&str>,
    episode: Option<&str>,
) -> AppResult<()> {
    match (series_movie_link_id, season, episode) {
        (Some(_), None, None)
        | (None, Some(_), Some(_))
        | (None, Some(_), None)
        | (None, None, None) => Ok(()),
        (None, None, Some(_)) => Err(AppError::validation_refused(
            crate::error_reasons::catalog::EPISODE_SEARCHES_REQUIRE_SEASON,
            "episode searches require a season".to_string(),
        )),
        (Some(_), Some(_), _) | (Some(_), _, Some(_)) => Err(AppError::validation_refused(
            crate::error_reasons::catalog::SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE,
            "series movie searches cannot include season or episode".to_string(),
        )),
    }
}

#[cfg(test)]
mod subject_shape_tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn a_season_alone_is_a_whole_season_subject() {
        validate_interactive_search_subject_shape(None, Some("2"), None)
            .expect("season-only subject");
        validate_interactive_search_subject_shape(None, Some("2"), Some("5"))
            .expect("episode subject");
        validate_interactive_search_subject_shape(None, None, None).expect("title subject");
    }

    #[test]
    fn an_episode_without_a_season_is_rejected() {
        let error = validate_interactive_search_subject_shape(None, None, Some("5"))
            .expect_err("episode without season");
        assert_matches!(
            error,
            AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. },
            "{error:?}"
        );
    }

    #[test]
    fn a_series_movie_subject_rejects_a_season() {
        for (season, episode) in [(Some("1"), None), (Some("1"), Some("2")), (None, Some("2"))] {
            let error = validate_interactive_search_subject_shape(Some("link-1"), season, episode)
                .expect_err("series movie with season or episode");
            assert_matches!(
                error,
                AppError::Validation(_)
                    | AppError::ValidationRefused { .. }
                    | AppError::ValidationRefusedWithCount { .. },
                "{error:?}"
            );
        }
        validate_interactive_search_subject_shape(Some("link-1"), None, None)
            .expect("series movie subject");
    }
}

#[cfg(test)]
mod prefix_app_error_tests {
    use super::*;

    #[test]
    fn a_named_refusal_keeps_its_reason_behind_the_release_title() {
        let reason = crate::IndexerMonthlyQuotaReason::RequestLimitReached;
        let error = prefix_app_error(
            AppError::validation_refused(reason, "monthly request limit reached"),
            "Release.Title.2026.1080p",
        );
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::IndexerMonthlyQuotaReason::parse),
            Some(reason)
        );
        assert!(
            error.to_string().contains("Release.Title.2026.1080p"),
            "{error}"
        );
    }

    #[test]
    fn a_coded_temporary_failure_is_returned_unchanged() {
        let reason = crate::IndexerMonthlyQuotaReason::AccountingUnavailable;
        let error = prefix_app_error(
            AppError::temporary_unavailable_reason(reason, "usage could not be checked", None),
            "Release.Title.2026.1080p",
        );
        assert_eq!(crate::IndexerMonthlyQuotaReason::of(&error), Some(reason));
    }

    #[test]
    fn an_uncoded_failure_still_names_the_release() {
        let error = prefix_app_error(
            AppError::Validation("link expired".to_string()),
            "Release.Title.2026.1080p",
        );
        assert_eq!(error.validation_reason(), None);
        assert!(
            error
                .to_string()
                .contains("Release.Title.2026.1080p: link expired"),
            "{error}"
        );
    }
}
