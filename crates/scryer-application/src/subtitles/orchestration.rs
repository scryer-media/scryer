use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use chrono::Utc;
use tracing::{debug, info, warn};

use crate::domain_events::title_context_snapshot;
use crate::media::release_labels::resolve_release_labels_from_analysis;
use crate::normalize::normalize_imdb_id;
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::subtitles::provider::{
    SubtitleCommunityEntry, SubtitleFile, SubtitleMatch, SubtitleMediaKind, SubtitleProvider,
    SubtitleQuery,
};
use crate::subtitles::scoring::{
    SubtitleScoreKind, normalized_score_percent, percent_to_raw_threshold,
};
use crate::subtitles::search::SubtitleSearchOrchestrator;
use crate::subtitles::search_backoff::{self, SubtitleSearchBackoff, SubtitleSearchBackoffKey};
use crate::subtitles::sync;
use crate::subtitles::wanted::{EmbeddedSubtitlePolicy, SubtitleLanguagePref};
use crate::{
    AccountQuotaKey, AppError, AppResult, AppUseCase, EstimatedCost, JobKey, JobTriggerSource,
    ParsedReleaseMetadata, RateLimitCooldownAction, RateLimitSignal, SchedulerAdmission,
    SchedulerBatchRequest, SchedulerCandidate, SchedulerCandidateId, SchedulerFeedback,
    SchedulerFeedbackOutcome, SchedulerIntent, SchedulerLease, SchedulerOperation,
    SchedulerPluginKind, ScopedExternalId, SubtitleProviderClient, SubtitleProviderConfigUpdate,
    SubtitleSettings as AppSubtitleSettings, TitleMediaFile, parse_release_metadata,
};
use scryer_domain::{
    AnimeNumberingBridge, ExternalSubtitleSourceKind, MediaFacet, NumberingBridgeSource,
    StoredFacets, SubtitleBlocklistEntry, SubtitleDownload, SubtitleDownloadedEventData,
    SubtitleProviderConfig, SubtitleSearchFailedEventData, Title, User,
};
use scryer_outbound_http::{DestinationKey, HostKey};
use scryer_plugin_sdk::{
    SubtitleSyncAudioStreamMetadata, SubtitleSyncMediaMetadataSnapshot,
    SubtitleSyncSubtitleStreamMetadata,
};

const ON_IMPORT_SUBTITLE_SEARCH_CONCURRENCY_LIMIT: usize = 2;
static ON_IMPORT_SUBTITLE_SEARCH_LIMIT: LazyLock<Arc<tokio::sync::Semaphore>> =
    LazyLock::new(|| {
        Arc::new(tokio::sync::Semaphore::new(
            ON_IMPORT_SUBTITLE_SEARCH_CONCURRENCY_LIMIT,
        ))
    });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SubtitleAdmissionFailureMode {
    OmitProvider,
    ReturnTemporaryError,
}

/// Why an interactive subtitle search returned no results.
///
/// The interactive search is driven by a library user who holds Manage
/// Subtitles and never sees provider configuration, so provider readiness is
/// reported as a status rather than as an error naming the administrator's
/// setup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubtitleSearchStatus {
    /// Providers were searched; `results` carries what they returned.
    Ready,
    /// The administrator has configured no searchable subtitle provider.
    NoProviders,
    /// Providers are configured but none is usable right now.
    ProviderUnavailable,
    /// Subtitle handling is switched off for the whole instance.
    Disabled,
}

impl SubtitleSearchStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::NoProviders => "no_providers",
            Self::ProviderUnavailable => "provider_unavailable",
            Self::Disabled => "disabled",
        }
    }
}

/// Everything the interactive subtitle search modal needs, from one call.
#[derive(Clone, Debug)]
pub struct SubtitleSearchOutcome {
    pub status: SubtitleSearchStatus,
    /// The language actually searched: the requested one, else the
    /// administrator's preferred language.
    pub language: String,
    /// The administrator's configured wanted languages, for the picker.
    pub available_languages: Vec<String>,
    /// Empty unless `status` is [`SubtitleSearchStatus::Ready`].
    pub results: Vec<SubtitleMatch>,
}

/// The wanted languages of a profile, in profile order, each once.
fn configured_wanted_languages(wanted: &[SubtitleLanguagePref]) -> Vec<String> {
    let mut languages = Vec::with_capacity(wanted.len());
    for language in wanted {
        let code = language.code.trim();
        if code.is_empty() || languages.iter().any(|seen| seen == code) {
            continue;
        }
        languages.push(code.to_string());
    }
    languages
}

pub struct DownloadSubtitleForMediaFileRequest {
    pub media_file_id: String,
    pub provider_name: String,
    /// The provider configuration whose search found the subtitle, when the
    /// caller knows it.
    pub provider_config_id: Option<String>,
    pub provider_file_id: String,
    pub language: String,
    pub forced: bool,
    pub hearing_impaired: bool,
    pub score: Option<i32>,
    pub release_info: Option<String>,
    pub uploader: Option<String>,
    pub ai_translated: bool,
    pub machine_translated: bool,
}

pub struct ExternalSubtitleListing {
    pub download: SubtitleDownload,
    pub score_percent: Option<i32>,
}

#[derive(Clone)]
struct PluginSubtitleProviderAdapter {
    client: Arc<dyn SubtitleProviderClient>,
    config_id: String,
    provider_name: String,
    enabled_facets: StoredFacets,
    host_key: HostKey,
    destination_key: DestinationKey,
}

#[async_trait::async_trait]
impl SubtitleProvider for PluginSubtitleProviderAdapter {
    async fn search(&self, query: &SubtitleQuery) -> AppResult<Vec<SubtitleMatch>> {
        self.client.search(query).await
    }

    async fn download(&self, provider_file_id: &str) -> AppResult<SubtitleFile> {
        self.client.download(provider_file_id).await
    }

    fn name(&self) -> &str {
        self.provider_name.as_str()
    }
}

fn subtitle_scheduler_keys(config: &SubtitleProviderConfig) -> (HostKey, DestinationKey) {
    subtitle_config_host(config.config_json.as_str())
        .map(|host| (HostKey::from(host.clone()), DestinationKey::from(host)))
        .unwrap_or_else(|| {
            let fallback = format!("subtitle:{}:{}", config.provider_type, config.id);
            (
                HostKey::from(fallback.clone()),
                DestinationKey::from(fallback),
            )
        })
}

fn subtitle_config_host(config_json: &str) -> Option<String> {
    let value: serde_json::Value = scryer_codec::json::from_str(config_json).ok()?;
    let object = value.as_object()?;
    object.values().find_map(|value| {
        let raw = value.as_str()?.trim();
        let url = reqwest::Url::parse(raw).ok()?;
        url.host_str().map(|host| host.to_ascii_lowercase())
    })
}

async fn admit_subtitle_provider(
    app: &AppUseCase,
    provider: &PluginSubtitleProviderAdapter,
    intent: SchedulerIntent,
    operation: SchedulerOperation,
    failure_mode: SubtitleAdmissionFailureMode,
) -> AppResult<Option<SchedulerLease>> {
    let candidate_id = SchedulerCandidateId::new();
    let decision = app
        .services
        .integrations
        .upstream_scheduler
        .admit_batch(SchedulerBatchRequest {
            batch_id: format!("subtitle:{}:{}", provider.config_id, candidate_id),
            now: Utc::now(),
            candidates: vec![SchedulerCandidate {
                candidate_id,
                plugin_config_id: Some(provider.config_id.clone()),
                plugin_kind: SchedulerPluginKind::Subtitle,
                operation,
                intent,
                host_key: provider.host_key.clone(),
                destination_key: provider.destination_key.clone(),
                account_quota_key: Some(AccountQuotaKey::from(provider.config_id.clone())),
                rss_request_key: None,
                estimated_cost: EstimatedCost::ONE_API_CALL,
                expected_value: Default::default(),
                learning_context: None,
                deadline_at: None,
                freshness: None,
                cancel_token: tokio_util::sync::CancellationToken::new(),
            }],
        })
        .await?;

    match decision.decisions.into_iter().next() {
        Some(SchedulerAdmission::Admit { reason, lease, .. }) => {
            debug!(
                subtitle_provider = provider.name(),
                scheduler_reason = ?reason,
                "scheduler admitted subtitle provider"
            );
            Ok(Some(lease))
        }
        Some(SchedulerAdmission::Defer {
            reason,
            retry_after,
            ..
        }) => {
            info!(
                subtitle_provider = provider.name(),
                scheduler_reason = ?reason,
                retry_after_secs = retry_after.map(|delay| delay.as_secs()),
                "scheduler deferred subtitle provider"
            );
            if failure_mode == SubtitleAdmissionFailureMode::ReturnTemporaryError {
                let message = match retry_after {
                    Some(delay) if !delay.is_zero() => format!(
                        "subtitle provider '{}' is temporarily deferred by upstream scheduler ({reason:?}, retry after {}s)",
                        provider.name(),
                        delay.as_secs()
                    ),
                    _ => format!(
                        "subtitle provider '{}' is temporarily deferred by upstream scheduler ({reason:?})",
                        provider.name()
                    ),
                };
                return Err(AppError::temporary_unavailable(message, retry_after));
            }
            Ok(None)
        }
        Some(SchedulerAdmission::Skip { reason, .. }) => {
            info!(
                subtitle_provider = provider.name(),
                scheduler_reason = ?reason,
                "scheduler skipped subtitle provider"
            );
            if failure_mode == SubtitleAdmissionFailureMode::ReturnTemporaryError {
                return Err(AppError::temporary_unavailable(
                    format!(
                        "subtitle provider '{}' is unavailable by upstream scheduler ({reason:?})",
                        provider.name()
                    ),
                    None,
                ));
            }
            Ok(None)
        }
        None => Ok(None),
    }
}

async fn record_subtitle_scheduler_feedback(
    app: &AppUseCase,
    provider: &PluginSubtitleProviderAdapter,
    lease: Option<SchedulerLease>,
    outcome: SchedulerFeedbackOutcome,
    retry_after: Option<Duration>,
    cooldown_action: RateLimitCooldownAction,
) {
    if let Err(error) = app
        .services
        .integrations
        .upstream_scheduler
        .record_feedback(SchedulerFeedback {
            lease,
            host_key: provider.host_key.clone(),
            destination_key: provider.destination_key.clone(),
            account_quota_key: Some(AccountQuotaKey::from(provider.config_id.clone())),
            outcome,
            observed_api_current: None,
            observed_api_max: None,
            observed_grab_current: None,
            observed_grab_max: None,
            retry_after,
            cooldown_action,
            rss_last_seen_release_identity: None,
            rss_last_seen_release_published_at: None,
            rss_feed_result_count: None,
            rss_seen_release_identities: Vec::new(),
            rss_oldest_release_published_at: None,
            rss_stopped_at_page_ceiling: false,
            observed_at: Utc::now(),
        })
        .await
    {
        warn!(
            subtitle_provider = provider.name(),
            error = %error,
            "failed to record subtitle scheduler feedback"
        );
    }
}

fn subtitle_retry_after_from_error(error: &AppError) -> Option<Duration> {
    subtitle_rate_limit_signal_from_error(error).and_then(|signal| signal.retry_after)
}

fn subtitle_cooldown_action_from_error(error: &AppError) -> RateLimitCooldownAction {
    subtitle_rate_limit_signal_from_error(error)
        .map(|signal| signal.cooldown_action)
        .unwrap_or(RateLimitCooldownAction::None)
}

fn subtitle_scheduler_outcome_for_error(error: &AppError) -> SchedulerFeedbackOutcome {
    if subtitle_rate_limit_signal_from_error(error).is_some() {
        SchedulerFeedbackOutcome::RateLimited
    } else {
        SchedulerFeedbackOutcome::ProviderFailure
    }
}

fn subtitle_rate_limit_signal_from_error(error: &AppError) -> Option<RateLimitSignal> {
    RateLimitSignal::from_error(error)
}

/// What the runtime could assemble when asked for searchable subtitle providers.
///
/// Background paths (on-import search, the periodic cycle) want a hard error
/// they can log and skip on; the interactive search a library user drives wants
/// to tell that user *why* nothing is searchable without leaking provider
/// configuration, so it needs the reason separated from the failure.
enum RuntimeSubtitleProviders {
    Ready(Vec<PluginSubtitleProviderAdapter>),
    /// The administrator has configured no subtitle provider the runtime can
    /// search with.
    NoProviders(AppError),
    /// Providers are configured, but none could be instantiated right now
    /// (missing credential, plugin unavailable, host failure).
    Unavailable(AppError),
}

impl AppUseCase {
    /// Refuse a search no provider could answer: none is set up and turned on.
    /// One paused for a while after errors counts as set up.
    pub(crate) async fn ensure_subtitle_provider_set_up(&self) -> AppResult<()> {
        let integrations = &self.services.integrations;
        if let (Some(plugins), Some(configs)) = (
            integrations.subtitle_plugin_provider.available(),
            integrations.subtitle_provider_configs.available(),
        ) && configs.list(None).await?.iter().any(|config| {
            config.is_enabled && plugins.supports_catalog_search_for_provider(&config.provider_type)
        }) {
            return Ok(());
        }
        Err(no_enabled_subtitle_providers())
    }
}

fn no_enabled_subtitle_providers() -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::NoEnabledSubtitleProvidersNotConfigured,
        "no enabled subtitle providers are configured",
    )
}

async fn resolve_runtime_subtitle_providers(
    app: &AppUseCase,
) -> AppResult<RuntimeSubtitleProviders> {
    let Some(plugin_provider) = app
        .services
        .integrations
        .subtitle_plugin_provider
        .available()
    else {
        return Ok(RuntimeSubtitleProviders::NoProviders(AppError::Repository(
            "subtitle plugin provider is not configured".to_string(),
        )));
    };
    let Some(repo) = app
        .services
        .integrations
        .subtitle_provider_configs
        .available()
    else {
        return Ok(RuntimeSubtitleProviders::NoProviders(AppError::Repository(
            "subtitle provider config repository is not configured".to_string(),
        )));
    };

    let now = Utc::now();
    let configs = repo.list(None).await?;
    let enabled_configs = configs
        .into_iter()
        .filter(|config| config.is_enabled)
        .filter(|config| config.disabled_until.is_none_or(|until| until <= now))
        .filter(|config| {
            plugin_provider.supports_catalog_search_for_provider(&config.provider_type)
        })
        .collect::<Vec<_>>();

    if enabled_configs.is_empty() {
        return Ok(RuntimeSubtitleProviders::NoProviders(
            no_enabled_subtitle_providers(),
        ));
    }

    let mut providers = Vec::new();
    let mut first_error = None;
    for config in enabled_configs {
        match app.subtitle_provider_client_for_config(&config).await {
            Ok(client) => {
                let (host_key, destination_key) = subtitle_scheduler_keys(&config);
                providers.push(PluginSubtitleProviderAdapter {
                    client,
                    config_id: config.id,
                    provider_name: config.provider_type,
                    enabled_facets: config.enabled_facets,
                    host_key,
                    destination_key,
                })
            }
            Err(error) => {
                warn!(
                    subtitle_provider = config.name.as_str(),
                    provider_type = config.provider_type.as_str(),
                    error = %error,
                    "failed to instantiate subtitle provider config"
                );
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
    }

    if providers.is_empty() {
        return Ok(RuntimeSubtitleProviders::Unavailable(
            first_error.unwrap_or_else(|| {
                AppError::Repository(
                    "no enabled subtitle providers could be instantiated".to_string(),
                )
            }),
        ));
    }

    Ok(RuntimeSubtitleProviders::Ready(providers))
}

/// Provider set or a hard error, for the background paths that only log and skip.
async fn configured_runtime_subtitle_providers(
    app: &AppUseCase,
    _settings: &AppSubtitleSettings,
) -> AppResult<Vec<PluginSubtitleProviderAdapter>> {
    match resolve_runtime_subtitle_providers(app).await? {
        RuntimeSubtitleProviders::Ready(providers) => Ok(providers),
        RuntimeSubtitleProviders::NoProviders(error)
        | RuntimeSubtitleProviders::Unavailable(error) => Err(error),
    }
}

/// The provider to download through. A subtitle is fetched through the
/// configuration whose search found it, since two accounts of one provider
/// type can differ in credentials and quota. When that configuration is gone
/// or unusable, or the caller does not know it, the first usable
/// configuration of the provider type is used.
async fn runtime_subtitle_provider_for_download(
    app: &AppUseCase,
    _settings: &AppSubtitleSettings,
    provider_name: &str,
    provider_config_id: Option<&str>,
) -> AppResult<PluginSubtitleProviderAdapter> {
    let Some(plugin_provider) = app
        .services
        .integrations
        .subtitle_plugin_provider
        .available()
    else {
        return Err(AppError::Repository(
            "subtitle plugin provider is not configured".to_string(),
        ));
    };
    let now = Utc::now();
    if let Some(repo) = app
        .services
        .integrations
        .subtitle_provider_configs
        .available()
        && let Some(config) = {
            let usable = repo
                .list(Some(provider_name.trim().to_ascii_lowercase()))
                .await?
                .into_iter()
                .filter(|config| {
                    config.is_enabled
                        && config.disabled_until.is_none_or(|until| until <= now)
                        && plugin_provider
                            .supports_catalog_search_for_provider(&config.provider_type)
                })
                .collect::<Vec<_>>();
            preferred_subtitle_provider_config(usable, provider_config_id)
        }
    {
        return match app.subtitle_provider_client_for_config(&config).await {
            Ok(client) => {
                let (host_key, destination_key) = subtitle_scheduler_keys(&config);
                Ok(PluginSubtitleProviderAdapter {
                    client,
                    config_id: config.id,
                    provider_name: config.provider_type,
                    enabled_facets: config.enabled_facets,
                    host_key,
                    destination_key,
                })
            }
            Err(error) => Err(error),
        };
    }

    Err(AppError::not_found_reason(
        crate::SubtitleReason::SubtitleProviderNotNotFound,
        format!("subtitle provider '{provider_name}' is not configured"),
    ))
}

/// Where a download for `language` may be saved. Refuses when a recorded
/// subtitle Scryer did not download sits at any path the download could take,
/// and otherwise returns the recorded downloads, which the save may overwrite.
fn check_download_destination(
    recorded: &[SubtitleDownload],
    video_path: &Path,
    language: &str,
    forced: bool,
    hearing_impaired: bool,
) -> AppResult<Vec<PathBuf>> {
    // The save names the file with the language exactly as given.
    if !language.trim().is_empty() {
        for format in crate::subtitles::extraction::SUPPORTED_SUBTITLE_FORMATS {
            let candidate = crate::subtitles::download::build_subtitle_path(
                video_path,
                language,
                format,
                forced,
                hearing_impaired,
            );
            if recorded.iter().any(|row| {
                row.source_kind != ExternalSubtitleSourceKind::Downloaded
                    && stored_path_to_path_buf(&row.file_path) == candidate
            }) {
                return Err(crate::subtitles::download::existing_subtitle_refusal(
                    &candidate,
                ));
            }
        }
    }
    Ok(recorded
        .iter()
        .filter(|row| row.source_kind == ExternalSubtitleSourceKind::Downloaded)
        .map(|row| stored_path_to_path_buf(&row.file_path))
        .collect())
}

/// [`check_download_destination`], plus one look on disk at the `.srt` name,
/// the format providers serve most, so an unrecorded subtitle there is found
/// before the provider is asked for the file. Call it only when a download is
/// about to happen. The save still refuses an unrecorded file of any other
/// format.
async fn check_download_destination_on_disk(
    recorded: &[SubtitleDownload],
    video_path: &Path,
    language: &str,
    forced: bool,
    hearing_impaired: bool,
) -> AppResult<Vec<PathBuf>> {
    let replaceable =
        check_download_destination(recorded, video_path, language, forced, hearing_impaired)?;
    if !language.trim().is_empty() {
        let likely = crate::subtitles::download::build_subtitle_path(
            video_path,
            language,
            "srt",
            forced,
            hearing_impaired,
        );
        // A reading that fails for another reason is left to the save.
        if !replaceable.contains(&likely)
            && crate::disk::Disk::process()
                .fingerprint(&likely)
                .await
                .is_ok()
        {
            return Err(crate::subtitles::download::existing_subtitle_refusal(
                &likely,
            ));
        }
    }
    Ok(replaceable)
}

/// Whether `error` is the refusal to overwrite a subtitle Scryer did not
/// download. It is the outcome of the search, not a provider failure.
fn is_existing_subtitle_refusal(error: &AppError) -> bool {
    error
        .validation_reason()
        .and_then(crate::SubtitleReason::parse)
        == Some(crate::SubtitleReason::ExistingSubtitleNotDownloaded)
}

/// The configuration named by `provider_config_id` when it is among `usable`,
/// otherwise the first usable one.
fn preferred_subtitle_provider_config(
    mut usable: Vec<scryer_domain::SubtitleProviderConfig>,
    provider_config_id: Option<&str>,
) -> Option<scryer_domain::SubtitleProviderConfig> {
    let index = provider_config_id
        .and_then(|id| usable.iter().position(|config| config.id == id))
        .unwrap_or(0);
    (index < usable.len()).then(|| usable.swap_remove(index))
}

/// Consecutive failed searches after which a provider sits out the rest of a
/// subtitle search cycle. Kept small on purpose: a provider that failed three
/// searches in a row (a host timeout, a deferral, a hard error) nearly always
/// fails the rest, and every failed call can hold the cycle for up to the full
/// plugin deadline.
const SUBTITLE_PROVIDER_CIRCUIT_THRESHOLD: usize = 3;

/// A per-cycle circuit breaker over subtitle providers, keyed by config id.
///
/// Searches and downloads keep separate runs of failures, so a provider whose
/// searches answer but whose downloads keep failing (a download that runs into
/// the plugin deadline, say) still trips: a successful search does not excuse
/// a failing download. Any failed search counts, and so does any failure of
/// the provider's own download call except a not-found, which says the file is
/// gone rather than that the provider is unwell. A success resets that kind's
/// run. A provider whose circuit opens is not called again this cycle. One
/// that opened last cycle starts on probation: its first failure opens it
/// again at once, and its first success clears it.
#[derive(Debug, Default)]
struct SubtitleProviderCircuit {
    consecutive_failures: HashMap<String, usize>,
    consecutive_download_failures: HashMap<String, usize>,
    open: HashSet<String>,
    on_probation: HashSet<String>,
}

impl SubtitleProviderCircuit {
    fn with_probation(on_probation: HashSet<String>) -> Self {
        Self {
            on_probation,
            ..Self::default()
        }
    }

    fn is_open(&self, config_id: &str) -> bool {
        self.open.contains(config_id)
    }

    fn record_success(&mut self, config_id: &str) {
        self.consecutive_failures.remove(config_id);
        self.on_probation.remove(config_id);
    }

    fn record_download_success(&mut self, config_id: &str) {
        self.consecutive_download_failures.remove(config_id);
        self.on_probation.remove(config_id);
    }

    /// Count one failed search. Returns the run of failures when this one
    /// opened the circuit.
    fn record_failure(&mut self, config_id: &str) -> Option<usize> {
        self.count_failure(config_id, SubtitleProviderCall::Search)
    }

    /// Count one failed provider download. Returns the run of failures when
    /// this one opened the circuit.
    fn record_download_failure(&mut self, config_id: &str) -> Option<usize> {
        self.count_failure(config_id, SubtitleProviderCall::Download)
    }

    fn count_failure(&mut self, config_id: &str, call: SubtitleProviderCall) -> Option<usize> {
        if self.open.contains(config_id) {
            return None;
        }
        let runs = match call {
            SubtitleProviderCall::Search => &mut self.consecutive_failures,
            SubtitleProviderCall::Download => &mut self.consecutive_download_failures,
        };
        let failures = runs.entry(config_id.to_string()).or_default();
        *failures += 1;
        let threshold = if self.on_probation.contains(config_id) {
            1
        } else {
            SUBTITLE_PROVIDER_CIRCUIT_THRESHOLD
        };
        if *failures < threshold {
            return None;
        }
        let failures = *failures;
        self.open.insert(config_id.to_string());
        Some(failures)
    }

    /// The providers the next cycle tries only once: those open now, and
    /// those still on probation because this cycle never got to try them.
    fn into_probation(self) -> HashSet<String> {
        let mut probation = self.on_probation;
        probation.extend(self.open);
        probation
    }
}

#[derive(Clone, Copy, Debug)]
enum SubtitleProviderCall {
    Search,
    Download,
}

/// What a failed download in the search cycle says about the file it fetched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CycleDownloadFailure {
    /// The file is gone or cannot be used: the cycle skips it from here on.
    /// The provider itself is not blamed.
    FileUnusable,
    /// The provider's download call failed: it counts toward the provider's
    /// circuit.
    Provider,
    /// Anything else, such as writing next to the video: neither the file nor
    /// the provider is blamed.
    Other,
}

fn classify_cycle_download_failure(
    failure: &crate::subtitles::download::SubtitleDownloadFailure,
) -> CycleDownloadFailure {
    use crate::subtitles::download::SubtitleDownloadStage;
    match failure.stage {
        SubtitleDownloadStage::Provider if subtitle_file_not_found(&failure.error) => {
            CycleDownloadFailure::FileUnusable
        }
        SubtitleDownloadStage::Provider => CycleDownloadFailure::Provider,
        SubtitleDownloadStage::Extraction => match &failure.error {
            // The extractor read these bytes and could not use them (a missing
            // or unreadable archive member, a malformed archive, a password
            // none of the candidates opens). The same bytes fail the same way
            // for every episode that picks them again this cycle.
            AppError::ArchiveExtractionFailed { .. } | AppError::ArchivePasswordRequired { .. } => {
                CycleDownloadFailure::FileUnusable
            }
            _ => CycleDownloadFailure::Other,
        },
        SubtitleDownloadStage::Save => CycleDownloadFailure::Other,
    }
}

/// Whether a provider's download said the file no longer exists.
fn subtitle_file_not_found(error: &AppError) -> bool {
    if matches!(
        error,
        AppError::NotFound(_) | AppError::NotFoundReason { .. }
    ) {
        return true;
    }
    error.plugin_failure().is_some_and(|failure| {
        failure.reason
            == crate::PluginFailureReason::from_code(&scryer_plugin_sdk::PluginErrorCode::from(
                crate::plugin_codes::ITEM_NOT_FOUND,
            ))
    })
}

/// The stable reason a failed subtitle search is reported under.
fn subtitle_failure_reason_code(error: &AppError) -> &str {
    if let Some(failure) = error.plugin_failure() {
        return failure.reason.as_str();
    }
    match error {
        AppError::TemporaryUnavailable { .. } => "TEMPORARY_UNAVAILABLE",
        _ => "PROVIDER_ERROR",
    }
}

async fn search_all_subtitle_providers(
    app: &AppUseCase,
    providers: &[PluginSubtitleProviderAdapter],
    file_path: &Path,
    query: &SubtitleQuery,
    min_score: i32,
    circuit: Option<&mut SubtitleProviderCircuit>,
) -> AppResult<Vec<SubtitleMatch>> {
    search_subtitle_providers_reporting(app, providers, file_path, query, min_score, circuit)
        .await
        .map(|search| search.matches)
}

/// What one search across the providers returned.
struct SubtitleProviderSearch {
    matches: Vec<SubtitleMatch>,
    /// Every provider enabled for the query's facet was asked and answered.
    /// False when one was skipped (open circuit, scheduler deferral) or failed,
    /// or when none is enabled for the facet.
    every_provider_answered: bool,
}

async fn search_subtitle_providers_reporting(
    app: &AppUseCase,
    providers: &[PluginSubtitleProviderAdapter],
    file_path: &Path,
    query: &SubtitleQuery,
    min_score: i32,
    mut circuit: Option<&mut SubtitleProviderCircuit>,
) -> AppResult<SubtitleProviderSearch> {
    let facet_providers = providers
        .iter()
        .filter(|provider| provider_enabled_for_query_facet(provider, query.facet.as_deref()))
        .count();
    let filtered_providers = providers
        .iter()
        .filter(|provider| provider_enabled_for_query_facet(provider, query.facet.as_deref()))
        .filter(|provider| {
            circuit
                .as_deref()
                .is_none_or(|circuit| !circuit.is_open(&provider.config_id))
        })
        .cloned()
        .collect::<Vec<_>>();
    if filtered_providers.is_empty() {
        return Ok(SubtitleProviderSearch {
            matches: Vec::new(),
            every_provider_answered: false,
        });
    }
    let mut answered = 0usize;
    let mut merged = HashMap::<(String, String), SubtitleMatch>::new();
    let mut first_error = None;
    let concurrency_limit = subtitle_provider_search_concurrency_limit();
    let semaphore = Arc::new(tokio::sync::Semaphore::new(concurrency_limit));
    let mut tasks = tokio::task::JoinSet::new();
    let file_path = file_path.to_path_buf();

    for provider in filtered_providers {
        let Some(scheduler_lease) = admit_subtitle_provider(
            app,
            &provider,
            SchedulerIntent::SubtitleSearch,
            SchedulerOperation::Search,
            SubtitleAdmissionFailureMode::OmitProvider,
        )
        .await?
        else {
            first_error.get_or_insert_with(|| {
                AppError::temporary_unavailable("Subtitle providers deferred by scheduler", None)
            });
            continue;
        };
        let permit = Arc::clone(&semaphore)
            .acquire_owned()
            .await
            .map_err(|err| {
                AppError::Repository(format!("subtitle search semaphore closed: {err}"))
            })?;
        let task_file_path = file_path.clone();
        let task_query = query.clone();
        tasks.spawn(async move {
            let _permit = permit;
            let provider_config_id = provider.config_id.clone();
            let provider_name = provider.name().to_string();
            let feedback_provider = provider.clone();
            let orchestrator = SubtitleSearchOrchestrator::new(min_score);
            let result = orchestrator
                .search(&provider, &task_file_path, &task_query)
                .await;
            (
                provider_name,
                provider_config_id,
                feedback_provider,
                scheduler_lease,
                result,
            )
        });
    }

    while let Some(join_result) = tasks.join_next().await {
        let (provider_name, provider_config_id, provider, scheduler_lease, result) = join_result
            .map_err(|err| AppError::Repository(format!("subtitle provider task failed: {err}")))?;
        match result {
            Ok(results) => {
                answered += 1;
                record_subtitle_scheduler_feedback(
                    app,
                    &provider,
                    Some(scheduler_lease),
                    SchedulerFeedbackOutcome::Success,
                    None,
                    RateLimitCooldownAction::None,
                )
                .await;
                record_subtitle_provider_search_success(
                    app,
                    &provider_name,
                    Some(provider_config_id.as_str()),
                    results.len(),
                )
                .await;
                if let Some(circuit) = circuit.as_deref_mut() {
                    circuit.record_success(&provider_config_id);
                }
                for mut result in results {
                    result.provider_config_id = Some(provider_config_id.clone());
                    let key = (result.provider.clone(), result.provider_file_id.clone());
                    match merged.get(&key) {
                        Some(existing) if existing.score >= result.score => {}
                        _ => {
                            merged.insert(key, result);
                        }
                    }
                }
            }
            Err(error) => {
                let outcome = subtitle_scheduler_outcome_for_error(&error);
                let retry_after = subtitle_retry_after_from_error(&error);
                record_subtitle_scheduler_feedback(
                    app,
                    &provider,
                    Some(scheduler_lease),
                    outcome,
                    retry_after,
                    subtitle_cooldown_action_from_error(&error),
                )
                .await;
                record_subtitle_provider_search_failure(
                    app,
                    &provider_name,
                    Some(provider_config_id.as_str()),
                    &error,
                )
                .await;
                warn!(
                    subtitle_provider = provider_name.as_str(),
                    error = %error,
                    "subtitle provider search failed"
                );
                if let Some(failures) = circuit
                    .as_deref_mut()
                    .and_then(|circuit| circuit.record_failure(&provider_config_id))
                {
                    warn!(
                        subtitle_provider = provider_name.as_str(),
                        failures,
                        reason = subtitle_failure_reason_code(&error),
                        "subtitle provider keeps failing; skipping it for the rest of this cycle"
                    );
                }
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
    }

    if merged.is_empty()
        && let Some(error) = first_error
    {
        return Err(error);
    }

    let mut results = merged.into_values().collect::<Vec<_>>();
    results.sort_by_key(|result| std::cmp::Reverse(result.score));
    Ok(SubtitleProviderSearch {
        matches: results,
        every_provider_answered: answered == facet_providers,
    })
}

async fn record_subtitle_provider_search_success(
    app: &AppUseCase,
    provider_name: &str,
    config_id: Option<&str>,
    result_count: usize,
) {
    let Some(config_id) = config_id else {
        return;
    };
    let Some(repo) = app
        .services
        .integrations
        .subtitle_provider_configs
        .available()
    else {
        return;
    };
    let status = format!("Last search: {result_count} result(s)");
    if let Err(error) = repo
        .update(SubtitleProviderConfigUpdate {
            id: config_id.to_string(),
            last_health_status: Some(status),
            last_error: Some(None),
            last_error_at: Some(None),
            ..Default::default()
        })
        .await
    {
        warn!(
            subtitle_provider = provider_name,
            error = %error,
            "failed to update subtitle provider search status"
        );
    }
}

async fn record_subtitle_provider_search_failure(
    app: &AppUseCase,
    provider_name: &str,
    config_id: Option<&str>,
    error: &AppError,
) {
    let Some(config_id) = config_id else {
        return;
    };
    let Some(repo) = app
        .services
        .integrations
        .subtitle_provider_configs
        .available()
    else {
        return;
    };
    if let Err(update_error) = repo
        .update(SubtitleProviderConfigUpdate {
            id: config_id.to_string(),
            last_health_status: Some("Last search failed".to_string()),
            last_error: Some(Some(error.to_string())),
            last_error_at: Some(Some(Utc::now())),
            ..Default::default()
        })
        .await
    {
        warn!(
            subtitle_provider = provider_name,
            error = %update_error,
            "failed to update subtitle provider search failure status"
        );
    }
}

fn provider_enabled_for_query_facet(
    provider: &PluginSubtitleProviderAdapter,
    query_facet: Option<&str>,
) -> bool {
    let Some(query_facet) = query_facet.map(str::trim).filter(|value| !value.is_empty()) else {
        return true;
    };
    MediaFacet::parse(query_facet).is_some_and(|facet| provider.enabled_facets.names(&facet))
}

fn subtitle_provider_search_concurrency_limit() -> usize {
    4
}

impl AppUseCase {
    pub async fn list_external_subtitles_for_title(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Vec<ExternalSubtitleListing>> {
        let title = self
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
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::View,
        )
        .await?;
        // The listing stays on View so Manage Subtitles holders can act on
        // it, but where the sidecar lives on disk is privileged.
        let privileged = self
            .has_privileged_library_access(actor, &title.library_id)
            .await?;
        let score_kind = subtitle_score_kind(subtitle_media_kind(&title));
        let downloads = self
            .services
            .workflow
            .subtitle_downloads
            .list_for_title(title_id)
            .await?;
        Ok(downloads
            .into_iter()
            .map(|mut download| {
                if !privileged {
                    download.file_path =
                        crate::types::file_name_only(&download.file_path).to_string();
                }
                ExternalSubtitleListing {
                    score_percent: download
                        .score
                        .map(|score| normalized_score_percent(score_kind, score)),
                    download,
                }
            })
            .collect())
    }

    pub async fn list_external_subtitle_blocklist_for_media_file(
        &self,
        actor: &User,
        media_file_id: &str,
    ) -> AppResult<Vec<SubtitleBlocklistEntry>> {
        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_summary_by_id(media_file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SubtitleReason::MediaFileNotFound,
                    "media file not found".to_string(),
                )
            })?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&media_file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", media_file.title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::View,
        )
        .await?;
        self.services
            .workflow
            .subtitle_downloads
            .list_blocklist_for_media_file(media_file_id)
            .await
    }

    /// Interactive subtitle search for one media file.
    ///
    /// Self-contained by design: holding Manage Subtitles on the file's library
    /// is the only entitlement, and the server resolves settings, provider
    /// readiness, the preferred language, and the blocklist itself so the
    /// caller never needs a settings or provider query. `language = None` means
    /// "use the administrator's preferred language".
    pub async fn search_subtitles_for_media_file(
        &self,
        actor: &User,
        media_file_id: &str,
        language: Option<&str>,
    ) -> AppResult<SubtitleSearchOutcome> {
        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(media_file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SubtitleReason::MediaFileNotFound,
                    "media file not found".to_string(),
                )
            })?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&media_file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", media_file.title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageSubtitles,
        )
        .await?;
        let settings = self.subtitle_settings().await?;

        let available_languages = configured_wanted_languages(
            &self.subtitle_profile_for_title(&title).await?.languages(),
        );
        let language = language
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| {
                available_languages
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "eng".to_string())
            });

        if !settings.enabled {
            return Ok(SubtitleSearchOutcome {
                status: SubtitleSearchStatus::Disabled,
                language,
                available_languages,
                results: Vec::new(),
            });
        }

        let providers = match resolve_runtime_subtitle_providers(self).await? {
            RuntimeSubtitleProviders::Ready(providers) => providers,
            RuntimeSubtitleProviders::NoProviders(error) => {
                debug!(error = %error, media_file_id, "no subtitle provider to search");
                return Ok(SubtitleSearchOutcome {
                    status: SubtitleSearchStatus::NoProviders,
                    language,
                    available_languages,
                    results: Vec::new(),
                });
            }
            RuntimeSubtitleProviders::Unavailable(error) => {
                warn!(error = %error, media_file_id, "no subtitle provider is usable right now");
                return Ok(SubtitleSearchOutcome {
                    status: SubtitleSearchStatus::ProviderUnavailable,
                    language,
                    available_languages,
                    results: Vec::new(),
                });
            }
        };

        let languages = vec![language.clone()];
        let mut media_file = media_file;
        media_file.episode_id = subtitle_episode_id(self, &media_file, None).await?;
        let episode_context = media_file_episode_context(self, &title, &media_file).await;
        let query = build_subtitle_query(
            &title,
            &media_file,
            &episode_context,
            &languages,
            None,
            settings.include_ai_translated,
            settings.include_machine_translated,
        );

        let results = search_all_subtitle_providers(
            self,
            &providers,
            &stored_path_to_path_buf(&media_file.file_path),
            &query,
            0,
            None,
        )
        .await?;

        // One read of this file's blocklist, not one per result. A failed read
        // hides nothing, as a failed per-result check did.
        let blocklist = if results.is_empty() {
            Vec::new()
        } else {
            self.services
                .workflow
                .subtitle_downloads
                .list_blocklist_for_media_file(media_file_id)
                .await
                .unwrap_or_default()
        };
        let blocklisted: std::collections::HashSet<(&str, &str)> = blocklist
            .iter()
            .map(|entry| (entry.provider.as_str(), entry.provider_file_id.as_str()))
            .collect();
        let filtered: Vec<_> = results
            .into_iter()
            .filter(|result| {
                !blocklisted.contains(&(result.provider.as_str(), result.provider_file_id.as_str()))
            })
            .collect();

        Ok(SubtitleSearchOutcome {
            status: SubtitleSearchStatus::Ready,
            language,
            available_languages,
            results: filtered,
        })
    }

    pub async fn download_subtitle_for_media_file(
        &self,
        actor: &User,
        request: DownloadSubtitleForMediaFileRequest,
    ) -> AppResult<()> {
        let DownloadSubtitleForMediaFileRequest {
            media_file_id,
            provider_name,
            provider_config_id,
            provider_file_id,
            language,
            forced,
            hearing_impaired,
            score,
            release_info,
            uploader,
            ai_translated,
            machine_translated,
        } = request;

        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&media_file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SubtitleReason::MediaFileNotFound,
                    "media file not found".to_string(),
                )
            })?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&media_file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SubtitleReason::TitleNotFound,
                    "title not found".to_string(),
                )
            })?;
        // Downloading a subtitle is a library action, not an instance-settings
        // action: catalog administrators still pass through the app-permission
        // override in `effective_library_permission`.
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageSubtitles,
        )
        .await?;
        let mut media_file = media_file;
        media_file.episode_id = subtitle_episode_id(self, &media_file, None).await?;
        let settings = self.subtitle_settings().await?;
        let file_path = stored_path_to_path_buf(&media_file.file_path);
        // A subtitle the operator placed (or another tool wrote) where this
        // download would land is never overwritten. The recorded sidecars and
        // the likely file name answer that before the provider is asked for
        // the file; the write itself still refuses any unrecorded file.
        let recorded = self
            .services
            .workflow
            .subtitle_downloads
            .list_for_media_file(&media_file.id)
            .await?;
        let replaceable_paths = check_download_destination_on_disk(
            &recorded,
            &file_path,
            &language,
            forced,
            hearing_impaired,
        )
        .await?;
        let provider = runtime_subtitle_provider_for_download(
            self,
            &settings,
            &provider_name,
            provider_config_id.as_deref(),
        )
        .await?;
        let Some(scheduler_lease) = admit_subtitle_provider(
            self,
            &provider,
            SchedulerIntent::SubtitleDownload,
            SchedulerOperation::Download,
            SubtitleAdmissionFailureMode::ReturnTemporaryError,
        )
        .await?
        else {
            return Err(AppError::Repository(format!(
                "subtitle provider '{provider_name}' was deferred by upstream scheduler"
            )));
        };

        let episode_context = media_file_episode_context(self, &title, &media_file).await;
        let download_result = crate::subtitles::download::download_and_save_with_selection(
            &provider,
            &provider_file_id,
            file_path.as_path(),
            &language,
            forced,
            hearing_impaired,
            crate::subtitles::download::SubtitleDownloadSelection {
                season: episode_context.season,
                episode: episode_context.episode,
                absolute_episode: episode_context.absolute_episode,
                community_season: episode_context
                    .community_entry
                    .as_ref()
                    .map(|entry| entry.season),
                community_episode: episode_context
                    .community_entry
                    .as_ref()
                    .map(|entry| entry.episode),
                archive_provider: self
                    .services
                    .integrations
                    .archive_extractor_plugin_provider
                    .available()
                    .cloned(),
                replaceable_paths,
                cleaner: download_cleaner(self, &settings, &language),
            },
        )
        .await;
        match &download_result {
            Ok(_) => {
                record_subtitle_scheduler_feedback(
                    self,
                    &provider,
                    Some(scheduler_lease),
                    SchedulerFeedbackOutcome::Success,
                    None,
                    RateLimitCooldownAction::None,
                )
                .await;
            }
            // The provider answered; the destination refused the file.
            Err(error) if is_existing_subtitle_refusal(error) => {
                record_subtitle_scheduler_feedback(
                    self,
                    &provider,
                    Some(scheduler_lease),
                    SchedulerFeedbackOutcome::Success,
                    None,
                    RateLimitCooldownAction::None,
                )
                .await;
            }
            Err(error) => {
                record_subtitle_scheduler_feedback(
                    self,
                    &provider,
                    Some(scheduler_lease),
                    subtitle_scheduler_outcome_for_error(error),
                    subtitle_retry_after_from_error(error),
                    subtitle_cooldown_action_from_error(error),
                )
                .await;
            }
        }
        let (dest_path, _) = download_result?;

        let record = SubtitleDownload {
            id: scryer_domain::Id::new().0,
            media_file_id: media_file.id.clone(),
            title_id: media_file.title_id.clone(),
            episode_id: media_file.episode_id.clone(),
            source_kind: ExternalSubtitleSourceKind::Downloaded,
            language,
            provider: Some(provider_name),
            provider_file_id: Some(provider_file_id),
            file_path: path_to_stored_string(&dest_path),
            score,
            hearing_impaired,
            forced,
            ai_translated,
            machine_translated,
            uploader,
            release_info,
            synced: false,
            downloaded_at: chrono::Utc::now().to_rfc3339(),
        };
        self.services
            .workflow
            .subtitle_downloads
            .insert(&record)
            .await?;
        // The file this download overwrote was an earlier download; its
        // record now describes the new file's path twice. Keep only the new
        // record. A path holds one subtitle, so this is at most one row.
        for superseded in recorded.iter().filter(|row| {
            row.source_kind == ExternalSubtitleSourceKind::Downloaded
                && row.file_path == record.file_path
        }) {
            self.services
                .workflow
                .subtitle_downloads
                .delete(&superseded.id)
                .await?;
        }

        let sync_result = maybe_sync_downloaded_subtitle(
            self,
            read_subtitle_sync_settings(&settings),
            subtitle_media_kind(&title),
            file_path.as_path(),
            &media_file.id,
            &dest_path,
            Some(&record.id),
            score,
            forced,
        )
        .await;

        info!(
            media_file_id = %media_file.id,
            subtitle_download_id = %record.id,
            sync_summary = %sync_summary_suffix(sync_result.as_ref()),
            "manual subtitle download completed"
        );
        self.emit_subtitle_downloaded_event(
            Some(actor),
            &title,
            subtitle_downloaded_event_data(
                &title,
                media_file.id.as_str(),
                media_file.episode_id.as_deref(),
                &dest_path,
                record.language.clone(),
                record.provider.clone().unwrap_or_default(),
                sync_result.as_ref(),
            ),
        )
        .await;

        Ok(())
    }

    /// One automatic subtitle cycle. Returns whether any file was due.
    pub(crate) async fn run_subtitle_search_job(&self) -> AppResult<bool> {
        run_subtitle_search_cycle(self).await
    }
}

/// Background subtitle poller — searches for missing subtitles on a schedule.
pub async fn start_background_subtitle_poller(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
) {
    info!("background subtitle poller started");
    // Before the first search, so it sees the files as they should be.
    app.settle_interrupted_file_swaps().await;
    let mut settings_changed = app.runtime.events.settings_changed_broadcast.subscribe();
    let mut settings = load_poller_settings(&app).await;
    let mut next_trigger_source = if settings.as_ref().is_some_and(|current| current.enabled) {
        JobTriggerSource::ScheduledStartup
    } else {
        JobTriggerSource::ScheduledInterval
    };
    let mut next_run_at =
        schedule_subtitle_poller(&app, settings.as_ref(), next_trigger_source).await;
    let services = app.runtime.jobs.service_tracker.clone();
    services.register(crate::ServiceKey::SubtitleSchedule);
    services.set_next_wake(crate::ServiceKey::SubtitleSchedule, next_run_at);

    loop {
        if let Some(when) = next_run_at {
            let delay = when
                .signed_duration_since(Utc::now())
                .to_std()
                .unwrap_or_default();
            tokio::select! {
                _ = token.cancelled() => {
                    info!("subtitle poller shutting down");
                    app.clear_job_next_run_at(JobKey::SubtitleSearch).await;
                    return;
                }
                changed = settings_changed.recv() => {
                    if !should_reload_subtitle_poller(changed) {
                        continue;
                    }
                    let was_enabled = settings.as_ref().is_some_and(|current| current.enabled);
                    settings = load_poller_settings(&app).await;
                    next_trigger_source = if settings.as_ref().is_some_and(|current| current.enabled) && !was_enabled {
                        JobTriggerSource::ScheduledStartup
                    } else {
                        JobTriggerSource::ScheduledInterval
                    };
                    next_run_at = schedule_subtitle_poller(&app, settings.as_ref(), next_trigger_source).await;
                    services.set_next_wake(crate::ServiceKey::SubtitleSchedule, next_run_at);
                }
                _ = tokio::time::sleep(delay) => {
                    services.busy(crate::ServiceKey::SubtitleSchedule);
                    match app
                        .run_scheduled_job_now(JobKey::SubtitleSearch, next_trigger_source)
                        .await
                    {
                        Ok(()) => services.finished(crate::ServiceKey::SubtitleSchedule, None),
                        Err(err) => {
                            warn!(error = %err, "subtitle search cycle failed");
                            services.failing(crate::ServiceKey::SubtitleSchedule, &err.to_string(), None);
                        }
                    }
                    settings = load_poller_settings(&app).await;
                    next_trigger_source = JobTriggerSource::ScheduledInterval;
                    next_run_at = schedule_subtitle_poller(&app, settings.as_ref(), next_trigger_source).await;
                    services.set_next_wake(crate::ServiceKey::SubtitleSchedule, next_run_at);
                }
            }
        } else {
            tokio::select! {
                _ = token.cancelled() => {
                    info!("subtitle poller shutting down");
                    app.clear_job_next_run_at(JobKey::SubtitleSearch).await;
                    return;
                }
                changed = settings_changed.recv() => {
                    if !should_reload_subtitle_poller(changed) {
                        continue;
                    }
                    let was_enabled = settings.as_ref().is_some_and(|current| current.enabled);
                    settings = load_poller_settings(&app).await;
                    next_trigger_source = if settings.as_ref().is_some_and(|current| current.enabled) && !was_enabled {
                        JobTriggerSource::ScheduledStartup
                    } else {
                        JobTriggerSource::ScheduledInterval
                    };
                    next_run_at = schedule_subtitle_poller(&app, settings.as_ref(), next_trigger_source).await;
                    services.set_next_wake(crate::ServiceKey::SubtitleSchedule, next_run_at);
                }
            }
        }
    }
}

/// What started a subtitle search for one file without an operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleFileSearchTrigger {
    /// An import, when `subtitles.auto_download_on_import` is on. It follows
    /// the scheduled search: disabled facets and unmonitored items are left
    /// alone.
    Import,
    /// A lifecycle rule whose action asks for subtitles. The rule chose the
    /// files, so monitoring does not narrow them. A disabled facet is still
    /// left alone.
    LifecycleRule,
}

/// Spawn a fire-and-forget subtitle search for one file.
pub fn spawn_subtitle_search_for_file(
    app: AppUseCase,
    title_id: String,
    media_file_id: String,
    trigger: SubtitleFileSearchTrigger,
) {
    app.restore_coordinator().clone().spawn_task(async move {
        let permit = match Arc::clone(&ON_IMPORT_SUBTITLE_SEARCH_LIMIT)
            .acquire_owned()
            .await
        {
            Ok(permit) => permit,
            Err(err) => {
                warn!(error = %err, title_id, media_file_id, "on-import subtitle search limiter closed");
                return;
            }
        };
        let _permit = permit;
        if let Err(err) =
            run_subtitle_search_for_file(&app, &title_id, &media_file_id, trigger).await
        {
            warn!(error = %err, title_id, media_file_id, ?trigger, "subtitle search for file failed");
        }
    });
}

fn is_series_title(title: &scryer_domain::Title) -> bool {
    crate::facet_definition(&title.facet).has_episodes
}

fn subtitle_media_kind(title: &scryer_domain::Title) -> SubtitleMediaKind {
    if is_series_title(title) {
        SubtitleMediaKind::Episode
    } else {
        SubtitleMediaKind::Movie
    }
}

fn title_imdb_ids(
    title: &Title,
    preferred_release: Option<&ParsedReleaseMetadata>,
) -> (Option<String>, Option<String>) {
    let imdb_id = title
        .external_ids
        .iter()
        .find(|external_id| external_id.source.eq_ignore_ascii_case("imdb"))
        .and_then(|external_id| normalize_imdb_id(&external_id.value))
        .or_else(|| title.imdb_id.as_deref().and_then(normalize_imdb_id));

    if is_series_title(title) {
        (None, imdb_id)
    } else {
        (
            imdb_id.or_else(|| preferred_release.and_then(|release| release.imdb_id.clone())),
            None,
        )
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct SubtitleEpisodeContext {
    season: Option<i32>,
    episode: Option<i32>,
    absolute_episode: Option<i32>,
    community_entry: Option<SubtitleCommunityEntry>,
    external_ids: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Copy)]
struct SubtitleSyncSettings {
    enabled: bool,
    threshold_series: i32,
    threshold_movie: i32,
    max_offset_seconds: i64,
}

impl SubtitleSyncSettings {
    fn threshold_for(self, media_kind: SubtitleMediaKind) -> i32 {
        let kind = subtitle_score_kind(media_kind);
        let percent = match media_kind {
            SubtitleMediaKind::Episode => self.threshold_series,
            SubtitleMediaKind::Movie => self.threshold_movie,
        };
        percent_to_raw_threshold(kind, percent)
    }
}

fn subtitle_score_kind(media_kind: SubtitleMediaKind) -> SubtitleScoreKind {
    match media_kind {
        SubtitleMediaKind::Episode => SubtitleScoreKind::Episode,
        SubtitleMediaKind::Movie => SubtitleScoreKind::Movie,
    }
}

fn subtitle_minimum_raw_score(media_kind: SubtitleMediaKind, series: i32, movie: i32) -> i32 {
    let percent = match media_kind {
        SubtitleMediaKind::Episode => series,
        SubtitleMediaKind::Movie => movie,
    };
    percent_to_raw_threshold(subtitle_score_kind(media_kind), percent)
}

fn read_subtitle_sync_settings(settings: &AppSubtitleSettings) -> SubtitleSyncSettings {
    SubtitleSyncSettings {
        enabled: settings.sync_enabled,
        threshold_series: settings.sync_threshold_series,
        threshold_movie: settings.sync_threshold_movie,
        max_offset_seconds: settings.sync_max_offset_seconds as i64,
    }
}

/// What an automatic sync aligns against besides the audio: the best other
/// recorded subtitle of the video, or else the video's own text subtitle
/// track.
/// The cleanup plugin for a download in `language`, when the operator turned
/// on cleaning downloads and a plugin has rules for it.
fn download_cleaner(
    app: &AppUseCase,
    settings: &AppSubtitleSettings,
    language: &str,
) -> Option<Arc<dyn crate::SubtitleProviderClient>> {
    if !settings.clean_downloaded_subtitles {
        return None;
    }
    let language = crate::subtitles::normalize_subtitle_language_code(language)?;
    app.services
        .integrations
        .subtitle_plugin_provider
        .available()?
        .text_cleanup_client(&language)
}

/// Whether subtitle stream `ordinal` of the media file is a text track of a
/// Matroska file, which the sync can read as a reference.
pub(crate) fn is_embedded_text_reference(media_file: &TitleMediaFile, ordinal: usize) -> bool {
    let matroska = match media_file.container_format.as_deref() {
        Some(format) => {
            let format = format.to_ascii_lowercase();
            format.contains("matroska") || format == "webm" || format == "mkv"
        }
        None => Path::new(&media_file.file_path)
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("mkv") || extension.eq_ignore_ascii_case("webm")
            }),
    };
    matroska
        && media_file
            .subtitle_streams
            .get(ordinal)
            .and_then(|stream| stream.codec.as_deref())
            .is_some_and(|codec| {
                matches!(
                    codec.to_ascii_lowercase().as_str(),
                    "subrip" | "srt" | "ass" | "ssa" | "webvtt" | "text"
                )
            })
}

async fn reference_subtitle_path_for_sync(
    app: &AppUseCase,
    media_file_id: &str,
    subtitle_path: &Path,
    download_id: Option<&str>,
) -> Option<PathBuf> {
    let mut candidates = app
        .services
        .workflow
        .subtitle_downloads
        .list_for_media_file(media_file_id)
        .await
        .ok()?
        .into_iter()
        .filter(|record| download_id != Some(record.id.as_str()))
        .filter(|record| !record.forced)
        .filter_map(|record| {
            let path = stored_path_to_path_buf(&record.file_path);
            if same_filesystem_path(&path, subtitle_path)
                || crate::disk::Disk::process().follow_blocking(&path).exists() != Some(true)
                || !is_supported_reference_subtitle_path(&path)
            {
                return None;
            }
            Some((record, path))
        })
        .collect::<Vec<_>>();

    candidates.sort_by(|(left, _), (right, _)| {
        right
            .synced
            .cmp(&left.synced)
            .then_with(|| {
                right
                    .score
                    .unwrap_or(i32::MIN)
                    .cmp(&left.score.unwrap_or(i32::MIN))
            })
            .then_with(|| right.downloaded_at.cmp(&left.downloaded_at))
    });

    candidates.into_iter().map(|(_, path)| path).next()
}

fn is_supported_reference_subtitle_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map_or_default(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "srt" | "vtt" | "ass" | "ssa"
            )
        })
}

fn same_filesystem_path(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    let disk = crate::disk::Disk::process();
    match (
        disk.canonicalize_blocking(left),
        disk.canonicalize_blocking(right),
    ) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

async fn load_poller_settings(app: &AppUseCase) -> Option<AppSubtitleSettings> {
    match app.subtitle_settings().await {
        Ok(settings) => Some(settings),
        Err(err) => {
            warn!(error = %err, "failed to load subtitle settings");
            None
        }
    }
}

async fn schedule_subtitle_poller(
    app: &AppUseCase,
    settings: Option<&AppSubtitleSettings>,
    trigger_source: JobTriggerSource,
) -> Option<chrono::DateTime<Utc>> {
    let settings = match settings {
        Some(settings) if settings.enabled => settings,
        _ => {
            debug!("subtitle poller idle");
            app.clear_job_next_run_at(JobKey::SubtitleSearch).await;
            return None;
        }
    };

    let next_run_at = match trigger_source {
        JobTriggerSource::ScheduledStartup => Utc::now() + chrono::Duration::seconds(120),
        _ => Utc::now() + chrono::Duration::hours(settings.search_interval_hours.max(1) as i64),
    };
    app.advertise_job_next_run_at(JobKey::SubtitleSearch, next_run_at)
        .await;
    Some(next_run_at)
}

fn should_reload_subtitle_poller(
    changed: Result<Vec<String>, tokio::sync::broadcast::error::RecvError>,
) -> bool {
    match changed {
        Ok(keys) => keys.iter().any(|key| key.starts_with("subtitles.")),
        Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
            debug!(skipped, "subtitle poller lagged settings updates");
            true
        }
        Err(tokio::sync::broadcast::error::RecvError::Closed) => false,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "subtitle sync needs the full media, policy, and download context for one operation"
)]
async fn maybe_sync_downloaded_subtitle(
    app: &AppUseCase,
    sync_settings: SubtitleSyncSettings,
    media_kind: SubtitleMediaKind,
    video_path: &Path,
    media_file_id: &str,
    subtitle_path: &Path,
    download_id: Option<&str>,
    score: Option<i32>,
    forced: bool,
) -> Option<sync::SyncResult> {
    let policy = sync::SyncPolicy {
        enabled: sync_settings.enabled,
        forced,
        score,
        threshold: Some(sync_settings.threshold_for(media_kind)),
        max_offset_seconds: sync_settings.max_offset_seconds,
    };

    let subtitle_plugin_provider = app
        .services
        .integrations
        .subtitle_plugin_provider
        .available();
    let subtitle_sync_client =
        subtitle_plugin_provider.and_then(|provider| provider.subtitle_sync_client());
    let plugin_installed = subtitle_plugin_provider.is_some_and(|provider| {
        provider
            .available_provider_types()
            .iter()
            .any(|provider_type| provider_type == "enhanced-subtitle-sync")
    });
    // Read only for a sync that is going to run.
    let runs = subtitle_sync_client.is_some() && sync::policy_skip_reason(policy).is_none();
    let (reference, media_metadata) = if runs {
        let media_file = load_sync_media_file(app, media_file_id).await;
        (
            // The automatic sync uses only an external reference file. An
            // embedded track is read only when an operator chooses it.
            reference_subtitle_path_for_sync(app, media_file_id, subtitle_path, download_id)
                .await
                .map(sync::SyncReference::File),
            media_file
                .as_ref()
                .map(media_file_to_subtitle_sync_metadata),
        )
    } else {
        (None, None)
    };

    match sync::sync_subtitle_with_policy_and_plugin_sync(
        video_path,
        subtitle_path,
        policy,
        subtitle_sync_client,
        plugin_installed,
        reference,
        media_metadata,
    )
    .await
    {
        Ok(result) => {
            if result.applied
                && let Some(id) = download_id
                && let Err(err) = app
                    .services
                    .workflow
                    .subtitle_downloads
                    .set_synced(id, true)
                    .await
            {
                warn!(error = %err, download_id = id, "failed to persist subtitle sync status");
            }

            if result.applied {
                info!(
                    offset_ms = result.offset_ms,
                    consistency_ratio = result.consistency_ratio,
                    nosplit_score = result.nosplit_score,
                    split_score = result.split_score,
                    path = %subtitle_path.display(),
                    "subtitle timing synced"
                );
            } else {
                debug!(
                    reason = ?result.skipped_reason,
                    score,
                    path = %subtitle_path.display(),
                    "subtitle sync skipped"
                );
            }

            Some(result)
        }
        Err(err) => {
            warn!(error = %err, path = %subtitle_path.display(), "subtitle sync failed (non-fatal)");
            None
        }
    }
}

async fn load_sync_media_file(app: &AppUseCase, media_file_id: &str) -> Option<TitleMediaFile> {
    match app
        .services
        .library
        .media_files
        .get_media_file_by_id(media_file_id)
        .await
    {
        Ok(Some(media_file)) => Some(media_file),
        Ok(None) => {
            debug!(
                media_file_id,
                "subtitle sync metadata unavailable: media file row not found"
            );
            None
        }
        Err(error) => {
            debug!(
                media_file_id,
                error = %error,
                "subtitle sync metadata unavailable: failed to load media file row"
            );
            None
        }
    }
}

pub(super) fn media_file_to_subtitle_sync_metadata(
    media_file: &TitleMediaFile,
) -> SubtitleSyncMediaMetadataSnapshot {
    SubtitleSyncMediaMetadataSnapshot {
        analysis_source: "scryer_import".to_string(),
        container_format: media_file.container_format.clone(),
        duration_seconds: media_file.duration_seconds,
        video_codec: media_file.video_codec.as_ref().map(ToString::to_string),
        video_width: media_file.video_width,
        video_height: media_file.video_height,
        video_bitrate_kbps: media_file.video_bitrate_kbps,
        video_bit_depth: media_file.video_bit_depth,
        video_hdr_format: media_file.video_hdr_format.clone(),
        video_frame_rate: media_file.video_frame_rate.clone(),
        video_profile: media_file.video_profile.clone(),
        audio_codec: media_file.audio_codec.clone(),
        audio_profile: media_file.audio_profile.clone(),
        audio_channels: media_file.audio_channels,
        audio_bitrate_kbps: media_file.audio_bitrate_kbps,
        audio_languages: media_file.audio_languages.clone(),
        audio_streams: media_file
            .audio_streams
            .iter()
            .enumerate()
            .map(|(index, stream)| SubtitleSyncAudioStreamMetadata {
                index: index as u32,
                codec: stream.codec.clone(),
                profile: stream.profile.clone(),
                channels: stream.channels,
                language: stream.language.clone(),
                name: stream.name.clone(),
                bitrate_kbps: stream.bitrate_kbps,
            })
            .collect(),
        subtitle_languages: media_file.subtitle_languages.clone(),
        subtitle_codecs: media_file.subtitle_codecs.clone(),
        subtitle_streams: media_file
            .subtitle_streams
            .iter()
            .enumerate()
            .map(|(index, stream)| SubtitleSyncSubtitleStreamMetadata {
                index: index as u32,
                codec: stream.codec.clone(),
                language: stream.language.clone(),
                name: stream.name.clone(),
                forced: stream.forced,
                default: stream.default,
            })
            .collect(),
        has_multiaudio: media_file.has_multiaudio,
        num_chapters: media_file.num_chapters,
    }
}

fn sync_summary_suffix(result: Option<&sync::SyncResult>) -> String {
    result.map_or_default(|sync_result| format!(" [sync: {}]", sync_result.summary()))
}

fn parse_release_metadata_candidate(raw: Option<&str>) -> Option<ParsedReleaseMetadata> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(parse_release_metadata)
}

fn release_title_candidates(parsed: &ParsedReleaseMetadata) -> Vec<String> {
    let mut candidates = Vec::new();

    if !parsed.normalized_title.is_empty() {
        candidates.push(parsed.normalized_title.clone());
    }
    candidates.extend(parsed.normalized_title_variants.clone());

    let mut deduped = Vec::with_capacity(candidates.len());
    let mut seen = std::collections::HashSet::new();
    for candidate in candidates {
        let trimmed = candidate.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
            deduped.push(trimmed.to_string());
        }
    }

    deduped
}

fn release_audio_codec(parsed: &ParsedReleaseMetadata) -> Option<String> {
    parsed
        .audio
        .as_ref()
        .or_else(|| parsed.audio_codecs.first())
        .map(ToString::to_string)
}

fn parsed_episode_context(parsed: &ParsedReleaseMetadata) -> SubtitleEpisodeContext {
    let episode = parsed
        .episode
        .as_ref()
        .and_then(|episode| episode.episode_numbers.first().copied())
        .map(|episode| episode as i32);

    SubtitleEpisodeContext {
        season: parsed
            .episode
            .as_ref()
            .and_then(|episode| episode.season.map(|season| season as i32)),
        episode,
        absolute_episode: None,
        community_entry: None,
        external_ids: BTreeMap::new(),
    }
}

/// The episode `media_file` is for in subtitle work. A read of a file by id
/// carries no episode, so a file that names none takes the one episode it is
/// linked to. A file linked to several episodes, or to none, is for no single
/// episode: its search falls back to its release name. `links` are the
/// file's episode links when the caller has already read them, so they are
/// never read twice. Reads: none for a file that names its episode or when
/// `links` are given, otherwise one indexed read of the file's links. A
/// failed read fails the caller, as a failed read of the file does.
///
/// A caller that reads the file to learn its library calls this only after
/// the permission check passes.
pub(crate) async fn subtitle_episode_id(
    app: &AppUseCase,
    media_file: &TitleMediaFile,
    links: Option<&[String]>,
) -> AppResult<Option<String>> {
    if media_file.episode_id.is_some() {
        return Ok(media_file.episode_id.clone());
    }
    let read;
    let links = match links {
        Some(links) => links,
        None => {
            read = app
                .services
                .library
                .media_files
                .score_evaluation_episode_ids(media_file)
                .await?;
            read.as_slice()
        }
    };
    Ok(match links {
        [episode_id] => Some(episode_id.clone()),
        _ => None,
    })
}

/// `media_file` carrying its [`subtitle_episode_id`]; borrowed when that is
/// the episode it already names.
pub(crate) async fn with_subtitle_episode<'a>(
    app: &AppUseCase,
    media_file: &'a TitleMediaFile,
    links: Option<&[String]>,
) -> AppResult<std::borrow::Cow<'a, TitleMediaFile>> {
    let episode_id = subtitle_episode_id(app, media_file, links).await?;
    Ok(match episode_id == media_file.episode_id {
        true => std::borrow::Cow::Borrowed(media_file),
        false => std::borrow::Cow::Owned(TitleMediaFile {
            episode_id,
            ..media_file.clone()
        }),
    })
}

async fn media_file_episode_context(
    app: &AppUseCase,
    title: &Title,
    media_file: &crate::TitleMediaFile,
) -> SubtitleEpisodeContext {
    let Some(episode_id) = media_file.episode_id.as_deref() else {
        return SubtitleEpisodeContext::default();
    };
    SubtitleEpisodeLookup::read(app, &[(title.id.as_str(), episode_id)])
        .await
        .context(title, media_file)
}

/// What subtitle queries need about the episodes of some files, read
/// together: one statement for the episodes and one for each kind of external
/// id, however many files there are, and each title's numbering bridge once.
#[derive(Default)]
struct SubtitleEpisodeLookup {
    episodes: HashMap<String, scryer_domain::Episode>,
    collection_ids: HashMap<String, Vec<ScopedExternalId>>,
    episode_ids: HashMap<String, Vec<ScopedExternalId>>,
    bridges: HashMap<String, AnimeNumberingBridge>,
}

impl SubtitleEpisodeLookup {
    /// `wanted` pairs each title with an episode of one of its files. A read
    /// that fails leaves its facts out, and the search runs without them.
    async fn read(app: &AppUseCase, wanted: &[(&str, &str)]) -> Self {
        let distinct = |ids: Vec<&str>| {
            ids.into_iter()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let by_scope = |rows: AppResult<Vec<ScopedExternalId>>| {
            let mut ids = HashMap::<String, Vec<ScopedExternalId>>::new();
            for row in rows.unwrap_or_else(|error| {
                warn!(%error, "subtitle search runs without external ids it could not read");
                Vec::new()
            }) {
                ids.entry(row.scope_id.clone()).or_default().push(row);
            }
            ids
        };
        let shows = &app.services.catalog.shows;
        let wanted_episodes = distinct(wanted.iter().map(|(_, episode)| *episode).collect());
        if wanted_episodes.is_empty() {
            return Self::default();
        }
        let episodes = match shows.get_episodes_by_ids(&wanted_episodes).await {
            Ok(episodes) => episodes
                .into_iter()
                .map(|episode| (episode.id.clone(), episode))
                .collect::<HashMap<_, _>>(),
            Err(error) => {
                warn!(%error, "subtitle search runs without episodes it could not read");
                return Self::default();
            }
        };
        if episodes.is_empty() {
            return Self::default();
        }
        let collections = distinct(
            episodes
                .values()
                .filter_map(|episode| episode.collection_id.as_deref())
                .collect(),
        );
        let collection_ids = if collections.is_empty() {
            HashMap::new()
        } else {
            by_scope(shows.list_external_ids_for_collections(&collections).await)
        };
        let episode_ids = by_scope(
            shows
                .list_external_ids_for_episodes(&distinct(
                    episodes.keys().map(String::as_str).collect(),
                ))
                .await,
        );
        // The store keeps bridges in memory, so a title is read from the
        // database at most once.
        let mut bridges = HashMap::new();
        for title_id in distinct(
            wanted
                .iter()
                .filter(|(_, episode)| {
                    episodes
                        .get(*episode)
                        .is_some_and(|episode| subtitle_episode_numbers(episode).is_some())
                })
                .map(|(title, _)| *title)
                .collect(),
        ) {
            if let Ok(Some(bridge)) = shows.get_anime_numbering_bridge(&title_id).await {
                bridges.insert(title_id, bridge);
            }
        }
        Self {
            episodes,
            collection_ids,
            episode_ids,
            bridges,
        }
    }

    /// The episode `media_file` names, as a query describes it; empty when it
    /// names none or the episode is unknown.
    fn context(&self, title: &Title, media_file: &TitleMediaFile) -> SubtitleEpisodeContext {
        let Some(episode) = media_file
            .episode_id
            .as_ref()
            .and_then(|episode_id| self.episodes.get(episode_id))
        else {
            return SubtitleEpisodeContext::default();
        };
        let mut external_ids = episode_external_ids(episode);
        if let Some(ids) = episode
            .collection_id
            .as_ref()
            .and_then(|collection_id| self.collection_ids.get(collection_id))
        {
            insert_scoped_external_ids(&mut external_ids, ids, false);
        }
        if let Some(ids) = self.episode_ids.get(&episode.id) {
            insert_scoped_external_ids(&mut external_ids, ids, true);
        }
        let number = |value: &Option<String>| value.as_deref()?.parse::<i32>().ok();
        SubtitleEpisodeContext {
            season: number(&episode.season_number),
            episode: number(&episode.episode_number),
            absolute_episode: number(&episode.absolute_number),
            community_entry: subtitle_episode_numbers(episode).and_then(|(season, episode)| {
                subtitle_community_entry(title, self.bridges.get(&title.id)?, season, episode)
            }),
            external_ids,
        }
    }
}

/// The season and episode number of `episode`, when it has both.
fn subtitle_episode_numbers(episode: &scryer_domain::Episode) -> Option<(i32, i32)> {
    Some((
        episode.season_number.as_deref()?.parse().ok()?,
        episode.episode_number.as_deref()?.parse().ok()?,
    ))
}

/// The anime community entry a TVDB episode belongs to, read from the title's
/// numbering bridge.
///
/// Only the anime community bridge names AniList/AniDB/MAL entries; a bridge
/// Scryer built from a TVDB alternate or DVD order has no entries to name. A
/// bridge the title's current numbering setting does not admit is stale and is
/// never read.
fn subtitle_community_entry(
    title: &Title,
    bridge: &AnimeNumberingBridge,
    season: i32,
    episode: i32,
) -> Option<SubtitleCommunityEntry> {
    if bridge.source != NumberingBridgeSource::AnimeCommunity
        || !crate::anime_numbering::title_admits_bridge(title, bridge)
    {
        return None;
    }
    let (entry, community_episode) = bridge.community_season_for_tvdb_episode(season, episode)?;
    Some(SubtitleCommunityEntry {
        season: entry.index,
        episode: community_episode,
        anilist_id: entry.anilist_id,
        anidb_id: entry.anidb_id,
        mal_id: entry.mal_id,
        titles: entry
            .titles
            .iter()
            .map(|title| title.trim())
            .filter(|title| !title.is_empty())
            .map(str::to_string)
            .collect(),
    })
}

fn insert_scoped_external_ids(
    ids: &mut BTreeMap<String, Vec<String>>,
    scoped_ids: &[ScopedExternalId],
    replace_existing_source: bool,
) {
    let mut seen_sources = std::collections::HashSet::new();
    for scoped_id in scoped_ids {
        let Some(source) = normalize_external_id_source(&scoped_id.source) else {
            continue;
        };
        if replace_existing_source && seen_sources.insert(source.clone()) {
            ids.remove(&source);
        }
        insert_external_id(ids, &source, &scoped_id.external_id);
    }
}

/// The episode's own provider id: its TVDB id, or for an episode of a
/// TMDB-primary series (which has none) its TMDB id.
fn episode_external_ids(episode: &scryer_domain::Episode) -> BTreeMap<String, Vec<String>> {
    let mut ids = BTreeMap::new();
    let non_empty = |value: &Option<String>| {
        value
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    };
    if let Some(tvdb_id) = non_empty(&episode.tvdb_id) {
        insert_external_id(&mut ids, "tvdb", &tvdb_id);
    } else if let Some(tmdb_id) = non_empty(&episode.tmdb_id) {
        insert_external_id(&mut ids, "tmdb", &tmdb_id);
    }
    ids
}

fn subtitle_external_ids(
    title: &Title,
    episode_context: &SubtitleEpisodeContext,
) -> BTreeMap<String, Vec<String>> {
    let mut ids = BTreeMap::new();

    for external_id in &title.external_ids {
        let normalized_source = normalize_external_id_source(&external_id.source);
        if normalized_source
            .as_deref()
            .is_some_and(|source| should_suppress_title_external_id(source, episode_context))
        {
            continue;
        }
        insert_external_id(&mut ids, &external_id.source, &external_id.value);
    }
    if let Some(imdb_id) = title.imdb_id.as_deref() {
        insert_external_id(&mut ids, "imdb", imdb_id);
    }

    for (source, values) in &episode_context.external_ids {
        for value in values {
            insert_external_id(&mut ids, source, value);
        }
    }

    ids
}

fn should_suppress_title_external_id(
    source: &str,
    episode_context: &SubtitleEpisodeContext,
) -> bool {
    matches!(source, "anilist" | "mal" | "anidb" | "kitsu")
        && episode_context
            .external_ids
            .get(source)
            .is_some_and(|values| !values.is_empty())
}

fn insert_external_id(ids: &mut BTreeMap<String, Vec<String>>, source: &str, value: &str) {
    let Some(source) = normalize_external_id_source(source) else {
        return;
    };
    let value = value.trim();
    if value.is_empty() {
        return;
    }

    let values = ids.entry(source).or_default();
    if !values.iter().any(|existing| existing == value) {
        values.push(value.to_string());
    }
}

fn normalize_external_id_source(source: &str) -> Option<String> {
    let normalized = source.trim().to_ascii_lowercase().replace('-', "_");
    let source = match normalized.as_str() {
        "imdb" | "imdb_id" => "imdb",
        "tvdb" | "tvdb_id" => "tvdb",
        "tmdb" | "tmdb_id" => "tmdb",
        "anidb" | "anidb_id" => "anidb",
        "anidb_episode" | "anidb_episode_id" => "anidb_episode",
        "anilist" | "anilist_id" => "anilist",
        "mal" | "mal_id" | "myanimelist" | "myanimelist_id" => "mal",
        _ => normalized.as_str(),
    };

    if source.is_empty() {
        None
    } else {
        Some(source.to_string())
    }
}

fn build_subtitle_query(
    title: &Title,
    media_file: &crate::TitleMediaFile,
    episode_context: &SubtitleEpisodeContext,
    languages: &[String],
    hearing_impaired: Option<bool>,
    include_ai_translated: bool,
    include_machine_translated: bool,
) -> SubtitleQuery {
    let scene_release = parse_release_metadata_candidate(media_file.scene_name.as_deref());
    let grabbed_release =
        parse_release_metadata_candidate(media_file.grabbed_release_title.as_deref());

    let preferred_release = scene_release.as_ref().or(grabbed_release.as_ref());
    let fallback_episode_context = preferred_release.map_or_default(parsed_episode_context);
    let episode_context = SubtitleEpisodeContext {
        season: episode_context.season.or(fallback_episode_context.season),
        episode: episode_context.episode.or(fallback_episode_context.episode),
        absolute_episode: episode_context
            .absolute_episode
            .or(fallback_episode_context.absolute_episode),
        community_entry: episode_context.community_entry.clone(),
        external_ids: episode_context.external_ids.clone(),
    };

    let title_candidates = scene_release
        .as_ref()
        .map(release_title_candidates)
        .filter(|candidates| !candidates.is_empty())
        .or_else(|| {
            grabbed_release
                .as_ref()
                .map(release_title_candidates)
                .filter(|candidates| !candidates.is_empty())
        })
        .unwrap_or_default();

    let (imdb_id, series_imdb_id) = title_imdb_ids(title, preferred_release);
    let analysis_labels = resolve_release_labels_from_analysis(
        media_file.video_width,
        media_file.video_height,
        media_file.video_codec.as_ref(),
        media_file.audio_codec.as_deref(),
        media_file.audio_profile.as_deref(),
        media_file.audio_channels,
        &media_file.audio_streams,
        &media_file.analysis_details,
    );

    SubtitleQuery {
        media_kind: subtitle_media_kind(title),
        facet: Some(title.facet.as_str().to_string()),
        file_hash: None,
        imdb_id,
        series_imdb_id,
        title: title.name.clone(),
        title_aliases: title.aliases.clone(),
        title_candidates,
        year: title
            .year
            .or_else(|| preferred_release.and_then(|release| release.year)),
        season: episode_context.season,
        episode: episode_context.episode,
        absolute_episode: episode_context.absolute_episode,
        community_entry: episode_context.community_entry.clone(),
        external_ids: subtitle_external_ids(title, &episode_context),
        languages: languages.to_vec(),
        release_group: preferred_release
            .and_then(|release| release.release_group.clone())
            .or_else(|| media_file.release_group.clone()),
        source: preferred_release
            .and_then(|release| release.source.as_ref().map(ToString::to_string))
            .or_else(|| media_file.source_type.clone()),
        video_codec: preferred_release
            .and_then(|release| release.video_codec.as_ref().map(ToString::to_string))
            .or_else(|| media_file.video_codec_parsed.map(|codec| codec.to_string()))
            .or(analysis_labels.video_codec),
        audio_codec: preferred_release
            .and_then(release_audio_codec)
            .or_else(|| media_file.audio_codec_parsed.clone())
            .or(analysis_labels.audio_codec),
        resolution: preferred_release
            .and_then(|release| release.quality.clone())
            .or_else(|| media_file.resolution.clone())
            .or(analysis_labels.quality),
        hearing_impaired,
        include_ai_translated,
        include_machine_translated,
    }
}

/// What the subtitle passes read about a media file: a fully read
/// [`crate::TitleMediaFile`], or the [`crate::MediaFileSubtitleFacts`] the
/// Wanted recompute reads.
pub trait SubtitleFileFacts {
    fn id(&self) -> &str;
    fn episode_id(&self) -> Option<&str>;
    fn file_path(&self) -> &str;
    fn size_bytes(&self) -> i64;
    fn container_format(&self) -> Option<&str>;
    fn audio_languages(&self) -> &[String];
    fn subtitle_languages(&self) -> &[String];
    fn subtitle_streams(&self) -> &[crate::SubtitleStreamDetail];
}

macro_rules! subtitle_file_facts {
    ($type:ty) => {
        impl SubtitleFileFacts for $type {
            fn id(&self) -> &str {
                &self.id
            }

            fn episode_id(&self) -> Option<&str> {
                self.episode_id.as_deref()
            }

            fn file_path(&self) -> &str {
                &self.file_path
            }

            fn size_bytes(&self) -> i64 {
                self.size_bytes
            }

            fn container_format(&self) -> Option<&str> {
                self.container_format.as_deref()
            }

            fn audio_languages(&self) -> &[String] {
                &self.audio_languages
            }

            fn subtitle_languages(&self) -> &[String] {
                &self.subtitle_languages
            }

            fn subtitle_streams(&self) -> &[crate::SubtitleStreamDetail] {
                &self.subtitle_streams
            }
        }
    };
}

subtitle_file_facts!(crate::TitleMediaFile);
subtitle_file_facts!(crate::MediaFileSubtitleFacts);

pub(crate) fn embedded_subtitle_streams<F: SubtitleFileFacts + ?Sized>(
    media_file: &F,
) -> Vec<crate::SubtitleStreamDetail> {
    if !media_file.subtitle_streams().is_empty() {
        return media_file.subtitle_streams().to_vec();
    }

    media_file
        .subtitle_languages()
        .iter()
        .map(|language| crate::SubtitleStreamDetail {
            codec: None,
            language: Some(language.clone()),
            name: None,
            forced: false,
            default: false,
            commentary: false,
            hearing_impaired: false,
        })
        .collect()
}

pub(crate) async fn run_subtitle_search_for_file(
    app: &AppUseCase,
    title_id: &str,
    media_file_id: &str,
    trigger: SubtitleFileSearchTrigger,
) -> AppResult<()> {
    // Short delay to let the media file be fully committed
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;

    let settings = app.subtitle_settings().await?;
    if !settings.enabled {
        return Ok(());
    }

    let title = app
        .services
        .catalog
        .titles
        .get_by_id(title_id)
        .await?
        .ok_or_else(|| {
            crate::AppError::not_found_reason(
                crate::SubtitleReason::TitleNotFound,
                "title not found",
            )
        })?;
    let profiles = crate::subtitles::missing::SubtitleProfileResolver::load(
        app,
        std::slice::from_ref(&title.id),
    )
    .await?;
    if profiles.for_title(&title).items.is_empty() {
        return Ok(());
    }
    let monitored_only = trigger == SubtitleFileSearchTrigger::Import;
    if monitored_only && !title.monitored {
        return Ok(());
    }
    if app.disabled_facets().await?.contains(&title.facet) {
        return Ok(());
    }
    let mf = app
        .services
        .library
        .media_files
        .get_media_file_by_id(media_file_id)
        .await?
        .ok_or_else(|| {
            crate::AppError::not_found_reason(
                crate::SubtitleReason::MediaFileNotFound,
                "media file not found",
            )
        })?;

    // The file's episode links, read once: an import's monitoring check and
    // the search's episode both come from them.
    let links = match monitored_only {
        true => Some(
            app.services
                .library
                .media_files
                .score_evaluation_episode_ids(&mf)
                .await?,
        ),
        false => None,
    };
    if let Some(links) = &links
        && carries_only_unmonitored_episodes(app, &mf.title_id, links).await?
    {
        return Ok(());
    }
    let mut search = AutomaticSubtitleSearch {
        settings: Some(settings),
        profiles: Some(profiles),
        ..Default::default()
    };
    search_automatic_subtitles_for_file(app, &title, &mf, links.as_deref(), None, &mut search)
        .await?;
    Ok(())
}

/// Whether every episode an imported file carries, `episode_ids` being its
/// episode links, is unmonitored. A file with no episode, such as a movie's,
/// follows its title.
async fn carries_only_unmonitored_episodes(
    app: &AppUseCase,
    title_id: &str,
    episode_ids: &[String],
) -> AppResult<bool> {
    if episode_ids.is_empty() {
        return Ok(false);
    }
    let unmonitored: HashSet<String> = app
        .services
        .catalog
        .shows
        .list_unmonitored_episode_ids(title_id)
        .await?
        .into_iter()
        .collect();
    Ok(episode_ids.iter().all(|id| unmonitored.contains(id)))
}

#[path = "batch.rs"]
mod batch;

#[derive(Default)]
struct AutomaticSubtitleSearch {
    providers: Option<Vec<PluginSubtitleProviderAdapter>>,
    /// The subtitle settings, read once per cycle, batch or file.
    settings: Option<AppSubtitleSettings>,
    /// The profiles, read once per cycle or batch, with the assignments of
    /// the titles the current page or batch covers.
    profiles: Option<crate::subtitles::missing::SubtitleProfileResolver>,
    circuit: SubtitleProviderCircuit,
    unusable_files: HashSet<(String, String)>,
    backoffs: SubtitleSearchBackoffCache,
    /// The OCR state of each due row of the current page, so a cycle reads
    /// no row again; `None` outside a cycle, where the file's row is read.
    ocr_states: Option<HashMap<String, crate::subtitles::missing::SubtitleOcrState>>,
    /// The installed image subtitle generators, read once.
    ocr_generators: Option<Vec<crate::ImageSubtitleGenerator>>,
}

impl AutomaticSubtitleSearch {
    /// The settings this search reads, loaded on first use.
    async fn settings(&mut self, app: &AppUseCase) -> AppResult<AppSubtitleSettings> {
        if let Some(settings) = &self.settings {
            return Ok(settings.clone());
        }
        let settings = app.subtitle_settings().await?;
        self.settings = Some(settings.clone());
        Ok(settings)
    }

    /// The profile `title` uses: from the resolver this search holds when it
    /// covers the title, else read for that title alone.
    async fn profile_for(
        &self,
        app: &AppUseCase,
        title: &Title,
    ) -> AppResult<crate::subtitles::profiles::SubtitleLanguageProfile> {
        match &self.profiles {
            Some(resolver) if resolver.covers(&title.id) => Ok(resolver.for_title(title).clone()),
            _ => app.subtitle_profile_for_title(title).await,
        }
    }
}

/// The "nothing found" rows an automatic search consults, read once per title
/// on the first file of that title that is missing a language.
#[derive(Default)]
struct SubtitleSearchBackoffCache {
    /// The media files of the title being walked; the first read covers all.
    title_file_ids: Vec<String>,
    covered: HashSet<String>,
    by_file: HashMap<String, Vec<SubtitleSearchBackoff>>,
}

impl SubtitleSearchBackoffCache {
    fn start_title(&mut self, file_ids: Vec<String>) {
        self.title_file_ids = file_ids;
        self.covered.clear();
        self.by_file.clear();
    }

    async fn rows_for_file(
        &mut self,
        app: &AppUseCase,
        media_file_id: &str,
    ) -> AppResult<&[SubtitleSearchBackoff]> {
        if !self.covered.contains(media_file_id) {
            let ids = if self.title_file_ids.iter().any(|id| id == media_file_id) {
                self.title_file_ids.clone()
            } else {
                vec![media_file_id.to_string()]
            };
            let rows = app
                .services
                .workflow
                .subtitle_downloads
                .list_search_backoffs_for_media_files(&ids)
                .await?;
            for row in rows {
                self.by_file
                    .entry(row.media_file_id.clone())
                    .or_default()
                    .push(row);
            }
            self.covered.extend(ids);
        }
        Ok(self
            .by_file
            .get(media_file_id)
            .map_or_default(Vec::as_slice))
    }
}

/// The history payload for a downloaded subtitle, with the sync outcome
/// when sync ran.
fn subtitle_downloaded_event_data(
    title: &Title,
    media_file_id: &str,
    episode_id: Option<&str>,
    dest_path: &Path,
    language: String,
    provider: String,
    sync_result: Option<&sync::SyncResult>,
) -> SubtitleDownloadedEventData {
    SubtitleDownloadedEventData {
        title: title_context_snapshot(title),
        subtitle_path: Some(dest_path.display().to_string()),
        language: Some(language),
        provider: Some(provider),
        media_file_id: Some(media_file_id.to_string()),
        episode_ids: episode_id.map(str::to_string).into_iter().collect(),
        sync_applied: sync_result.map(|result| result.applied),
        sync_offset_ms: sync_result
            .filter(|result| result.applied)
            .map(|result| result.offset_ms),
    }
}

/// Why a downloaded subtitle was left unsynced when sync was wanted, as a
/// batch job's summary lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SubtitleSyncWarning {
    /// Sync ran and failed.
    SyncFailed,
    /// Sync skipped the subtitle for a reason worth a warning.
    Skipped(sync::SyncSkipReason),
}

impl SubtitleSyncWarning {
    /// The value a job summary stores: `sync_failed`, or the skip reason's
    /// label.
    fn as_str(self) -> &'static str {
        match self {
            Self::SyncFailed => "sync_failed",
            Self::Skipped(reason) => reason.label(),
        }
    }
}

impl serde::Serialize for SubtitleSyncWarning {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

fn subtitle_sync_warning(result: Option<&sync::SyncResult>) -> Option<SubtitleSyncWarning> {
    match result {
        None => Some(SubtitleSyncWarning::SyncFailed),
        Some(result) => match result.skipped_reason {
            None
            | Some(
                sync::SyncSkipReason::Disabled
                | sync::SyncSkipReason::ForcedSubtitle
                | sync::SyncSkipReason::ScoreAboveThreshold
                | sync::SyncSkipReason::SubtitleSyncPluginNotInstalled
                | sync::SyncSkipReason::OffsetTooSmall,
            ) => None,
            Some(
                reason @ (sync::SyncSkipReason::SubtitleSyncPluginRequired
                | sync::SyncSkipReason::UnsupportedSubtitleFormat
                | sync::SyncSkipReason::AudioDecodeFailed
                | sync::SyncSkipReason::NotEnoughReferenceSpans
                | sync::SyncSkipReason::WeakAlignment
                | sync::SyncSkipReason::LowAlignmentConsistency
                | sync::SyncSkipReason::OffsetExceedsMaximum),
            ) => Some(SubtitleSyncWarning::Skipped(reason)),
        },
    }
}

#[derive(Default, serde::Serialize)]
struct AutomaticSubtitleOutcome {
    searched: u32,
    downloaded: u32,
    no_match: u32,
    deferred: u32,
    failed: u32,
    sync_warnings: u32,
    sync_reasons: Vec<SubtitleSyncWarning>,
}

impl AutomaticSubtitleOutcome {
    fn record_error(&mut self, error: &AppError) {
        if matches!(error, AppError::TemporaryUnavailable { .. }) {
            self.deferred += 1;
        } else {
            self.failed += 1;
        }
    }
}

/// `links` are the file's episode links when the caller has already read
/// them; see [`subtitle_episode_id`].
async fn search_automatic_subtitles_for_file(
    app: &AppUseCase,
    title: &Title,
    mf: &TitleMediaFile,
    links: Option<&[String]>,
    actor: Option<&User>,
    search: &mut AutomaticSubtitleSearch,
) -> AppResult<AutomaticSubtitleOutcome> {
    let mut outcome = AutomaticSubtitleOutcome::default();
    let guard_key = format!("subtitle-file:{}", mf.id);
    let _guard = tokio::select! {
        biased;
        _ = app.restore_coordinator().shutdown_workers.cancelled() => {
            return Err(AppError::temporary_unavailable("Subtitle search interrupted by shutdown", None));
        }
        guard = app.runtime.jobs.interactive_operation_guards.acquire(&guard_key) => guard,
    };
    let current_file = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&mf.id)
        .await?
        .filter(|file| file.title_id == title.id)
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::SubtitleReason::MediaFileNotFound,
                "Media file no longer exists in this title",
            )
        })?;
    let mf = &current_file;
    let current_title = app
        .services
        .catalog
        .titles
        .get_by_id(&mf.title_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::SubtitleReason::TitleNotFound,
                "Title no longer exists",
            )
        })?;
    let title = &current_title;
    if let Some(actor) = actor {
        let actor = app.attach_user_authorization(actor.clone()).await?;
        app.require_library_permission(
            &actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageSubtitles,
        )
        .await?;
    }
    if actor.is_some() {
        let reading = crate::disk::Disk::process()
            .follow(stored_path_to_path_buf(&mf.file_path))
            .await;
        match reading.exists() {
            Some(true) => {}
            Some(false) => {
                return Err(AppError::not_found_reason(
                    crate::SubtitleReason::MediaFileNotFound,
                    "Media file no longer exists",
                ));
            }
            // The disk's own reason for the unread path travels beside the
            // sentence.
            None => {
                return Err(AppError::RepositoryFailed {
                    message: "could not read the media file's path".to_string(),
                    reason: reading
                        .unknown_reason()
                        .unwrap_or(crate::disk::reason::DISK_PATH_UNREACHABLE),
                });
            }
        }
    }
    let settings = search.settings(app).await?;
    let profile = search.profile_for(app, title).await?;
    if !settings.enabled || profile.items.is_empty() {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::BatchDisabled,
            "Subtitle search is disabled or no languages are configured",
        ));
    }
    let include_ai = settings.include_ai_translated;
    let include_machine = settings.include_machine_translated;
    let min_score_series = settings.minimum_score_series;
    let min_score_movie = settings.minimum_score_movie;
    let wanted_languages = &profile.languages();
    let sync_settings = read_subtitle_sync_settings(&settings);

    let existing = app
        .services
        .workflow
        .subtitle_downloads
        .list_for_media_file(&mf.id)
        .await?;

    let embedded = embedded_subtitle_streams(mf);

    let embedded_policy = EmbeddedSubtitlePolicy {
        count_image_streams: settings.count_embedded_image_subtitles,
    };
    let missing =
        profile.missing_for_file(&mf.audio_languages, &existing, &embedded, embedded_policy);
    if missing.is_empty() {
        return Ok(outcome);
    }

    // A periodic cycle loads its providers once before the walk, so this loads
    // only for an operator search or a one-off search after import.
    if actor.is_some() || search.providers.is_none() {
        search.providers = Some(configured_runtime_subtitle_providers(app, &settings).await?);
    }
    let providers = search.providers.as_deref().expect("providers initialized");

    // An automatic search skips a language whose last searches found nothing
    // until its delay has passed. A search an operator starts ignores it.
    let automatic = actor.is_none();
    let now = app.runtime.environment.now();
    let wanted_key = search_backoff::wanted_languages_key(wanted_languages);
    let providers_key = search_backoff::enabled_providers_key(
        providers
            .iter()
            .filter(|provider| {
                provider_enabled_for_query_facet(provider, Some(title.facet.as_str()))
            })
            .map(|provider| provider.config_id.as_str()),
    );
    let backoff_rows = if automatic {
        search.backoffs.rows_for_file(app, &mf.id).await?.to_vec()
    } else {
        Vec::new()
    };
    let applying_row = |pref: &SubtitleLanguagePref| {
        backoff_rows
            .iter()
            .find(|row| row.applies_to(mf, pref, &wanted_key, &providers_key))
    };
    let missing = missing
        .into_iter()
        .filter(|pref| applying_row(pref).is_none_or(|row| !row.holds_search_at(now)))
        .collect::<Vec<_>>();
    if missing.is_empty() {
        return Ok(outcome);
    }
    // A language OCR is to make from the file's own image track is left to
    // OCR. Once OCR has failed for the file, providers are searched again.
    // Outside a cycle, a file with no row yet is one just imported, whose
    // row the missing list is still writing: it is left to OCR too.
    let missing = if automatic && settings.ocr_enabled {
        use crate::subtitles::missing::SubtitleOcrState;
        let waits_for_ocr = match &search.ocr_states {
            Some(states) => states
                .get(&mf.id)
                .is_some_and(|state| state.waits_for_ocr()),
            None => app
                .services
                .workflow
                .subtitle_wanted
                .list_subtitle_missing_for_files(std::slice::from_ref(&mf.id))
                .await?
                .first()
                .is_none_or(|row| row.ocr_state.is_some_and(SubtitleOcrState::waits_for_ocr)),
        };
        if waits_for_ocr {
            let generators = search
                .ocr_generators
                .get_or_insert_with(|| app.image_generators());
            let generators = generators.clone();
            missing
                .into_iter()
                .filter(|pref| !app.ocr_generator_serves(&generators, mf, pref))
                .collect::<Vec<_>>()
        } else {
            missing
        }
    } else {
        missing
    };
    if missing.is_empty() {
        return Ok(outcome);
    }
    let mut backoff_upserts = Vec::new();
    let mut backoff_cleared = Vec::new();

    let circuit = &mut search.circuit;
    let unusable_files = &mut search.unusable_files;
    let media_kind = subtitle_media_kind(title);
    let min_score = subtitle_minimum_raw_score(media_kind, min_score_series, min_score_movie);

    // The file read again above carries no episode: it is taken from the
    // file's links, once a provider is about to be asked.
    let linked = with_subtitle_episode(app, mf, links).await?;
    let mf = linked.as_ref();
    let file_path = stored_path_to_path_buf(&mf.file_path);
    let episode_context = media_file_episode_context(app, title, mf).await;
    // Read once for every language of this file, not once per result.
    let blocklist = app
        .services
        .workflow
        .subtitle_downloads
        .list_blocklist_for_media_file(&mf.id)
        .await?;
    let blocklisted = blocklist
        .iter()
        .map(|entry| (entry.provider.as_str(), entry.provider_file_id.as_str()))
        .collect::<HashSet<_>>();
    // A subtitle Scryer did not download at the destination ends the search
    // for that language as an empty search would: no provider penalty, and
    // the language waits out the usual backoff before it is searched again.
    let refusal_backoff = |lang_pref: &SubtitleLanguagePref, error: &AppError| {
        info!(
            title = %title.name,
            language = %lang_pref.code,
            reason = subtitle_failure_reason_code(error),
            "subtitle not downloaded: a subtitle Scryer did not download is at its destination"
        );
        automatic.then(|| {
            SubtitleSearchBackoff::after_empty_search(
                applying_row(lang_pref),
                mf,
                lang_pref,
                &wanted_key,
                &providers_key,
                now,
            )
        })
    };

    // What the profile still misses, worked out again after each download: a
    // cutoff may leave nothing more to fetch. `existing` stays as read, for a
    // file saved by this search is not one a later language may replace.
    let mut still_missing = missing.clone();
    let mut present = existing.clone();
    for lang_pref in &missing {
        if app.restore_coordinator().shutdown_workers.is_cancelled() {
            break;
        }
        if !still_missing.contains(lang_pref) {
            continue;
        }
        outcome.searched += 1;
        let query = build_subtitle_query(
            title,
            mf,
            &episode_context,
            std::slice::from_ref(&lang_pref.code),
            lang_pref.hearing_impaired.provider_filter(),
            include_ai,
            include_machine,
        );

        if providers
            .iter()
            .all(|provider| circuit.is_open(&provider.config_id))
        {
            outcome.failed += 1;
            break;
        }
        let (results, every_provider_answered) = match search_subtitle_providers_reporting(
            app,
            providers,
            file_path.as_path(),
            &query,
            min_score,
            Some(&mut *circuit),
        )
        .await
        {
            Ok(search) => (search.matches, search.every_provider_answered),
            Err(err) => {
                warn!(
                    error = %err,
                    title = %title.name,
                    language = %lang_pref.code,
                    "subtitle search failed"
                );
                outcome.record_error(&err);
                continue;
            }
        };

        // Drop blocklisted results and files that proved unusable this cycle.
        let filtered_results = results
            .iter()
            .filter(|r| {
                !blocklisted.contains(&(r.provider.as_str(), r.provider_file_id.as_str()))
                    && !unusable_files.contains(&(r.provider.clone(), r.provider_file_id.clone()))
            })
            .collect::<Vec<_>>();

        let best = best_automatic_subtitle(&filtered_results, lang_pref, min_score);

        let best = match best {
            Some(b) => b,
            None => {
                debug!(
                    title = %title.name,
                    language = %lang_pref.code,
                    results = results.len(),
                    "no subtitle above min_score"
                );
                outcome.no_match += 1;
                if automatic && every_provider_answered {
                    backoff_upserts.push(SubtitleSearchBackoff::after_empty_search(
                        applying_row(lang_pref),
                        mf,
                        lang_pref,
                        &wanted_key,
                        &providers_key,
                        now,
                    ));
                }
                continue;
            }
        };

        let replaceable_paths = match check_download_destination_on_disk(
            &existing,
            file_path.as_path(),
            &best.language,
            best.forced,
            best.hearing_impaired,
        )
        .await
        {
            Ok(paths) => paths,
            Err(error) if is_existing_subtitle_refusal(&error) => {
                outcome.no_match += 1;
                backoff_upserts.extend(refusal_backoff(lang_pref, &error));
                continue;
            }
            Err(error) => return Err(error),
        };

        // Download and save
        let download_provider = match runtime_subtitle_provider_for_download(
            app,
            &settings,
            &best.provider,
            best.provider_config_id.as_deref(),
        )
        .await
        {
            Ok(provider) => provider,
            Err(err) => {
                warn!(
                    error = %err,
                    title = %title.name,
                    provider = %best.provider,
                    "subtitle provider unavailable for download"
                );
                outcome.record_error(&err);
                continue;
            }
        };
        if circuit.is_open(&download_provider.config_id) {
            outcome.failed += 1;
            continue;
        }
        let Some(scheduler_lease) = admit_subtitle_provider(
            app,
            &download_provider,
            SchedulerIntent::SubtitleDownload,
            SchedulerOperation::Download,
            SubtitleAdmissionFailureMode::OmitProvider,
        )
        .await?
        else {
            outcome.deferred += 1;
            continue;
        };

        let download_result = crate::subtitles::download::download_and_save_staged(
            &download_provider,
            &best.provider_file_id,
            file_path.as_path(),
            &best.language,
            best.forced,
            best.hearing_impaired,
            crate::subtitles::download::SubtitleDownloadSelection {
                season: query.season,
                episode: query.episode,
                absolute_episode: query.absolute_episode,
                community_season: query.community_entry.as_ref().map(|entry| entry.season),
                community_episode: query.community_entry.as_ref().map(|entry| entry.episode),
                archive_provider: app
                    .services
                    .integrations
                    .archive_extractor_plugin_provider
                    .available()
                    .cloned(),
                replaceable_paths,
                cleaner: download_cleaner(app, &settings, &best.language),
            },
        )
        .await;
        match &download_result {
            Ok(_) => circuit.record_download_success(&download_provider.config_id),
            Err(failure) => match classify_cycle_download_failure(failure) {
                CycleDownloadFailure::FileUnusable => {
                    unusable_files.insert((best.provider.clone(), best.provider_file_id.clone()));
                }
                CycleDownloadFailure::Provider => {
                    if let Some(failures) =
                        circuit.record_download_failure(&download_provider.config_id)
                    {
                        warn!(
                            subtitle_provider = download_provider.name(),
                            failures,
                            reason = subtitle_failure_reason_code(&failure.error),
                            "subtitle provider downloads keep failing; skipping it for the rest of this cycle"
                        );
                    }
                }
                CycleDownloadFailure::Other => {}
            },
        }
        let download_result = download_result.map_err(|failure| failure.error);
        // A refused destination means the provider answered: it is no
        // provider failure.
        let provider_answered = match &download_result {
            Ok(_) => true,
            Err(error) => is_existing_subtitle_refusal(error),
        };
        let scheduler_outcome = match &download_result {
            Err(error) if !provider_answered => subtitle_scheduler_outcome_for_error(error),
            _ => SchedulerFeedbackOutcome::Success,
        };
        let scheduler_retry_after = match &download_result {
            Err(error) if !provider_answered => subtitle_retry_after_from_error(error),
            _ => None,
        };
        record_subtitle_scheduler_feedback(
            app,
            &download_provider,
            Some(scheduler_lease),
            scheduler_outcome,
            scheduler_retry_after,
            match &download_result {
                Err(error) if !provider_answered => subtitle_cooldown_action_from_error(error),
                _ => RateLimitCooldownAction::None,
            },
        )
        .await;
        match download_result {
            Err(error) if is_existing_subtitle_refusal(&error) => {
                outcome.no_match += 1;
                backoff_upserts.extend(refusal_backoff(lang_pref, &error));
            }
            Ok((dest_path, _file)) => {
                let key = SubtitleSearchBackoffKey::from(lang_pref);
                if !automatic
                    || backoff_rows.iter().any(|row| {
                        row.language == key.language
                            && row.hearing_impaired == key.hearing_impaired
                            && row.forced == key.forced
                    })
                {
                    backoff_cleared.push(key);
                }
                // Record in database
                let record = SubtitleDownload {
                    id: scryer_domain::Id::new().0,
                    media_file_id: mf.id.clone(),
                    title_id: title.id.clone(),
                    episode_id: mf.episode_id.clone(),
                    source_kind: ExternalSubtitleSourceKind::Downloaded,
                    language: best.language.clone(),
                    provider: Some(best.provider.clone()),
                    provider_file_id: Some(best.provider_file_id.clone()),
                    file_path: path_to_stored_string(&dest_path),
                    score: Some(best.score),
                    hearing_impaired: best.hearing_impaired,
                    forced: best.forced,
                    ai_translated: best.ai_translated,
                    machine_translated: best.machine_translated,
                    uploader: best.uploader.clone(),
                    release_info: best.release_info.clone(),
                    synced: false,
                    downloaded_at: Utc::now().to_rfc3339(),
                };

                let record_inserted = match app
                    .services
                    .workflow
                    .subtitle_downloads
                    .insert(&record)
                    .await
                {
                    Ok(()) => true,
                    Err(err) => {
                        warn!(error = %err, "failed to persist subtitle download record");
                        outcome.record_error(&err);
                        false
                    }
                };

                let sync_result = maybe_sync_downloaded_subtitle(
                    app,
                    sync_settings,
                    query.media_kind,
                    file_path.as_path(),
                    &mf.id,
                    &dest_path,
                    record_inserted.then_some(record.id.as_str()),
                    Some(best.score),
                    best.forced,
                )
                .await;
                if record_inserted {
                    record_subtitle_upgrade_candidate(
                        app,
                        &settings,
                        subtitle_score_kind(query.media_kind),
                        &record,
                        &dest_path,
                        None,
                    )
                    .await;
                    present.push(record);
                    still_missing = profile.missing_for_file(
                        &mf.audio_languages,
                        &present,
                        &embedded,
                        embedded_policy,
                    );
                }

                outcome.downloaded += 1;
                if sync_settings.enabled
                    && let Some(reason) = subtitle_sync_warning(sync_result.as_ref())
                {
                    outcome.sync_warnings += 1;
                    outcome.sync_reasons.push(reason);
                }
                let event_msg = format!(
                    "{} subtitle downloaded for {} (score: {}, provider: {}){}",
                    lang_pref.code,
                    title.name,
                    best.score,
                    best.provider,
                    sync_summary_suffix(sync_result.as_ref()),
                );
                info!(
                    title = %title.name,
                    language = %lang_pref.code,
                    provider = %best.provider,
                    score = best.score,
                    path = %dest_path.display(),
                    sync = sync_summary_suffix(sync_result.as_ref()),
                    "subtitle downloaded"
                );
                let _ = event_msg;
                app.emit_subtitle_downloaded_event(
                    actor,
                    title,
                    subtitle_downloaded_event_data(
                        title,
                        mf.id.as_str(),
                        mf.episode_id.as_deref(),
                        &dest_path,
                        lang_pref.code.clone(),
                        best.provider.clone(),
                        sync_result.as_ref(),
                    ),
                )
                .await;
            }
            Err(err) => {
                outcome.record_error(&err);
                let event_msg = format!(
                    "{} subtitle download failed for {}: {}",
                    lang_pref.code, title.name, err,
                );
                warn!(
                    error = %err,
                    title = %title.name,
                    language = %lang_pref.code,
                    "subtitle download failed"
                );
                let _ = event_msg;
                app.emit_subtitle_search_failed_event(
                    title,
                    SubtitleSearchFailedEventData {
                        title: title_context_snapshot(title),
                        language: Some(lang_pref.code.clone()),
                        reason: Some(err.to_string()),
                        media_file_id: Some(mf.id.clone()),
                        episode_ids: mf.episode_id.iter().cloned().collect(),
                    },
                )
                .await;
            }
        }

        // Rate limiting: small delay between provider requests
        tokio::select! {
            _ = app.restore_coordinator().shutdown_workers.cancelled() => break,
            _ = tokio::time::sleep(std::time::Duration::from_millis(1500)) => {}
        }
    }
    if (!backoff_upserts.is_empty() || !backoff_cleared.is_empty())
        && let Err(error) = app
            .services
            .workflow
            .subtitle_downloads
            .apply_search_backoffs(&mf.id, &backoff_upserts, &backoff_cleared)
            .await
    {
        warn!(%error, media_file_id = %mf.id, "failed to record subtitle search backoff");
    }
    Ok(outcome)
}

/// The result an automatic search downloads for one wanted language: the
/// highest score at or above `min_score` among results of the wanted kind.
/// When hearing-impaired subtitles are accepted, a normal subtitle is
/// preferred and a hearing-impaired one is taken only when no normal one
/// qualifies.
fn best_automatic_subtitle<'a>(
    results: &[&'a SubtitleMatch],
    wanted: &SubtitleLanguagePref,
    min_score: i32,
) -> Option<&'a SubtitleMatch> {
    results
        .iter()
        .copied()
        .filter(|r| r.score >= min_score)
        .filter(|r| r.forced == wanted.forced)
        .filter(|r| wanted.hearing_impaired.admits(r.hearing_impaired))
        .max_by_key(|r| (!r.hearing_impaired, r.score))
}

/// Keep searching for a better subtitle than `record`, one Scryer chose in an
/// automatic or batch search, when it is below a full match and upgrades are
/// on. The hash recorded is of the file as it is now, after its sync, so any
/// later change to the file stops the upgrade. `expires_at` carries over the
/// window of the subtitle this one replaced. Failures are logged: the
/// download itself stands.
async fn record_subtitle_upgrade_candidate(
    app: &AppUseCase,
    settings: &AppSubtitleSettings,
    kind: SubtitleScoreKind,
    record: &SubtitleDownload,
    path: &Path,
    expires_at: Option<chrono::DateTime<Utc>>,
) {
    use crate::subtitles::upgrade;
    if !settings.upgrade_enabled
        || record.source_kind != ExternalSubtitleSourceKind::Downloaded
        || record
            .score
            .is_none_or(|score| upgrade::is_full_match(kind, score))
    {
        return;
    }
    let now = app.runtime.environment.now();
    let expires_at =
        expires_at.unwrap_or_else(|| upgrade::upgrade_expiry(now, settings.upgrade_window_days));
    let due_at = upgrade::next_upgrade_due(now);
    if due_at >= expires_at {
        return;
    }
    // A link or an oversized file is not watched.
    let bytes = match crate::subtitles::manual::read_subtitle(path).await {
        Ok(bytes) => bytes,
        Err(error) => {
            warn!(%error, path = %path.display(), "subtitle kept out of upgrades: it could not be read back");
            return;
        }
    };
    let row = upgrade::SubtitleUpgradeRow {
        subtitle_download_id: record.id.clone(),
        media_file_id: record.media_file_id.clone(),
        title_id: record.title_id.clone(),
        score: record.score.unwrap_or_default(),
        content_hash: upgrade::subtitle_content_hash(&bytes),
        attempts: 0,
        due_at,
        expires_at,
    };
    if let Err(error) = app
        .services
        .workflow
        .subtitle_wanted
        .save_subtitle_upgrade(&row)
        .await
    {
        warn!(%error, "subtitle kept out of upgrades: its row could not be saved");
    }
}

/// Run a single subtitle search cycle across all monitored titles.
/// Rows of the stored missing list one cycle page covers.
const SUBTITLE_CYCLE_PAGE: usize = 200;

async fn run_subtitle_search_cycle(app: &AppUseCase) -> AppResult<bool> {
    let settings = app.subtitle_settings().await?;
    if !settings.enabled {
        return Ok(false);
    }
    // Resolve once before walking the list. An unavailable provider must not
    // repeat initialization for every file in a periodic cycle.
    let providers = match configured_runtime_subtitle_providers(app, &settings).await {
        Ok(providers) => providers,
        Err(error) => {
            warn!(%error, "skipping subtitle cycle: providers unavailable");
            return Ok(false);
        }
    };
    let circuit = SubtitleProviderCircuit::with_probation(std::mem::take(
        &mut *app
            .runtime
            .plugins
            .subtitle_providers_on_probation
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    ));
    let profiles = crate::subtitles::missing::SubtitleProfileResolver::without_titles(
        app.services.workflow.subtitle_wanted.as_ref(),
    )
    .await?;
    let mut search = AutomaticSubtitleSearch {
        providers: Some(providers),
        settings: Some(settings),
        profiles: Some(profiles),
        circuit,
        ..Default::default()
    };
    let mut result = walk_due_subtitle_rows(app, &mut search).await;
    if let Ok(searched) = result {
        result = run_subtitle_upgrade_pass(app, &mut search)
            .await
            .map(|upgraded| searched || upgraded);
    }
    *app.runtime
        .plugins
        .subtitle_providers_on_probation
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = search.circuit.into_probation();
    result
}

/// Search the files the stored list says are due, a page at a time, facet by
/// facet. A facet turned off for the instance is frozen: no subtitles are
/// fetched for its titles. Each page's titles are worked out again after it,
/// which moves the rows of files still missing a language past their new
/// backoff. Returns whether any row was due.
async fn walk_due_subtitle_rows(
    app: &AppUseCase,
    search: &mut AutomaticSubtitleSearch,
) -> AppResult<bool> {
    let disabled_facets = app.disabled_facets().await?;
    let repo = app.services.workflow.subtitle_wanted.clone();
    let now = app.runtime.environment.now();
    let mut any_due = false;
    for definition in crate::facet_definitions() {
        if disabled_facets.contains(&definition.facet) {
            continue;
        }
        let mut after: Option<crate::subtitles::missing::SubtitleMissingCursor> = None;
        loop {
            let rows = repo
                .list_due_subtitle_missing(definition.id, now, after.as_ref(), SUBTITLE_CYCLE_PAGE)
                .await?;
            let Some(last) = rows.last() else {
                break;
            };
            any_due = true;
            after = Some(last.into());
            let mut title_ids = rows
                .iter()
                .map(|row| row.title_id.clone())
                .collect::<Vec<_>>();
            title_ids.sort();
            title_ids.dedup();
            let titles = app
                .services
                .catalog
                .titles
                .get_by_ids(&title_ids)
                .await?
                .into_iter()
                .map(|title| (title.id.clone(), title))
                .collect::<HashMap<_, _>>();
            let files = app
                .services
                .library
                .media_files
                .list_media_files_for_titles(&title_ids)
                .await?;
            let mut files_by_id: HashMap<&str, &TitleMediaFile> = HashMap::new();
            for file in &files {
                files_by_id.entry(file.id.as_str()).or_insert(file);
            }
            if let Some(profiles) = search.profiles.as_mut() {
                profiles.load_titles(repo.as_ref(), &title_ids).await?;
            }
            search
                .backoffs
                .start_title(rows.iter().map(|row| row.media_file_id.clone()).collect());
            search.ocr_states = Some(
                rows.iter()
                    .filter_map(|row| Some((row.media_file_id.clone(), row.ocr_state?)))
                    .collect(),
            );
            let mut stopped = false;
            for row in &rows {
                if app.restore_coordinator().shutdown_workers.is_cancelled() {
                    return Ok(any_due);
                }
                if search.providers.as_ref().is_some_and(|providers| {
                    providers
                        .iter()
                        .all(|provider| search.circuit.is_open(&provider.config_id))
                }) {
                    stopped = true;
                    break;
                }
                let (Some(title), Some(mf)) = (
                    titles.get(&row.title_id),
                    files_by_id.get(row.media_file_id.as_str()),
                ) else {
                    continue;
                };
                if let Err(error) =
                    search_automatic_subtitles_for_file(app, title, mf, None, None, search).await
                {
                    warn!(%error, media_file_id = %mf.id, "automatic subtitle search failed");
                }
            }
            app.recompute_subtitle_missing(&title_ids).await?;
            if stopped {
                return Ok(any_due);
            }
            if rows.len() < SUBTITLE_CYCLE_PAGE {
                break;
            }
        }
    }
    Ok(any_due)
}

/// What became of one subtitle searched again for a better one.
enum SubtitleUpgradeStep {
    /// The subtitle is no longer upgraded: edited, gone, no longer wanted,
    /// or its title frozen.
    Drop,
    /// Nothing clearly better yet, or the attempt failed; search again later.
    Later,
    /// Replaced. The new subtitle's own row, when it is below a full match,
    /// is already saved.
    Replaced,
}

/// What every subtitle of one upgrade pass shares, read once per pass: the
/// verification depth, and each library's roots and each root's recycle bin
/// as the pass first needs them.
pub(crate) struct SubtitleUpgradePass {
    depth: crate::VerificationDepth,
    roots: HashMap<(String, scryer_domain::MediaFacet), Vec<PathBuf>>,
    bins: HashMap<PathBuf, crate::recycle_bin::RecycleBinConfig>,
}

impl SubtitleUpgradePass {
    pub(crate) fn new(depth: crate::VerificationDepth) -> Self {
        Self {
            depth,
            roots: HashMap::new(),
            bins: HashMap::new(),
        }
    }

    /// The root that holds `path` and its recycle bin, when that bin takes
    /// files. `None` when it does not: nothing may be replaced then.
    pub(crate) async fn usable_bin(
        &mut self,
        app: &AppUseCase,
        title: &Title,
        path: &Path,
    ) -> AppResult<Option<(PathBuf, crate::recycle_bin::RecycleBinConfig)>> {
        let key = (title.library_id.clone(), title.facet.clone());
        if !self.roots.contains_key(&key) {
            let roots = crate::library::user_delete::normalize_root_folders(
                app.root_folders_for_library(&title.library_id, &title.facet)
                    .await?,
                title.facet.clone(),
            )?;
            self.roots.insert(key.clone(), roots);
        }
        let roots = &self.roots[&key];
        let root = crate::fs_safety::containing_root_for_path(path, roots)?;
        if !self.bins.contains_key(&root) {
            let config = app
                .recycle_bin_config_for_media_root_path(Some(&root))
                .await;
            self.bins.insert(root.clone(), config);
        }
        let config = &self.bins[&root];
        Ok((config.enabled && config.cleanup_enabled).then(|| (root, config.clone())))
    }
}

/// Search again for the subtitles Scryer chose below a full match that are
/// due, and replace one only with a clearly better subtitle. A facet turned
/// off for the instance is frozen: its rows are neither worked nor dropped.
/// Two reads when nothing is due, the facets and one bounded page, and no
/// write. Returns whether any was due.
async fn run_subtitle_upgrade_pass(
    app: &AppUseCase,
    search: &mut AutomaticSubtitleSearch,
) -> AppResult<bool> {
    use crate::subtitles::upgrade;
    let settings = search.settings(app).await?;
    if !settings.enabled || !settings.upgrade_enabled {
        return Ok(false);
    }
    let repo = app.services.workflow.subtitle_wanted.clone();
    let now = app.runtime.environment.now();
    let disabled_facets = app.disabled_facets().await?;
    let due = repo
        .list_due_subtitle_upgrades(now, &disabled_facets, upgrade::SUBTITLE_UPGRADE_PASS_LIMIT)
        .await?;
    if due.is_empty() {
        return Ok(false);
    }
    let mut media_file_ids = due
        .iter()
        .map(|row| row.media_file_id.clone())
        .collect::<Vec<_>>();
    media_file_ids.sort();
    media_file_ids.dedup();
    let downloads = app
        .services
        .workflow
        .subtitle_downloads
        .list_for_media_files(&media_file_ids)
        .await?
        .into_iter()
        .map(|download| (download.id.clone(), download))
        .collect::<HashMap<_, _>>();
    let mut title_ids = due
        .iter()
        .map(|row| row.title_id.clone())
        .collect::<Vec<_>>();
    title_ids.sort();
    title_ids.dedup();
    let titles = app
        .services
        .catalog
        .titles
        .get_by_ids(&title_ids)
        .await?
        .into_iter()
        .map(|title| (title.id.clone(), title))
        .collect::<HashMap<_, _>>();
    let files = app
        .services
        .library
        .media_files
        .list_media_files_by_ids(&media_file_ids)
        .await?;
    // File rows carry no episode: it is taken from each file's links.
    let unnamed = files
        .iter()
        .filter(|file| file.episode_id.is_none())
        .map(|file| file.id.clone())
        .collect::<Vec<_>>();
    let mut links = HashMap::<String, Vec<String>>::new();
    if !unnamed.is_empty() {
        for (file_id, episode_id) in app
            .services
            .library
            .media_files
            .list_media_file_episode_ids(&unnamed)
            .await?
        {
            links.entry(file_id).or_default().push(episode_id);
        }
    }
    let mut files_by_id = HashMap::with_capacity(files.len());
    for file in &files {
        let links = links.get(&file.id).map_or(&[][..], Vec::as_slice);
        files_by_id.insert(
            file.id.as_str(),
            with_subtitle_episode(app, file, Some(links)).await?,
        );
    }
    let wanted_episodes = files_by_id
        .values()
        .filter_map(|file| Some((file.title_id.as_str(), file.episode_id.as_deref()?)))
        .collect::<Vec<_>>();
    let episodes = SubtitleEpisodeLookup::read(app, &wanted_episodes).await;
    let mut blocklists = HashMap::<String, Vec<SubtitleBlocklistEntry>>::new();
    for entry in app
        .services
        .workflow
        .subtitle_downloads
        .list_blocklist_for_media_files(&media_file_ids)
        .await?
    {
        blocklists
            .entry(entry.media_file_id.clone())
            .or_default()
            .push(entry);
    }
    if let Some(profiles) = search.profiles.as_mut() {
        profiles.load_titles(repo.as_ref(), &title_ids).await?;
    }
    let mut pass = SubtitleUpgradePass {
        depth: app.resolve_verification_depth().await,
        roots: HashMap::new(),
        bins: HashMap::new(),
    };

    let mut dropped = Vec::new();
    let mut later = Vec::new();
    for row in &due {
        if app.restore_coordinator().shutdown_workers.is_cancelled() {
            break;
        }
        if search.providers.as_ref().is_some_and(|providers| {
            providers
                .iter()
                .all(|provider| search.circuit.is_open(&provider.config_id))
        }) {
            break;
        }
        let download = downloads.get(&row.subtitle_download_id);
        let title = titles.get(&row.title_id);
        if title.is_some_and(|title| disabled_facets.contains(&title.facet)) {
            continue;
        }
        let file = files_by_id
            .get(row.media_file_id.as_str())
            .map(std::borrow::Cow::as_ref);
        let (Some(download), Some(title), Some(file)) = (download, title, file) else {
            dropped.push(row.subtitle_download_id.clone());
            continue;
        };
        if row.expires_at <= now
            || download.source_kind != ExternalSubtitleSourceKind::Downloaded
            || download.media_file_id != file.id
            || file.title_id != title.id
        {
            dropped.push(row.subtitle_download_id.clone());
            continue;
        }
        let watched = WatchedSubtitle {
            title,
            file,
            episode: episodes.context(title, file),
            download,
            row,
            blocklist: blocklists.get(&file.id).map_or(&[], Vec::as_slice),
        };
        match upgrade_subtitle_download(app, watched, search, &mut pass).await {
            Ok(SubtitleUpgradeStep::Drop | SubtitleUpgradeStep::Replaced) => {
                dropped.push(row.subtitle_download_id.clone())
            }
            Ok(SubtitleUpgradeStep::Later) => later.push(row.subtitle_download_id.clone()),
            Err(error) => {
                warn!(%error, media_file_id = %file.id, "subtitle upgrade search failed");
                later.push(row.subtitle_download_id.clone());
            }
        }
    }
    repo.delete_subtitle_upgrades(&dropped).await?;
    repo.reschedule_subtitle_upgrades(&later, upgrade::next_upgrade_due(now))
        .await?;
    Ok(true)
}

/// One subtitle an upgrade pass works, with what the pass read for it before
/// its first search.
struct WatchedSubtitle<'a> {
    title: &'a Title,
    /// The video file, carrying its [`subtitle_episode_id`].
    file: &'a TitleMediaFile,
    episode: SubtitleEpisodeContext,
    download: &'a SubtitleDownload,
    row: &'a crate::subtitles::upgrade::SubtitleUpgradeRow,
    /// The file's blocklist.
    blocklist: &'a [SubtitleBlocklistEntry],
}

/// Search once more for a clearly better subtitle than the one watched and,
/// when one is found, put it in its place. The old file goes to the recycle
/// bin only while it holds exactly what Scryer left there.
async fn upgrade_subtitle_download(
    app: &AppUseCase,
    watched: WatchedSubtitle<'_>,
    search: &mut AutomaticSubtitleSearch,
    pass: &mut SubtitleUpgradePass,
) -> AppResult<SubtitleUpgradeStep> {
    let WatchedSubtitle {
        title,
        file: mf,
        episode: episode_context,
        download,
        row,
        blocklist,
    } = watched;
    use crate::subtitles::upgrade::{self, SubtitleSwap, SubtitleSwapRequest};
    let guard_key = format!("subtitle-file:{}", mf.id);
    let _guard = tokio::select! {
        biased;
        _ = app.restore_coordinator().shutdown_workers.cancelled() => {
            return Ok(SubtitleUpgradeStep::Later);
        }
        guard = app.runtime.jobs.interactive_operation_guards.acquire(&guard_key) => guard,
    };
    let settings = search.settings(app).await?;
    let profile = search.profile_for(app, title).await?;
    let Some(pref) = watched_subtitle_preference(
        profile.languages(),
        &download.language,
        download.forced,
        download.hearing_impaired,
    ) else {
        return Ok(SubtitleUpgradeStep::Drop);
    };
    if search.providers.is_none() {
        search.providers = Some(configured_runtime_subtitle_providers(app, &settings).await?);
    }
    let providers = search.providers.as_deref().expect("providers initialized");
    let media_kind = subtitle_media_kind(title);
    let kind = subtitle_score_kind(media_kind);
    let min_score = subtitle_minimum_raw_score(
        media_kind,
        settings.minimum_score_series,
        settings.minimum_score_movie,
    )
    .max(
        row.score
            .saturating_add(upgrade::clearly_better_margin(kind)),
    );
    // No provider search or download is spent while the old subtitle could
    // not go to the recycle bin.
    let old_path = stored_path_to_path_buf(&download.file_path);
    // A subtitle under no library root has no recycle bin, and never will
    // while it stays there: it is never upgraded.
    let usable = match pass.usable_bin(app, title, &old_path).await {
        Err(error)
            if crate::delete_refusal::DeleteRefusal::of_validation(&error)
                == Some(crate::delete_refusal::DeleteRefusal::PathOutsideRoots) =>
        {
            return Ok(SubtitleUpgradeStep::Drop);
        }
        usable => usable?,
    };
    let Some((root, config)) = usable else {
        return Ok(SubtitleUpgradeStep::Later);
    };
    let file_path = stored_path_to_path_buf(&mf.file_path);
    let query = build_subtitle_query(
        title,
        mf,
        &episode_context,
        std::slice::from_ref(&pref.code),
        pref.hearing_impaired.provider_filter(),
        settings.include_ai_translated,
        settings.include_machine_translated,
    );
    let found = search_subtitle_providers_reporting(
        app,
        providers,
        file_path.as_path(),
        &query,
        min_score,
        Some(&mut search.circuit),
    )
    .await?;
    let candidates = found
        .matches
        .iter()
        .filter(|candidate| {
            // File ids are each provider's own.
            let current = download.provider.as_deref() == Some(candidate.provider.as_str())
                && download.provider_file_id.as_deref()
                    == Some(candidate.provider_file_id.as_str());
            !current
                && !blocklist.iter().any(|entry| {
                    entry.provider == candidate.provider
                        && entry.provider_file_id == candidate.provider_file_id
                })
                && !search.unusable_files.contains(&(
                    candidate.provider.clone(),
                    candidate.provider_file_id.clone(),
                ))
        })
        .collect::<Vec<_>>();
    let Some(best) = best_automatic_subtitle(&candidates, &pref, min_score)
        .filter(|best| upgrade::is_clearly_better(kind, row.score, best.score))
    else {
        return Ok(SubtitleUpgradeStep::Later);
    };

    let provider = runtime_subtitle_provider_for_download(
        app,
        &settings,
        &best.provider,
        best.provider_config_id.as_deref(),
    )
    .await?;
    if search.circuit.is_open(&provider.config_id) {
        return Ok(SubtitleUpgradeStep::Later);
    }
    let Some(lease) = admit_subtitle_provider(
        app,
        &provider,
        SchedulerIntent::SubtitleDownload,
        SchedulerOperation::Download,
        SubtitleAdmissionFailureMode::OmitProvider,
    )
    .await?
    else {
        return Ok(SubtitleUpgradeStep::Later);
    };
    let fetched = crate::subtitles::download::fetch_subtitle_file(
        &provider,
        &best.provider_file_id,
        &best.language,
        crate::subtitles::download::SubtitleDownloadSelection {
            season: query.season,
            episode: query.episode,
            absolute_episode: query.absolute_episode,
            community_season: query.community_entry.as_ref().map(|entry| entry.season),
            community_episode: query.community_entry.as_ref().map(|entry| entry.episode),
            archive_provider: app
                .services
                .integrations
                .archive_extractor_plugin_provider
                .available()
                .cloned(),
            replaceable_paths: Vec::new(),
            cleaner: download_cleaner(app, &settings, &best.language),
        },
    )
    .await;
    match &fetched {
        Ok(_) => search.circuit.record_download_success(&provider.config_id),
        Err(failure) => match classify_cycle_download_failure(failure) {
            CycleDownloadFailure::FileUnusable => {
                search
                    .unusable_files
                    .insert((best.provider.clone(), best.provider_file_id.clone()));
            }
            CycleDownloadFailure::Provider => {
                search.circuit.record_download_failure(&provider.config_id);
            }
            CycleDownloadFailure::Other => {}
        },
    }
    record_subtitle_scheduler_feedback(
        app,
        &provider,
        Some(lease),
        match &fetched {
            Ok(_) => SchedulerFeedbackOutcome::Success,
            Err(failure) => subtitle_scheduler_outcome_for_error(&failure.error),
        },
        match &fetched {
            Ok(_) => None,
            Err(failure) => subtitle_retry_after_from_error(&failure.error),
        },
        match &fetched {
            Ok(_) => RateLimitCooldownAction::None,
            Err(failure) => subtitle_cooldown_action_from_error(&failure.error),
        },
    )
    .await;
    let (language, new_file) = fetched.map_err(|failure| failure.error)?;
    let new_path = crate::subtitles::download::build_subtitle_path(
        file_path.as_path(),
        &language,
        &new_file.format,
        best.forced,
        best.hearing_impaired,
    );

    let swap = upgrade::swap_subtitle_file(SubtitleSwapRequest {
        config: &config,
        old_path: &old_path,
        recorded_hash: &row.content_hash,
        new_path: &new_path,
        new_content: &new_file.content,
        title_id: &title.id,
        media_root: Some(path_to_stored_string(&root)),
        depth: pass.depth,
        reason: upgrade::SUBTITLE_UPGRADE_RECYCLE_REASON,
        access: crate::disk::Access::Default,
    })
    .await?;
    match swap {
        // The same provider file is never fetched again for this subtitle.
        SubtitleSwap::Edited | SubtitleSwap::DestinationTaken => {
            return Ok(SubtitleUpgradeStep::Drop);
        }
        SubtitleSwap::BinUnavailable => return Ok(SubtitleUpgradeStep::Later),
        SubtitleSwap::Replaced => {}
    }

    let record = SubtitleDownload {
        id: scryer_domain::Id::new().0,
        media_file_id: mf.id.clone(),
        title_id: title.id.clone(),
        episode_id: mf.episode_id.clone(),
        source_kind: ExternalSubtitleSourceKind::Downloaded,
        language: best.language.clone(),
        provider: Some(best.provider.clone()),
        provider_file_id: Some(best.provider_file_id.clone()),
        file_path: path_to_stored_string(&new_path),
        score: Some(best.score),
        hearing_impaired: best.hearing_impaired,
        forced: best.forced,
        ai_translated: best.ai_translated,
        machine_translated: best.machine_translated,
        uploader: best.uploader.clone(),
        release_info: best.release_info.clone(),
        synced: false,
        downloaded_at: Utc::now().to_rfc3339(),
    };
    // The file on disk is already right; a record that cannot be written is
    // logged, and the replaced subtitle is watched no more either way.
    if let Err(error) = app
        .services
        .workflow
        .subtitle_downloads
        .replace_upgraded(&record, &download.id)
        .await
    {
        tracing::error!(
            %error,
            media_file_id = %mf.id,
            path = %new_path.display(),
            "subtitle replaced on disk but its record could not be written"
        );
        return Ok(SubtitleUpgradeStep::Replaced);
    }
    let sync_result = maybe_sync_downloaded_subtitle(
        app,
        read_subtitle_sync_settings(&settings),
        query.media_kind,
        file_path.as_path(),
        &mf.id,
        &new_path,
        Some(record.id.as_str()),
        Some(best.score),
        best.forced,
    )
    .await;
    info!(
        title = %title.name,
        language = %pref.code,
        provider = %best.provider,
        old_score = row.score,
        score = best.score,
        path = %new_path.display(),
        "subtitle replaced by a better one; the old one is in the recycle bin"
    );
    app.emit_subtitle_downloaded_event(
        None,
        title,
        subtitle_downloaded_event_data(
            title,
            mf.id.as_str(),
            mf.episode_id.as_deref(),
            &new_path,
            pref.code.clone(),
            best.provider.clone(),
            sync_result.as_ref(),
        ),
    )
    .await;
    if let Some(next) =
        next_upgrade_row(app, &settings, kind, &record, &new_path, row.expires_at).await
        && let Err(error) = app
            .services
            .workflow
            .subtitle_wanted
            .save_subtitle_upgrade(&next)
            .await
    {
        warn!(%error, media_file_id = %mf.id, "the new subtitle is not watched for upgrades");
    }
    Ok(SubtitleUpgradeStep::Replaced)
}

/// The upgrade row of a subtitle that replaced another, while it is still
/// below a full match and inside the first one's window.
async fn next_upgrade_row(
    app: &AppUseCase,
    settings: &AppSubtitleSettings,
    kind: SubtitleScoreKind,
    record: &SubtitleDownload,
    path: &Path,
    expires_at: chrono::DateTime<Utc>,
) -> Option<crate::subtitles::upgrade::SubtitleUpgradeRow> {
    use crate::subtitles::upgrade;
    let score = record.score?;
    if !settings.upgrade_enabled || upgrade::is_full_match(kind, score) {
        return None;
    }
    let due_at = upgrade::next_upgrade_due(app.runtime.environment.now());
    if due_at >= expires_at {
        return None;
    }
    // A link or an oversized file is not watched.
    let bytes = crate::subtitles::manual::read_subtitle(path).await.ok()?;
    Some(upgrade::SubtitleUpgradeRow {
        subtitle_download_id: record.id.clone(),
        media_file_id: record.media_file_id.clone(),
        title_id: record.title_id.clone(),
        score,
        content_hash: upgrade::subtitle_content_hash(&bytes),
        attempts: 0,
        due_at,
        expires_at,
    })
}

/// The profile entry a watched subtitle was downloaded for: its language,
/// its forced flag, and a hearing-impaired mode that takes the kind it is. A
/// profile may hold one entry that excludes hearing-impaired subtitles and one
/// that requires them for the same language.
fn watched_subtitle_preference(
    preferences: Vec<SubtitleLanguagePref>,
    language: &str,
    forced: bool,
    hearing_impaired: bool,
) -> Option<SubtitleLanguagePref> {
    preferences.into_iter().find(|pref| {
        pref.code == language
            && pref.forced == forced
            && pref.hearing_impaired.admits(hearing_impaired)
    })
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use crate::subtitles::wanted::SubtitleHearingImpaired;
    use chrono::Utc;

    #[test]
    fn a_watched_subtitle_keeps_the_entry_that_takes_its_kind() {
        let entry = |hearing_impaired| SubtitleLanguagePref {
            code: "eng".to_string(),
            hearing_impaired,
            forced: false,
        };
        let both = || {
            vec![
                entry(SubtitleHearingImpaired::Exclude),
                entry(SubtitleHearingImpaired::Require),
            ]
        };
        let chosen = |preferences, hearing_impaired| {
            watched_subtitle_preference(preferences, "eng", false, hearing_impaired)
                .map(|pref| pref.hearing_impaired)
        };

        assert_eq!(chosen(both(), true), Some(SubtitleHearingImpaired::Require));
        assert_eq!(
            chosen(both(), false),
            Some(SubtitleHearingImpaired::Exclude)
        );
        // One entry that takes either kind serves both.
        let either = || vec![entry(SubtitleHearingImpaired::Accept)];
        assert_eq!(
            chosen(either(), true),
            Some(SubtitleHearingImpaired::Accept)
        );
        assert_eq!(
            chosen(either(), false),
            Some(SubtitleHearingImpaired::Accept)
        );
        // No entry takes it any more: the watch is dropped.
        assert_eq!(
            chosen(vec![entry(SubtitleHearingImpaired::Exclude)], true),
            None
        );
    }
    use scryer_domain::{ExternalId, MediaFacet, Title};

    #[test]
    fn sync_warnings_keep_the_values_job_summaries_store() {
        let cases = [
            (SubtitleSyncWarning::SyncFailed, "sync_failed"),
            (
                SubtitleSyncWarning::Skipped(sync::SyncSkipReason::SubtitleSyncPluginRequired),
                "subtitle_sync_plugin_required",
            ),
            (
                SubtitleSyncWarning::Skipped(sync::SyncSkipReason::UnsupportedSubtitleFormat),
                "unsupported_subtitle_format",
            ),
            (
                SubtitleSyncWarning::Skipped(sync::SyncSkipReason::AudioDecodeFailed),
                "audio_decode_failed",
            ),
            (
                SubtitleSyncWarning::Skipped(sync::SyncSkipReason::NotEnoughReferenceSpans),
                "not_enough_reference_spans",
            ),
            (
                SubtitleSyncWarning::Skipped(sync::SyncSkipReason::WeakAlignment),
                "weak_alignment",
            ),
            (
                SubtitleSyncWarning::Skipped(sync::SyncSkipReason::LowAlignmentConsistency),
                "low_alignment_consistency",
            ),
            (
                SubtitleSyncWarning::Skipped(sync::SyncSkipReason::OffsetExceedsMaximum),
                "offset_exceeds_maximum",
            ),
        ];
        for (warning, stored) in cases {
            assert_eq!(
                serde_json::to_value(warning).expect("a warning serializes"),
                serde_json::Value::String(stored.to_owned())
            );
        }
        assert_eq!(
            subtitle_sync_warning(None),
            Some(SubtitleSyncWarning::SyncFailed)
        );
    }

    #[test]
    fn subtitle_minimum_settings_are_percentages_converted_to_raw_scores() {
        assert_eq!(
            subtitle_minimum_raw_score(SubtitleMediaKind::Episode, 90, 70),
            324
        );
        assert_eq!(
            subtitle_minimum_raw_score(SubtitleMediaKind::Movie, 90, 70),
            84
        );
    }

    #[test]
    fn subtitle_sync_threshold_settings_are_percentages_converted_to_raw_scores() {
        let settings = SubtitleSyncSettings {
            enabled: true,
            threshold_series: 90,
            threshold_movie: 70,
            max_offset_seconds: 60,
        };

        assert_eq!(settings.threshold_for(SubtitleMediaKind::Episode), 324);
        assert_eq!(settings.threshold_for(SubtitleMediaKind::Movie), 84);
    }

    #[test]
    fn subtitle_retry_after_parser_extracts_seconds_from_rate_limit_errors() {
        let error =
            AppError::Repository("subtitle provider rate limited, retry after 42s".to_string());

        assert_eq!(
            subtitle_retry_after_from_error(&error),
            Some(Duration::from_secs(42))
        );
        assert_eq!(
            subtitle_scheduler_outcome_for_error(&error),
            SchedulerFeedbackOutcome::RateLimited
        );
        assert_eq!(
            subtitle_cooldown_action_from_error(&error),
            RateLimitCooldownAction::RecordFallback
        );
    }

    fn staged_failure(
        stage: crate::subtitles::download::SubtitleDownloadStage,
        error: AppError,
    ) -> crate::subtitles::download::SubtitleDownloadFailure {
        crate::subtitles::download::SubtitleDownloadFailure { stage, error }
    }

    #[test]
    fn an_archive_the_extractor_cannot_use_is_unusable_for_the_cycle() {
        use crate::subtitles::download::SubtitleDownloadStage;
        // The extractor's own failure travels typed, whatever it says.
        for error in [
            AppError::ArchiveExtractionFailed {
                message: "failed to read ZIP archive".to_string(),
            },
            AppError::ArchivePasswordRequired {
                message: "subtitle archive requires a password".to_string(),
            },
        ] {
            assert_eq!(
                classify_cycle_download_failure(&staged_failure(
                    SubtitleDownloadStage::Extraction,
                    error
                )),
                CycleDownloadFailure::FileUnusable
            );
        }
        // Not finding this episode inside a season pack is about the episode,
        // not the archive: another episode may still use it.
        assert_eq!(
            classify_cycle_download_failure(&staged_failure(
                SubtitleDownloadStage::Extraction,
                AppError::validation_refused(
                    crate::SubtitleReason::ArchiveSubtitleNotFound,
                    "subtitle archive did not contain a supported subtitle file",
                ),
            )),
            CycleDownloadFailure::Other
        );
    }

    #[test]
    fn a_provider_not_found_blames_the_file_and_other_provider_errors_blame_the_provider() {
        use crate::subtitles::download::SubtitleDownloadStage;
        let gone = AppError::plugin_failed(
            &scryer_plugin_sdk::PluginError {
                code: scryer_plugin_sdk::PluginErrorCode::from(crate::plugin_codes::ITEM_NOT_FOUND),
                public_message: "synthetic file is gone".to_string(),
                debug_message: None,
                retry_after_seconds: None,
                details: None,
            },
            "subtitle_download",
        );
        assert_eq!(
            classify_cycle_download_failure(&staged_failure(SubtitleDownloadStage::Provider, gone)),
            CycleDownloadFailure::FileUnusable
        );
        assert_eq!(
            classify_cycle_download_failure(&staged_failure(
                SubtitleDownloadStage::Provider,
                AppError::NotFound("synthetic file".to_string()),
            )),
            CycleDownloadFailure::FileUnusable
        );
        assert_eq!(
            classify_cycle_download_failure(&staged_failure(
                SubtitleDownloadStage::Provider,
                AppError::Repository("synthetic deadline".to_string()),
            )),
            CycleDownloadFailure::Provider
        );
        // An extraction failure never counts against the provider.
        assert_eq!(
            classify_cycle_download_failure(&staged_failure(
                SubtitleDownloadStage::Extraction,
                AppError::Repository("synthetic scratch failure".to_string()),
            )),
            CycleDownloadFailure::Other
        );
    }

    #[test]
    fn a_successful_search_does_not_reset_a_run_of_failed_downloads() {
        let mut circuit = SubtitleProviderCircuit::default();
        for _ in 0..SUBTITLE_PROVIDER_CIRCUIT_THRESHOLD - 1 {
            circuit.record_success("lagging-config");
            assert_eq!(circuit.record_download_failure("lagging-config"), None);
        }
        circuit.record_success("lagging-config");
        assert_eq!(
            circuit.record_download_failure("lagging-config"),
            Some(SUBTITLE_PROVIDER_CIRCUIT_THRESHOLD)
        );
        assert!(circuit.is_open("lagging-config"));
    }

    fn sample_title(facet: MediaFacet, year: Option<i32>) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".into(),
            name: "Canonical Title".into(),
            library_id: scryer_domain::default_library_id_for_facet(&facet),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            facet,
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![ExternalId::new("imdb", "tt7654321")],
            created_by: None,
            created_at: Utc::now(),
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
            aliases: vec!["Canonical Alt".into()],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn sample_media_file(
        scene_name: Option<&str>,
        grabbed_release_title: Option<&str>,
    ) -> crate::TitleMediaFile {
        crate::TitleMediaFile {
            analysis_details: Default::default(),
            analysis_attempt: None,
            analysis_attempt_of_this_source: false,
            id: "mf-1".into(),
            title_id: "title-1".into(),
            episode_id: Some("episode-1".into()),
            series_movie_link_ids: Vec::new(),
            role: crate::MediaFileRole::Primary,
            profile_slot: crate::ProfileSlot::main(),
            file_path: "/tmp/video.mkv".into(),
            size_bytes: 1024,
            announced_size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
            content_hashes: None,
            quality_label: None,
            scan_status: crate::MediaFileScanStatus::Scanned,
            created_at: Utc::now().to_rfc3339(),
            video_codec: None,
            video_width: None,
            video_height: None,
            video_bitrate_kbps: None,
            video_bit_depth: None,
            video_hdr_format: None,
            dovi_profile: None,
            dovi_bl_compat_id: None,
            video_frame_rate: None,
            video_profile: None,
            audio_codec: None,
            audio_profile: None,
            audio_channels: None,
            audio_bitrate_kbps: None,
            audio_languages: vec![],
            audio_streams: vec![],
            subtitle_languages: vec![],
            subtitle_codecs: vec![],
            subtitle_streams: vec![],
            has_multiaudio: false,
            duration_seconds: None,
            num_chapters: None,
            container_format: None,
            scene_name: scene_name.map(str::to_string),
            release_group: Some("fallback-group".into()),
            source_type: Some("BluRay".into()),
            resolution: Some("720p".into()),
            video_codec_parsed: Some(
                crate::release_parser::VideoCodec::parse("x265").expect("parse codec"),
            ),
            audio_codec_parsed: Some("DTS".into()),
            audio_channels_parsed: None,
            acquisition_score: None,
            scoring_log: None,
            indexer_source: None,
            grabbed_release_title: grabbed_release_title.map(str::to_string),
            grabbed_at: None,
            edition: None,
            original_file_path: None,
            release_hash: None,
            release_listing_json: None,
            arr_file_evidence: None,
            source: None,
        }
    }

    /// Two cours TVDB files as one 24-episode season, then a second TVDB
    /// season that is one community entry numbered on from 1.
    fn split_cour_bridge(source: NumberingBridgeSource) -> AnimeNumberingBridge {
        let season = |index: i32,
                      anilist_id: i64,
                      title: &str,
                      tvdb_season: i32,
                      tvdb_start: i32,
                      tvdb_end: i32| scryer_domain::AnimeCommunitySeason {
            season_number: None,
            display_title: None,
            index,
            anidb_id: Some(anilist_id + 1000),
            anilist_id: Some(anilist_id),
            mal_id: Some(anilist_id + 2000),
            titles: vec![title.to_string(), "  ".to_string()],
            ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                community_episode_start: 1,
                community_episode_end: Some(tvdb_end - tvdb_start + 1),
                tvdb_season,
                tvdb_episode_start: tvdb_start,
                tvdb_episode_end: Some(tvdb_end),
            }],
            absolute_start: None,
            contiguous_absolute_start: None,
            episode_count: Some(tvdb_end - tvdb_start + 1),
        };
        AnimeNumberingBridge {
            generated_on: "2026-09-01".to_string(),
            corroborating_order: None,
            source,
            seasons: vec![
                season(1, 101, "Synthetic Cour", 1, 1, 12),
                season(2, 102, "Synthetic Cour Part 2", 1, 13, 24),
                season(3, 103, "Synthetic Cour Second Season", 2, 1, 12),
            ],
        }
    }

    #[test]
    fn subtitle_community_entry_numbers_the_episode_inside_its_cour() {
        let title = sample_title(MediaFacet::Anime, None);
        let bridge = split_cour_bridge(NumberingBridgeSource::AnimeCommunity);

        let entry = subtitle_community_entry(&title, &bridge, 1, 13).expect("covered episode");

        assert_eq!(
            entry,
            SubtitleCommunityEntry {
                season: 2,
                episode: 1,
                anilist_id: Some(102),
                anidb_id: Some(1102),
                mal_id: Some(2102),
                titles: vec!["Synthetic Cour Part 2".to_string()],
            }
        );
        assert_eq!(
            subtitle_community_entry(&title, &bridge, 2, 5)
                .map(|entry| (entry.season, entry.episode)),
            Some((3, 5))
        );
        assert_eq!(subtitle_community_entry(&title, &bridge, 3, 1), None);
    }

    #[test]
    fn subtitle_community_entry_ignores_tvdb_order_and_unadmitted_bridges() {
        let title = sample_title(MediaFacet::Anime, None);
        let alternate = split_cour_bridge(NumberingBridgeSource::TvdbAlternate);
        assert_eq!(subtitle_community_entry(&title, &alternate, 1, 13), None);

        let mut official = sample_title(MediaFacet::Anime, None);
        official.options.release_numbering = Some(scryer_domain::ReleaseNumbering::Official);
        let community = split_cour_bridge(NumberingBridgeSource::AnimeCommunity);
        assert_eq!(subtitle_community_entry(&official, &community, 1, 13), None);
    }

    #[test]
    fn episode_external_ids_fall_back_to_the_tmdb_episode_id_without_a_tvdb_id() {
        let mut episode = scryer_domain::Episode {
            layout: None,
            id: "episode-1".into(),
            title_id: "title-1".into(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".into()),
            season_number: Some("1".into()),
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
            tmdb_id: Some("4101".into()),
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        };

        let ids = episode_external_ids(&episode);
        assert_eq!(ids.get("tmdb"), Some(&vec!["4101".to_string()]));
        assert_eq!(ids.get("tvdb"), None);

        episode.tvdb_id = Some("9001".into());
        let ids = episode_external_ids(&episode);
        assert_eq!(ids.get("tvdb"), Some(&vec!["9001".to_string()]));
        assert_eq!(
            ids.get("tmdb"),
            None,
            "a TVDB episode keeps its ids unchanged"
        );
    }

    #[test]
    fn subtitle_external_ids_prefers_scoped_anime_ids_over_title_level_ids() {
        let mut title = sample_title(MediaFacet::Anime, None);
        title
            .external_ids
            .push(ExternalId::new("anilist", "161645"));
        title.external_ids.push(ExternalId::new("mal", "54492"));

        let episode_context = SubtitleEpisodeContext {
            season: Some(2),
            episode: Some(23),
            absolute_episode: Some(47),
            community_entry: None,
            external_ids: BTreeMap::from([
                ("anilist".into(), vec!["176301".into()]),
                ("mal".into(), vec!["58514".into()]),
                ("tvdb".into(), vec!["1234567".into()]),
            ]),
        };

        let ids = subtitle_external_ids(&title, &episode_context);

        assert_eq!(
            ids.get("anilist").cloned().unwrap_or_default(),
            vec!["176301".to_string()]
        );
        assert_eq!(
            ids.get("mal").cloned().unwrap_or_default(),
            vec!["58514".to_string()]
        );
        assert_eq!(
            ids.get("tvdb").cloned().unwrap_or_default(),
            vec!["1234567".to_string()]
        );
        assert_eq!(
            ids.get("imdb").cloned().unwrap_or_default(),
            vec!["tt7654321".to_string()]
        );
    }

    #[test]
    fn build_subtitle_query_prefers_scene_release_metadata_over_grabbed_and_stored_fields() {
        let scene_name = "Silver.and.Sage.S01E01.1080p.WEB-DL.DDP5.1.H.264-NTb";
        let grabbed = "Wrong.Show.S01E01.720p.BluRay.x265-Different";
        let parsed = parse_release_metadata(scene_name);
        let title = sample_title(MediaFacet::Series, None);
        let media_file = sample_media_file(Some(scene_name), Some(grabbed));
        let episode_context = SubtitleEpisodeContext {
            season: Some(2),
            episode: Some(5),
            absolute_episode: Some(17),
            community_entry: None,
            external_ids: BTreeMap::new(),
        };

        let query = build_subtitle_query(
            &title,
            &media_file,
            &episode_context,
            &["eng".into()],
            Some(false),
            false,
            false,
        );

        assert_eq!(query.media_kind, SubtitleMediaKind::Episode);
        assert_eq!(query.title_candidates, release_title_candidates(&parsed));
        assert_eq!(query.release_group, parsed.release_group);
        assert_eq!(
            query.source,
            parsed.source.as_ref().map(ToString::to_string)
        );
        assert_eq!(
            query.video_codec,
            parsed.video_codec.as_ref().map(ToString::to_string)
        );
        assert_eq!(query.audio_codec, release_audio_codec(&parsed));
        assert_eq!(query.resolution, parsed.quality);
        assert_eq!(query.season, Some(2));
        assert_eq!(query.episode, Some(5));
        assert_eq!(query.absolute_episode, Some(17));
        assert_eq!(query.year, parsed.year);
    }

    #[test]
    fn build_subtitle_query_uses_grabbed_release_title_when_scene_name_is_missing() {
        let grabbed = "Silver.and.Sage.S01E01.1080p.WEB-DL.DDP5.1.H.264-NTb";
        let parsed = parse_release_metadata(grabbed);
        let title = sample_title(MediaFacet::Series, None);
        let media_file = sample_media_file(None, Some(grabbed));

        let query = build_subtitle_query(
            &title,
            &media_file,
            &SubtitleEpisodeContext::default(),
            &["eng".into()],
            None,
            false,
            false,
        );

        assert_eq!(query.title_candidates, release_title_candidates(&parsed));
        assert_eq!(query.release_group, parsed.release_group);
        assert_eq!(
            query.source,
            parsed.source.as_ref().map(ToString::to_string)
        );
        assert_eq!(
            query.video_codec,
            parsed.video_codec.as_ref().map(ToString::to_string)
        );
        assert_eq!(query.audio_codec, release_audio_codec(&parsed));
        assert_eq!(query.resolution, parsed.quality);
        assert_eq!(query.season, Some(1));
        assert_eq!(query.episode, Some(1));
    }

    #[test]
    fn build_subtitle_query_uses_media_analysis_when_release_labels_are_missing() {
        let scene_name = "Movie.Title.2024.BluRay-Group";
        let title = sample_title(MediaFacet::Movie, None);
        let mut media_file = sample_media_file(Some(scene_name), None);
        media_file.resolution = None;
        media_file.video_codec_parsed = None;
        media_file.audio_codec_parsed = None;
        media_file.video_codec =
            Some(crate::release_parser::VideoCodec::parse("h264").expect("parse codec"));
        media_file.video_height = Some(1080);
        media_file.audio_codec = Some("aac".into());
        media_file.audio_profile = Some("LC".into());

        let query = build_subtitle_query(
            &title,
            &media_file,
            &SubtitleEpisodeContext::default(),
            &["eng".into()],
            None,
            false,
            false,
        );

        assert_eq!(query.video_codec.as_deref(), Some("H.264"));
        assert_eq!(query.audio_codec.as_deref(), Some("AAC"));
        assert_eq!(query.resolution.as_deref(), Some("1080p"));
    }

    #[test]
    fn build_subtitle_query_keeps_movie_imdb_id_and_falls_back_to_release_year() {
        let scene_name = "Movie.Title.2024.1080p.WEB-DL.H.264-Group";
        let parsed = parse_release_metadata(scene_name);
        let title = sample_title(MediaFacet::Movie, None);
        let media_file = sample_media_file(Some(scene_name), None);

        let query = build_subtitle_query(
            &title,
            &media_file,
            &SubtitleEpisodeContext::default(),
            &["eng".into()],
            None,
            false,
            false,
        );

        assert_eq!(query.media_kind, SubtitleMediaKind::Movie);
        assert_eq!(query.imdb_id.as_deref(), Some("tt7654321"));
        assert!(query.series_imdb_id.is_none());
        assert_eq!(query.year, parsed.year);
    }
}
