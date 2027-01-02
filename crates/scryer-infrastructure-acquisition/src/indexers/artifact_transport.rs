use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use scryer_application::challenge_solver as solver;
use scryer_application::transport_proxy;
use scryer_application::{
    AppError, AppResult, ArtifactBytes, CONNECTION_TEST_INDEXER_ID, CapturedIndexerHttpResponse,
    IndexerConfigRepository, IndexerErrorOperation, IndexerPluginProvider, IndexerRequestResult,
    IndexerRequestTally, IndexerStatsTracker, NullIndexerStatsTracker, ProxyConfigRepository,
    RateLimitCooldownAction, ResolvedDownloadArtifact, extract_magnet_info_hash,
    is_valid_magnet_uri, normalize_torrent_info_hash,
};
use scryer_domain::{IndexerConfig, ProxyConfig};
use scryer_outbound_http::{
    DestinationKey, OutboundHttpClient, OutboundHttpError, PluginEgressPolicy, ProwlarrRefusal,
    RateLimitRegistry, RequestPolicy, generic_reqwest_client, prepare_plugin_http_target,
    prepare_plugin_http_target_from_url, proxy_reqwest_client,
};
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

const ARTIFACT_MAX_BYTES: usize = 32 * 1024 * 1024;
const SOLVER_RESPONSE_MAX_BYTES: usize = ARTIFACT_MAX_BYTES * 2;

/// A successful artifact HTTP response whose body has not been buffered.
pub struct ArtifactHttpResponse {
    pub response: reqwest::Response,
    pub tally: Box<IndexerRequestTally>,
    pub final_url: Option<String>,
    pub headers: Option<serde_json::Value>,
}

pub enum ArtifactFetchResponse {
    Http(ArtifactHttpResponse),
    Resolved(ResolvedDownloadArtifact),
}

/// Indexer-owned artifact transport. It intentionally owns solver selection and
/// artifact HTTP so download-client routing never acquires indexer credentials.
#[derive(Clone)]
pub struct IndexerArtifactTransport {
    outbound_http: OutboundHttpClient,
    proxy_clients: Arc<Mutex<HashMap<String, ArtifactProxyClient>>>,
    indexer_configs: Arc<dyn IndexerConfigRepository>,
    proxy_configs: Arc<dyn ProxyConfigRepository>,
    indexer_stats: Arc<dyn IndexerStatsTracker>,
    /// Lets an indexer that owns an authenticated grab flow resolve its own
    /// artifacts ahead of the host's direct, transport-proxy, and
    /// challenge-solver fetches.
    indexer_plugin_provider: Option<Arc<dyn IndexerPluginProvider>>,
}

const MAX_ARTIFACT_PROXY_CLIENTS: usize = 32;
const ARTIFACT_PROXY_CLIENT_TTL: Duration = Duration::from_mins(5);

struct ArtifactProxyClient {
    revision: String,
    endpoint: String,
    created_at: Instant,
    client: reqwest::Client,
}

/// How one artifact hop leaves the host.
#[derive(Clone, Copy)]
enum ArtifactEgress<'a> {
    /// Resolve and pin every hop through the guarded plugin target.
    Direct,
    /// Dial the operator's transport proxy instead. The destination is
    /// validated syntactically but not resolved here, because with
    /// `remote_dns` that name belongs to the proxy and may not resolve locally
    /// at all. The caller has already confirmed the URL matches the assigned
    /// indexer's origin.
    TransportProxy(&'a ProxyConfig),
}

/// How an indexer's assigned proxy takes part in its artifact fetches.
enum ArtifactProxyRoute {
    Direct,
    /// A transport or tunnel proxy solves nothing: the fetch is the direct
    /// fetch, dialled through the operator's proxy instead of straight out.
    TransportProxy(ProxyConfig),
    ChallengeSolver(ProxyConfig),
}

impl ArtifactProxyRoute {
    fn proxy(&self) -> Option<&ProxyConfig> {
        match self {
            Self::Direct => None,
            Self::TransportProxy(proxy) | Self::ChallengeSolver(proxy) => Some(proxy),
        }
    }
}

/// The cooldown an artifact fetch records for its indexer, and whether that
/// indexer is a Prowlarr child, whose refusals say why they were made.
#[derive(Clone, Debug)]
struct ArtifactCooldown {
    key: DestinationKey,
    prowlarr_child: bool,
}

impl ArtifactCooldown {
    fn for_indexer(config: &IndexerConfig) -> Self {
        Self {
            key: DestinationKey::from(config.rate_limit_domain_key()),
            prowlarr_child: config.is_prowlarr_nab_proxy(),
        }
    }

    #[cfg(test)]
    fn fixture() -> Self {
        Self {
            key: DestinationKey::from("fixture"),
            prowlarr_child: false,
        }
    }
}

impl IndexerArtifactTransport {
    pub fn new(
        indexer_configs: Arc<dyn IndexerConfigRepository>,
        proxy_configs: Arc<dyn ProxyConfigRepository>,
    ) -> Self {
        Self {
            outbound_http: OutboundHttpClient::new(
                generic_reqwest_client(),
                RateLimitRegistry::indexers(),
            ),
            proxy_clients: Arc::new(Mutex::new(HashMap::new())),
            indexer_configs,
            proxy_configs,
            indexer_stats: Arc::new(NullIndexerStatsTracker),
            indexer_plugin_provider: None,
        }
    }

    pub fn with_indexer_stats_tracker(mut self, stats: Arc<dyn IndexerStatsTracker>) -> Self {
        self.indexer_stats = stats;
        self
    }

    /// Enable indexer-owned grab resolution ahead of the host's direct,
    /// transport-proxy, and challenge-solver fetches. Indexers with no grab
    /// flow answer `None` and leave those paths unchanged.
    pub fn with_indexer_plugin_provider(
        mut self,
        indexer_plugin_provider: Arc<dyn IndexerPluginProvider>,
    ) -> Self {
        self.indexer_plugin_provider = Some(indexer_plugin_provider);
        self
    }

    /// Drain proxy health observations recorded by the fetches above into the
    /// repository. One drain, shared with the search path.
    pub async fn flush_proxy_health(&self) {
        solver::flush_solver_health(self.proxy_configs.as_ref()).await;
    }

    /// Resolve how the indexer's assigned proxy, if any, takes part in an
    /// artifact fetch. Fail-closed: an assignment that cannot be loaded or is
    /// disabled is an error, never "carry on unproxied".
    async fn proxy_route(&self, config: &IndexerConfig) -> AppResult<ArtifactProxyRoute> {
        let Some(proxy_id) = config.proxy_config_id.as_deref() else {
            return Ok(ArtifactProxyRoute::Direct);
        };
        let proxy = self
            .proxy_configs
            .get_by_id(proxy_id)
            .await?
            .ok_or_else(|| {
                AppError::DownloadSubmitUnavailable(
                    "The assigned indexer proxy is no longer available.".into(),
                )
            })?;
        // Prowlarr owns challenge handling for its parent and synchronized
        // children, so a challenge solver assigned there is ignored. Transport
        // and tunnel proxies only carry bytes and still apply.
        if proxy.is_challenge_solver()
            && (config.is_prowlarr_nab_proxy()
                || config.provider_type.trim().eq_ignore_ascii_case("prowlarr"))
        {
            return Ok(ArtifactProxyRoute::Direct);
        }
        if !proxy.is_enabled {
            return Err(AppError::DownloadSubmitUnavailable(
                "The assigned indexer proxy is disabled.".into(),
            ));
        }
        Ok(if proxy.is_challenge_solver() {
            ArtifactProxyRoute::ChallengeSolver(proxy)
        } else {
            ArtifactProxyRoute::TransportProxy(proxy)
        })
    }

    /// An indexer that owns an authenticated grab flow resolves the artifact
    /// itself: a private tracker will not serve the file to a bare fetch, and
    /// the plugin already holds that session. Providers without such a flow
    /// answer `None` and leave the transport paths untouched.
    async fn indexer_owned_artifact(
        &self,
        config: &IndexerConfig,
        proxy: Option<&ProxyConfig>,
        download_url: &str,
    ) -> AppResult<Option<ResolvedDownloadArtifact>> {
        let Some(provider) = self.indexer_plugin_provider.as_ref() else {
            return Ok(None);
        };
        let Some(client) = provider.client_for_provider_with_proxy(config, proxy) else {
            return Ok(None);
        };
        client.resolve_download(download_url).await
    }

    /// Reuse connection pools across artifact requests and redirect hops. The
    /// cache belongs to this transport, carries no indexer credentials, and
    /// never bypasses the route lookup or the redirect loop's per-hop checks.
    fn proxy_client(&self, proxy: &ProxyConfig) -> Result<reqwest::Client, String> {
        let revision = transport_proxy::transport_proxy_revision(proxy);
        // A restarted tunnel front must invalidate the pool even if settings
        // did not change. SSH also rechecks the current host-key decision here.
        let endpoint = transport_proxy::proxy_egress_url(proxy)?;
        let mut clients = self
            .proxy_clients
            .lock()
            .expect("artifact proxy client cache lock");
        clients.retain(|_, entry| entry.created_at.elapsed() < ARTIFACT_PROXY_CLIENT_TTL);
        if let Some(entry) = clients.get(&proxy.id)
            && entry.revision == revision
            && entry.endpoint == endpoint
        {
            return Ok(entry.client.clone());
        }
        clients.remove(&proxy.id);
        let client = transport_proxy::transport_proxied_reqwest_client_with_redirect_policy(
            proxy,
            "",
            reqwest::redirect::Policy::none(),
        )?;
        if clients.len() >= MAX_ARTIFACT_PROXY_CLIENTS
            && let Some(oldest) = clients
                .iter()
                .min_by_key(|(_, entry)| entry.created_at)
                .map(|(id, _)| id.clone())
        {
            clients.remove(&oldest);
        }
        clients.insert(
            proxy.id.clone(),
            ArtifactProxyClient {
                revision,
                endpoint,
                created_at: Instant::now(),
                client: client.clone(),
            },
        );
        Ok(client)
    }

    /// Pick the client and URL for one redirect hop under the chosen egress.
    async fn hop_target(
        &self,
        current: &url::Url,
        remaining: Duration,
        policy: &PluginEgressPolicy,
        egress: ArtifactEgress<'_>,
    ) -> AppResult<(reqwest::Client, url::Url)> {
        match egress {
            ArtifactEgress::Direct => {
                let target = timeout(
                    remaining,
                    prepare_plugin_http_target_from_url(
                        current.clone(),
                        "indexer download artifact",
                        policy,
                    ),
                )
                .await
                .map_err(|_| {
                    AppError::DownloadSubmitUnavailable(
                        "The download artifact fetch timed out.".into(),
                    )
                })?
                .map_err(|_| {
                    AppError::DownloadSubmitUnavailable(
                        "Scryer refused an unsafe download artifact destination.".into(),
                    )
                })?;
                Ok((target.client().clone(), target.url().clone()))
            }
            ArtifactEgress::TransportProxy(proxy) => {
                let url = scryer_outbound_http::validate_operator_http_url(
                    current.as_str(),
                    "indexer download artifact",
                )
                .map_err(|error| {
                    tracing::warn!(error = %error, "blocked unsafe indexer download artifact URL");
                    AppError::DownloadSubmitUnavailable(
                        "Scryer refused an unsafe download artifact destination.".into(),
                    )
                })?;
                let client = self.proxy_client(proxy).map_err(|message| {
                    transport_proxy::record_transport_proxy_failure(proxy, &message);
                    AppError::DownloadSubmitUnavailable(message)
                })?;
                Ok((client, url))
            }
        }
    }

    fn tally(&self, config: Option<&IndexerConfig>) -> IndexerRequestTally {
        IndexerRequestTally::new(
            config
                .map(|config| config.id.clone())
                .unwrap_or_else(|| CONNECTION_TEST_INDEXER_ID.to_string()),
            config
                .map(|config| config.name.clone())
                .unwrap_or_else(|| "indexer".to_string()),
            IndexerErrorOperation::IndexerAction,
            Arc::clone(&self.indexer_stats),
        )
    }

    /// Fetch a directly accessible artifact without buffering its body. Solver
    /// routes retain their existing buffered path because a solver may return
    /// the artifact inline rather than through a response stream.
    pub async fn fetch_response(
        &self,
        indexer_id: Option<&str>,
        download_url: &str,
    ) -> AppResult<Option<ArtifactFetchResponse>> {
        self.fetch_response_with_cancellation(indexer_id, download_url, &CancellationToken::new())
            .await
    }

    pub async fn fetch_response_with_cancellation(
        &self,
        indexer_id: Option<&str>,
        download_url: &str,
        cancellation: &CancellationToken,
    ) -> AppResult<Option<ArtifactFetchResponse>> {
        tokio::select! {
            _ = cancellation.cancelled() => Err(artifact_fetch_cancelled()),
            result = self.fetch_response_inner(indexer_id, download_url) => result,
        }
    }

    async fn fetch_response_inner(
        &self,
        indexer_id: Option<&str>,
        download_url: &str,
    ) -> AppResult<Option<ArtifactFetchResponse>> {
        let config = match indexer_id.map(str::trim).filter(|id| !id.is_empty()) {
            Some(id) => self.indexer_configs.get_by_id(id).await?.ok_or_else(|| {
                AppError::DownloadSubmitUnavailable(
                    "The indexer for this download artifact is no longer available.".into(),
                )
            })?,
            None => {
                let tally = self.tally(None);
                return self
                    .fetch_response_direct(
                        "indexer",
                        download_url,
                        scryer_outbound_http::STANDARD_HTTP_TIMEOUT,
                        &PluginEgressPolicy::default(),
                        None,
                        None,
                        tally,
                        ArtifactEgress::Direct,
                    )
                    .await
                    .map(Some);
            }
        };
        let policy = PluginEgressPolicy::for_operator_configured_url(&config.base_url);
        let destination_cooldown_key = ArtifactCooldown::for_indexer(&config);
        // Resolve the assigned proxy first: both the origin guard and the
        // indexer-owned grab below need it, and a misconfigured proxy must fail
        // the same way whichever path ends up resolving the artifact.
        let route = self.proxy_route(&config).await?;
        if route.proxy().is_some() && !artifact_domain_matches(&config.base_url, download_url) {
            return Err(AppError::validation_refused(
                crate::error_reasons::ArtifactReason::OriginMismatch,
                "Proxied download URL does not match the assigned indexer origin.",
            ));
        }
        if let Some(artifact) = self
            .indexer_owned_artifact(&config, route.proxy(), download_url)
            .await?
        {
            return Ok(Some(ArtifactFetchResponse::Resolved(artifact)));
        }
        let tally = self.tally(Some(&config));
        match route {
            ArtifactProxyRoute::Direct => self
                .fetch_response_direct(
                    &config.name,
                    download_url,
                    scryer_outbound_http::STANDARD_HTTP_TIMEOUT,
                    &policy,
                    Some(&config.base_url),
                    Some(destination_cooldown_key),
                    tally,
                    ArtifactEgress::Direct,
                )
                .await
                .map(Some),
            ArtifactProxyRoute::TransportProxy(proxy) => {
                let response = self
                    .fetch_response_direct(
                        solver::solver_provider_name(proxy.provider_type),
                        download_url,
                        scryer_outbound_http::effective_proxy_request_timeout(
                            proxy.request_timeout_seconds,
                        ),
                        &policy,
                        Some(&config.base_url),
                        Some(destination_cooldown_key),
                        tally,
                        ArtifactEgress::TransportProxy(&proxy),
                    )
                    .await?;
                transport_proxy::record_transport_proxy_success(&proxy);
                Ok(Some(response))
            }
            // Solver routes keep the buffered path: a solver may return the
            // artifact inline rather than through a response stream.
            ArtifactProxyRoute::ChallengeSolver(_) => Ok(None),
        }
    }

    pub async fn resolve(
        &self,
        indexer_id: Option<&str>,
        download_url: &str,
        info_hash_hint: Option<String>,
    ) -> AppResult<ResolvedDownloadArtifact> {
        self.resolve_with_cancellation(
            indexer_id,
            download_url,
            info_hash_hint,
            &CancellationToken::new(),
        )
        .await
    }

    pub async fn resolve_with_cancellation(
        &self,
        indexer_id: Option<&str>,
        download_url: &str,
        info_hash_hint: Option<String>,
        cancellation: &CancellationToken,
    ) -> AppResult<ResolvedDownloadArtifact> {
        tokio::select! {
            _ = cancellation.cancelled() => Err(artifact_fetch_cancelled()),
            result = self.resolve_inner(indexer_id, download_url, info_hash_hint) => result,
        }
    }

    async fn resolve_inner(
        &self,
        indexer_id: Option<&str>,
        download_url: &str,
        info_hash_hint: Option<String>,
    ) -> AppResult<ResolvedDownloadArtifact> {
        let config = match indexer_id.map(str::trim).filter(|id| !id.is_empty()) {
            Some(id) => self.indexer_configs.get_by_id(id).await?.ok_or_else(|| {
                AppError::DownloadSubmitUnavailable(
                    "The indexer for this download artifact is no longer available.".into(),
                )
            })?,
            None => {
                let tally = self.tally(None);
                return self
                    .fetch_and_classify(
                        "indexer",
                        download_url,
                        &[],
                        scryer_outbound_http::STANDARD_HTTP_TIMEOUT,
                        &PluginEgressPolicy::default(),
                        None,
                        None,
                        &tally,
                        info_hash_hint,
                        ArtifactEgress::Direct,
                    )
                    .await;
            }
        };
        let policy = PluginEgressPolicy::for_operator_configured_url(&config.base_url);
        let destination_cooldown_key = ArtifactCooldown::for_indexer(&config);
        let tally = self.tally(Some(&config));
        let route = self.proxy_route(&config).await?;
        if route.proxy().is_some() && !artifact_domain_matches(&config.base_url, download_url) {
            return Err(AppError::validation_refused(
                crate::error_reasons::ArtifactReason::OriginMismatch,
                "Proxied download URL does not match the assigned indexer origin.",
            ));
        }
        match route {
            ArtifactProxyRoute::Direct => {
                self.fetch_and_classify(
                    &config.name,
                    download_url,
                    &[],
                    scryer_outbound_http::STANDARD_HTTP_TIMEOUT,
                    &policy,
                    Some(&config.base_url),
                    Some(destination_cooldown_key.clone()),
                    &tally,
                    info_hash_hint,
                    ArtifactEgress::Direct,
                )
                .await
            }
            ArtifactProxyRoute::TransportProxy(proxy) => {
                let artifact = self
                    .fetch_and_classify(
                        solver::solver_provider_name(proxy.provider_type),
                        download_url,
                        &[],
                        scryer_outbound_http::effective_proxy_request_timeout(
                            proxy.request_timeout_seconds,
                        ),
                        &policy,
                        Some(&config.base_url),
                        Some(destination_cooldown_key.clone()),
                        &tally,
                        info_hash_hint,
                        ArtifactEgress::TransportProxy(&proxy),
                    )
                    .await?;
                transport_proxy::record_transport_proxy_success(&proxy);
                Ok(artifact)
            }
            ArtifactProxyRoute::ChallengeSolver(proxy) => {
                self.resolve_via_solver(
                    &proxy,
                    download_url,
                    info_hash_hint,
                    &policy,
                    &config.base_url,
                    destination_cooldown_key,
                    &tally,
                )
                .await
            }
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "preserve independent egress, deadline, and accounting policy through solver resolution"
    )]
    async fn resolve_via_solver(
        &self,
        proxy: &scryer_domain::ProxyConfig,
        url: &str,
        hint: Option<String>,
        policy: &PluginEgressPolicy,
        indexer_base_url: &str,
        destination_cooldown_key: ArtifactCooldown,
        tally: &IndexerRequestTally,
    ) -> AppResult<ResolvedDownloadArtifact> {
        let provider = proxy.provider_type;
        let name = solver::solver_provider_name(provider);
        // A solver reached through a proxy or tunnel takes every fetch Scryer
        // makes for it through that route too: the first attempt with any
        // cached clearance, and the fetch after a solve. Each hop is then
        // checked as a transport-proxied hop is, since the name may only
        // resolve at the far end. Without a route nothing here changes.
        let route = transport_proxy::solver_reach_through(proxy).map_err(|message| {
            solver::SolverHealthLedger::shared().record_failure(&proxy.id, &message);
            AppError::DownloadSubmitUnavailable(message)
        })?;
        let egress = match route {
            Some(route) => ArtifactEgress::TransportProxy(route),
            None => {
                prepare_plugin_http_target(url, "indexer download artifact", policy)
                    .await
                    .map_err(|_| {
                        AppError::DownloadSubmitUnavailable(
                            "Scryer refused an unsafe download artifact destination.".into(),
                        )
                    })?;
                ArtifactEgress::Direct
            }
        };
        let headers = solver::SolvedSessionCache::shared()
            .session_headers(&solver::solved_session_scope(proxy), url);
        let timeout =
            scryer_outbound_http::effective_proxy_request_timeout(proxy.request_timeout_seconds);
        match self
            .fetch_and_classify(
                name,
                url,
                &headers,
                timeout,
                policy,
                Some(indexer_base_url),
                Some(destination_cooldown_key.clone()),
                tally,
                hint.clone(),
                egress,
            )
            .await
        {
            Ok(artifact) => return Ok(artifact),
            Err(error @ AppError::TemporaryUnavailable { .. }) => return Err(error),
            Err(error @ AppError::NewznabQuotaExceeded { .. })
            | Err(error @ AppError::DownloadSourceGone(_)) => return Err(error),
            Err(_) => {}
        }
        if !headers.is_empty() {
            solver::SolvedSessionCache::shared()
                .invalidate(&solver::solved_session_scope(proxy), url);
        }
        let solver_client = match route {
            Some(route) => self.proxy_client(route).map_err(|message| {
                transport_proxy::record_transport_proxy_failure(route, &message);
                AppError::DownloadSubmitUnavailable(message)
            })?,
            None => proxy_reqwest_client(),
        };
        let solver_http = OutboundHttpClient::new(solver_client, RateLimitRegistry::indexers());
        let response = tokio::time::timeout(
            timeout,
            solver_http.send_with_rate_limit_and_async_dispatch_observer(
                RequestPolicy::no_retry("indexer_solver", "indexer_artifact_solver")
                    .without_redirects(),
                || {
                    solver_http
                        .client()
                        .post(solver::solver_solve_endpoint(&proxy.base_url))
                        .timeout(timeout)
                        .json(&solver::solver_solve_request(
                            provider,
                            url,
                            proxy.request_timeout_seconds,
                        ))
                },
                |_| async {},
                |_| {
                    let tally = &tally;
                    async move {
                        // The solver replays this request against the indexer,
                        // so its send consumes one indexer request slot.
                        tally
                            .try_note_sent_call_async(scryer_application::CALL_SOLVER)
                            .await
                            .then_some(())
                            .ok_or(OutboundHttpError::DispatchRejected)
                    }
                },
            ),
        )
        .await
        .map_err(|_| {
            tally.note_result(IndexerRequestResult::NoResponse);
            AppError::DownloadSubmitUnavailable(
                solver::solver_error_message(provider, solver::SolverErrorKind::Unreachable).into(),
            )
        })?
        .map_err(|error| {
            if matches!(&error, OutboundHttpError::DispatchRejected)
                && let Some(quota_error) = tally.take_dispatch_error()
            {
                return quota_error;
            }
            if matches!(error, OutboundHttpError::Transport { .. }) {
                tally.note_result(IndexerRequestResult::NoResponse);
            }
            AppError::DownloadSubmitUnavailable(
                solver::solver_error_message(provider, solver::SolverErrorKind::Unreachable).into(),
            )
        })?;
        let status = response.status();
        let body = read_body(response, SOLVER_RESPONSE_MAX_BYTES)
            .await
            .map_err(|_| {
                tally.note_result(IndexerRequestResult::NoResponse);
                AppError::DownloadSubmitUnavailable(
                    solver::solver_error_message(provider, solver::SolverErrorKind::Unreadable)
                        .into(),
                )
            })?;
        let solution = solver::parse_solver_solution(&body).map_err(|e| {
            tally.note_result(IndexerRequestResult::NoResponse);
            AppError::DownloadSubmitUnavailable(e.message(provider).into())
        })?;
        solver::SolvedSessionCache::shared().store_solution(
            &solver::solved_session_scope(proxy),
            url,
            &solution,
        );
        let solution_status = solution.status.unwrap_or(status.as_u16());
        tally.note_response(&CapturedIndexerHttpResponse {
            status: solution_status,
            headers: Vec::new(),
            body: solution
                .response
                .as_deref()
                .unwrap_or_default()
                .as_bytes()
                .iter()
                .take(64 * 1024)
                .copied()
                .collect(),
        });
        if solution_status == 429
            || solver::solved_body_looks_rate_limited(
                solution.response.as_deref().unwrap_or_default().as_bytes(),
            )
        {
            return Err(rate_limited(solution.headers.as_ref()));
        }
        let retry_headers = solver::solution_retry_headers(&solution);
        if !(200..300).contains(&solution_status)
            || should_refetch(url, solution.url.as_deref(), solution.headers.as_ref())
        {
            if retry_headers.is_empty() {
                return Err(AppError::DownloadSubmitUnavailable(format!(
                    "{name} target request returned HTTP {solution_status}."
                )));
            }
            return self
                .fetch_and_classify(
                    name,
                    url,
                    &retry_headers,
                    timeout,
                    policy,
                    Some(indexer_base_url),
                    Some(destination_cooldown_key),
                    tally,
                    hint,
                    egress,
                )
                .await;
        }
        classify(
            name,
            solution.url.as_deref(),
            solution.headers.as_ref(),
            solution.response.unwrap_or_default().into_bytes(),
            hint,
        )
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "carry artifact hints alongside the explicit transport policy"
    )]
    async fn fetch_and_classify(
        &self,
        name: &str,
        url: &str,
        headers: &[(String, String)],
        request_timeout: Duration,
        policy: &PluginEgressPolicy,
        indexer_base_url: Option<&str>,
        destination_cooldown_key: Option<ArtifactCooldown>,
        tally: &IndexerRequestTally,
        hint: Option<String>,
        egress: ArtifactEgress<'_>,
    ) -> AppResult<ResolvedDownloadArtifact> {
        let fetched = self
            .fetch(
                name,
                url,
                headers,
                request_timeout,
                policy,
                indexer_base_url,
                destination_cooldown_key,
                tally,
                egress,
            )
            .await?;
        let body = crate::indexers::artifact_staging::inflate_compressed_nzb(fetched.0).await?;
        classify(name, fetched.2.as_deref(), fetched.1.as_ref(), body, hint)
    }

    /// HTTP links advertise a permitted fallback, but HTTPS always gets the first
    /// attempt. Both attempts retain the same egress policy. The HTTPS attempt
    /// is on an address the indexer did not advertise, so it counts as a
    /// request only when a connection was made.
    #[expect(clippy::too_many_arguments, reason = "retain the artifact hop policy")]
    async fn fetch_hop(
        &self,
        name: &str,
        current: &url::Url,
        session_headers: &[(String, String)],
        deadline: Instant,
        policy: &PluginEgressPolicy,
        indexer_base_url: Option<&str>,
        destination_cooldown_key: Option<ArtifactCooldown>,
        tally: &IndexerRequestTally,
        egress: ArtifactEgress<'_>,
    ) -> AppResult<reqwest::Response> {
        let mut upgraded = current.clone();
        let upgrade = current.scheme() == "http";
        if upgrade {
            upgraded
                .set_scheme("https")
                .expect("HTTP URL supports HTTPS");
        }
        let attempts = std::iter::once(&upgraded).chain(upgrade.then_some(current));
        for (attempt, target) in attempts.enumerate() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let probing_https = upgrade && attempt == 0;
            // Leave time for the advertised HTTP endpoint if TLS is unavailable.
            let attempt_timeout = if probing_https {
                remaining.div_f32(2.0).min(Duration::from_secs(5))
            } else {
                remaining
            };
            let attempt_deadline = Instant::now() + attempt_timeout;
            let (client, hop_url) = self
                .hop_target(target, attempt_timeout, policy, egress)
                .await?;
            let remaining = attempt_deadline.saturating_duration_since(Instant::now());
            // The probe bounds the wait for HTTPS headers, not the lifetime of
            // a successful response body (including a later streaming handoff).
            let mut builder = client
                .get(hop_url)
                .timeout(deadline.saturating_duration_since(Instant::now()));
            for (key, value) in session_headers {
                builder = builder.header(key, value);
            }
            let refusal = Arc::new(ProwlarrRefusal::default());
            let prowlarr_child = destination_cooldown_key
                .as_ref()
                .is_some_and(|cooldown| cooldown.prowlarr_child);
            let mut request_policy =
                RequestPolicy::no_retry("indexer_artifact", "indexer_artifact_fetch")
                    .without_redirects();
            if prowlarr_child {
                request_policy = request_policy.with_prowlarr_refusal(Arc::clone(&refusal));
            }
            let request_policy = match destination_cooldown_key.clone() {
                Some(cooldown) => request_policy.with_destination_cooldown_key(cooldown.key),
                None => request_policy,
            };
            // The probe's dispatch, held until its outcome says whether a
            // connection was made.
            let probe_dispatch = std::sync::Mutex::new(None::<(bool, String)>);
            let result = timeout(
                remaining,
                self.outbound_http
                    .send_with_rate_limit_and_async_dispatch_observer(
                        request_policy,
                        || {
                            builder
                                .try_clone()
                                .expect("artifact GET requests are cloneable")
                        },
                        |response| {
                            let refusal = &refusal;
                            // A redirect target's words are not Prowlarr's.
                            let from_indexer = indexer_base_url.is_none_or(|base| {
                                url::Url::parse(base).is_ok_and(|base| {
                                    artifact_session_origin_matches(&base, response.url())
                                })
                            });
                            async move {
                                if prowlarr_child && from_indexer {
                                    refusal.read(response).await;
                                }
                            }
                        },
                        |actual_url| {
                            let probe_dispatch = &probe_dispatch;
                            async move {
                                let indexer_request = indexer_base_url
                                    .map(|base| artifact_domain_matches(base, actual_url.as_str()))
                                    .unwrap_or(true);
                                let admitted = if probing_https {
                                    let admitted = tally
                                        .try_admit_probe_async(
                                            indexer_request.then_some(actual_url.as_str()),
                                        )
                                        .await;
                                    if admitted && let Ok(mut dispatch) = probe_dispatch.lock() {
                                        *dispatch = Some((indexer_request, actual_url.to_string()));
                                    }
                                    admitted
                                } else if indexer_request {
                                    tally.try_note_sent_async(actual_url.as_str()).await
                                } else {
                                    tally.try_note_auxiliary_sent_call("external_redirect")
                                };
                                admitted
                                    .then_some(())
                                    .ok_or(OutboundHttpError::DispatchRejected)
                            }
                        },
                    ),
            )
            .await;
            let never_connected = matches!(
                &result,
                Ok(Err(OutboundHttpError::Transport { source, .. })) if source.is_connect()
            );
            if let Some((indexer_request, url)) = probe_dispatch
                .into_inner()
                .ok()
                .flatten()
                .filter(|_| !never_connected)
            {
                if indexer_request {
                    tally.note_probe_reached(&url);
                } else {
                    tally.note_auxiliary_probe_reached("external_redirect");
                }
            }
            match result {
                // TLS answered only to send the request back to plain HTTP on
                // the same host. Following it would probe HTTPS again and end
                // as a redirect loop, so the advertised HTTP link is used.
                Ok(Ok(response))
                    if probing_https
                        && https_redirects_back_to_http(
                            response.status(),
                            response
                                .headers()
                                .get(reqwest::header::LOCATION)
                                .and_then(|value| value.to_str().ok()),
                            response.url(),
                            current,
                        ) =>
                {
                    tally.note_result(IndexerRequestResult::HttpStatus(response.status().as_u16()));
                }
                Ok(Ok(response)) => return Ok(response),
                Ok(Err(OutboundHttpError::Transport { source, .. }))
                    if probing_https && (source.is_connect() || source.is_timeout()) =>
                {
                    tally.note_result(IndexerRequestResult::NoResponse);
                }
                Err(_) if probing_https => {
                    tally.note_result(IndexerRequestResult::NoResponse);
                }
                Ok(Err(error)) => {
                    return Err(map_artifact_outbound_error_via(name, tally, error, egress));
                }
                Err(_) => break,
            }
        }
        tally.note_result(IndexerRequestResult::NoResponse);
        Err(AppError::DownloadSubmitUnavailable(
            "The download artifact fetch timed out.".into(),
        ))
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "redirect hops retain the explicit egress, deadline, session, and accounting policy"
    )]
    async fn fetch(
        &self,
        name: &str,
        raw: &str,
        session_headers: &[(String, String)],
        request_timeout: Duration,
        policy: &PluginEgressPolicy,
        indexer_base_url: Option<&str>,
        destination_cooldown_key: Option<ArtifactCooldown>,
        tally: &IndexerRequestTally,
        egress: ArtifactEgress<'_>,
    ) -> AppResult<(Vec<u8>, Option<serde_json::Value>, Option<String>)> {
        let original = url::Url::parse(raw).map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::ArtifactReason::UrlInvalid,
                "Download artifact URL is invalid.",
            )
        })?;
        let deadline = Instant::now() + request_timeout;
        let mut current = original.clone();
        let mut visited = HashSet::from([current.clone()]);
        for hops in 0..=5 {
            if current.scheme() == "magnet" && is_valid_magnet_uri(current.as_str()) {
                return Ok((Vec::new(), None, Some(current.to_string())));
            }
            if !matches!(current.scheme(), "http" | "https") {
                return Err(AppError::validation_refused(
                    crate::error_reasons::ArtifactReason::RedirectSchemeUnsupported,
                    "Download artifact redirects must use HTTP(S) or magnet URLs.",
                ));
            }
            let headers = if artifact_session_origin_matches(&original, &current) {
                session_headers
            } else {
                &[]
            };
            let response = self
                .fetch_hop(
                    name,
                    &current,
                    headers,
                    deadline,
                    policy,
                    indexer_base_url,
                    destination_cooldown_key.clone(),
                    tally,
                    egress,
                )
                .await?;
            let mut captured = CapturedIndexerHttpResponse {
                status: response.status().as_u16(),
                headers: response
                    .headers()
                    .iter()
                    .map(
                        |(key, value)| scryer_application::CapturedIndexerHttpHeader {
                            name: key.to_string(),
                            value: value.as_bytes().to_vec(),
                        },
                    )
                    .collect(),
                body: Default::default(),
            };
            if !response.status().is_success() {
                tally.note_response(&captured);
            }
            if response.status().is_redirection() {
                if hops == 5 {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ArtifactReason::RedirectLimitExceeded,
                        "The download artifact exceeded the redirect limit.",
                    ));
                }
                let loc = response
                    .headers()
                    .get(reqwest::header::LOCATION)
                    .and_then(|v| v.to_str().ok())
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            crate::error_reasons::ArtifactReason::RedirectMissingLocation,
                            "Download artifact redirect was missing a location.",
                        )
                    })?;
                let next = response
                    .url()
                    .join(loc)
                    .or_else(|_| url::Url::parse(loc))
                    .map_err(|_| {
                        AppError::validation_refused(
                            crate::error_reasons::ArtifactReason::RedirectLocationInvalid,
                            "Download artifact redirect location was invalid.",
                        )
                    })?;
                if !visited.insert(next.clone()) {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ArtifactReason::RedirectLoop,
                        "The download artifact redirect looped.",
                    ));
                }
                current = next;
                continue;
            }
            if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
                let retry_after = response
                    .headers()
                    .get(reqwest::header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| scryer_outbound_http::parse_retry_after(v).map(|(d, _)| d));
                return Err(AppError::TemporaryUnavailable {
                    reason: None,
                    message: solver::rate_limit_message_with_retry_after(retry_after),
                    retry_after,
                    rate_limit_cooldown: RateLimitCooldownAction::AlreadyRecorded,
                });
            }
            if matches!(
                response.status(),
                reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::GONE
            ) {
                return Err(artifact_source_gone(response.status()));
            }
            if !response.status().is_success() {
                return Err(AppError::DownloadSubmitUnavailable(format!(
                    "The download artifact fetch returned HTTP {}.",
                    response.status()
                )));
            }
            let final_url = Some(response.url().to_string());
            let headers = selected_headers(&response);
            let bytes = read_body(response, ARTIFACT_MAX_BYTES).await.map_err(|_| {
                tally.note_result(IndexerRequestResult::NoResponse);
                AppError::DownloadSubmitUnavailable(
                    "Scryer could not read the download artifact.".into(),
                )
            })?;
            captured.body = bytes[..bytes.len().min(64 * 1024)].to_vec().into();
            tally.note_response(&captured);
            return Ok((bytes, headers, final_url));
        }
        Err(AppError::validation_refused(
            crate::error_reasons::ArtifactReason::RedirectBudgetExhausted,
            "The download artifact redirect loop was exhausted.",
        ))
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "streaming handoff retains the explicit egress, deadline, and accounting policy"
    )]
    async fn fetch_response_direct(
        &self,
        name: &str,
        raw: &str,
        request_timeout: Duration,
        policy: &PluginEgressPolicy,
        indexer_base_url: Option<&str>,
        destination_cooldown_key: Option<ArtifactCooldown>,
        tally: IndexerRequestTally,
        egress: ArtifactEgress<'_>,
    ) -> AppResult<ArtifactFetchResponse> {
        let mut current = url::Url::parse(raw).map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::ArtifactReason::UrlInvalid,
                "Download artifact URL is invalid.",
            )
        })?;
        let deadline = Instant::now() + request_timeout;
        let mut visited = HashSet::from([current.clone()]);
        for hops in 0..=5 {
            if !matches!(current.scheme(), "http" | "https") {
                return Err(AppError::validation_refused(
                    crate::error_reasons::ArtifactReason::HttpRedirectSchemeUnsupported,
                    "Download artifact redirects must use HTTP(S) URLs.",
                ));
            }
            let response = self
                .fetch_hop(
                    name,
                    &current,
                    &[],
                    deadline,
                    policy,
                    indexer_base_url,
                    destination_cooldown_key.clone(),
                    &tally,
                    egress,
                )
                .await?;
            if !response.status().is_success() {
                tally.note_response(&CapturedIndexerHttpResponse {
                    status: response.status().as_u16(),
                    headers: Vec::new(),
                    body: Default::default(),
                });
            }
            if response.status().is_redirection() {
                if hops == 5 {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ArtifactReason::RedirectLimitExceeded,
                        "The download artifact exceeded the redirect limit.",
                    ));
                }
                let location = response
                    .headers()
                    .get(reqwest::header::LOCATION)
                    .and_then(|value| value.to_str().ok())
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            crate::error_reasons::ArtifactReason::RedirectMissingLocation,
                            "Download artifact redirect was missing a location.",
                        )
                    })?;
                let next = response
                    .url()
                    .join(location)
                    .or_else(|_| url::Url::parse(location))
                    .map_err(|_| {
                        AppError::validation_refused(
                            crate::error_reasons::ArtifactReason::RedirectLocationInvalid,
                            "Download artifact redirect location was invalid.",
                        )
                    })?;
                if next.scheme() == "magnet" && is_valid_magnet_uri(next.as_str()) {
                    let uri = next.to_string();
                    return Ok(ArtifactFetchResponse::Resolved(
                        ResolvedDownloadArtifact::Magnet {
                            info_hash_hint: extract_magnet_info_hash(&uri),
                            uri,
                        },
                    ));
                }
                if !visited.insert(next.clone()) {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ArtifactReason::RedirectLoop,
                        "The download artifact redirect looped.",
                    ));
                }
                current = next;
                continue;
            }
            if matches!(
                response.status(),
                reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::GONE
            ) {
                return Err(artifact_source_gone(response.status()));
            }
            if !response.status().is_success() {
                return Err(AppError::DownloadSubmitUnavailable(format!(
                    "The download artifact fetch returned HTTP {}.",
                    response.status()
                )));
            }
            let final_url = Some(response.url().to_string());
            let headers = selected_headers(&response);
            return Ok(ArtifactFetchResponse::Http(ArtifactHttpResponse {
                response,
                tally: Box::new(tally),
                final_url,
                headers,
            }));
        }
        Err(AppError::validation_refused(
            crate::error_reasons::ArtifactReason::RedirectBudgetExhausted,
            "The download artifact redirect loop was exhausted.",
        ))
    }
}

/// `map_artifact_outbound_error`, with connector failures on a proxied hop
/// attributed to the proxy rather than the indexer, by name.
fn map_artifact_outbound_error_via(
    name: &str,
    tally: &IndexerRequestTally,
    error: OutboundHttpError,
    egress: ArtifactEgress<'_>,
) -> AppError {
    if matches!(&error, OutboundHttpError::DispatchRejected)
        && let Some(quota_error) = tally.take_dispatch_error()
    {
        return quota_error;
    }
    if let ArtifactEgress::TransportProxy(proxy) = egress
        && let OutboundHttpError::Transport { source, .. } = &error
        && !source.is_timeout()
        && let Some(message) = transport_proxy::transport_proxy_connect_failure(proxy, source)
    {
        tally.note_result(IndexerRequestResult::NoResponse);
        transport_proxy::record_transport_proxy_failure(proxy, &message);
        return AppError::DownloadSubmitUnavailable(message);
    }
    map_artifact_outbound_error(name, tally, error)
}

fn map_artifact_outbound_error(
    name: &str,
    tally: &IndexerRequestTally,
    error: OutboundHttpError,
) -> AppError {
    match error {
        OutboundHttpError::RateLimited(rate_limited) => AppError::TemporaryUnavailable {
            reason: None,
            message: "The download artifact destination is rate limited.".into(),
            retry_after: rate_limited.retry_after,
            rate_limit_cooldown: RateLimitCooldownAction::AlreadyRecorded,
        },
        OutboundHttpError::Transport { source, .. } if source.is_timeout() => {
            tally.note_result(IndexerRequestResult::NoResponse);
            AppError::DownloadSubmitUnavailable("The download artifact fetch timed out.".into())
        }
        OutboundHttpError::Transport { .. } => {
            tally.note_result(IndexerRequestResult::NoResponse);
            AppError::DownloadSubmitUnavailable(format!(
                "Scryer could not fetch the download artifact from '{name}'."
            ))
        }
        OutboundHttpError::DispatchRejected => AppError::DownloadSubmitUnavailable(format!(
            "Scryer could not fetch the download artifact from '{name}'."
        )),
    }
}

/// The indexer answered the artifact fetch with 404 or 410: the search result's
/// download link is dead. Indexer grab links are commonly short-lived or
/// single-use, so the operator's remedy is a fresh search, and the message says
/// so rather than leaving a bare status code to interpret.
fn artifact_source_gone(status: reqwest::StatusCode) -> AppError {
    AppError::DownloadSourceGone(format!(
        "The indexer no longer serves this download (HTTP {status}): the search result has \
         expired, search again for a fresh link."
    ))
}

fn artifact_fetch_cancelled() -> AppError {
    AppError::TemporaryUnavailable {
        reason: None,
        message: "nzb artifact resolution was cancelled".into(),
        retry_after: None,
        rate_limit_cooldown: RateLimitCooldownAction::None,
    }
}

fn selected_headers(response: &reqwest::Response) -> Option<serde_json::Value> {
    let mut map = serde_json::Map::new();
    let passwords: Vec<_> = response
        .headers()
        .get_all("x-dnzb-password")
        .iter()
        .filter_map(|value| std::str::from_utf8(value.as_bytes()).ok())
        .collect();
    if !passwords.is_empty() {
        map.insert("x-dnzb-password".into(), serde_json::json!(passwords));
    }
    for name in ["content-type", "content-disposition"] {
        if let Some(value) = response.headers().get(name).and_then(|v| v.to_str().ok()) {
            map.insert(name.to_string(), value.into());
        }
    }
    (!map.is_empty()).then_some(serde_json::Value::Object(map))
}
async fn read_body(response: reqwest::Response, max: usize) -> Result<Vec<u8>, ()> {
    scryer_outbound_http::read_body_bounded(response, max)
        .await
        .map_err(|_| ())
}
fn artifact_domain_matches(base: &str, raw: &str) -> bool {
    let Ok(url) = url::Url::parse(raw) else {
        return false;
    };
    let Ok(base) = url::Url::parse(base) else {
        return false;
    };
    if !matches!(url.scheme(), "http" | "https") || !matches!(base.scheme(), "http" | "https") {
        return false;
    }
    let (Some(host), Some(base_host)) = (url.host_str(), base.host_str()) else {
        return false;
    };
    let host = host.trim_end_matches('.');
    let base_host = base_host.trim_end_matches('.');
    if host == base_host {
        return true;
    }
    // IP literals and single-label names never acquire sibling trust. The PSL
    // includes private suffixes so separate tenants remain separate domains.
    if !matches!(url.host(), Some(url::Host::Domain(_)))
        || !matches!(base.host(), Some(url::Host::Domain(_)))
    {
        return false;
    }
    psl::domain(host.as_bytes())
        .zip(psl::domain(base_host.as_bytes()))
        .is_some_and(|(a, b)| a == b)
}

/// Whether an HTTPS probe of the HTTP link `advertised` was answered with a
/// redirect to plain HTTP on the advertised host and port.
fn https_redirects_back_to_http(
    status: reqwest::StatusCode,
    location: Option<&str>,
    probed: &url::Url,
    advertised: &url::Url,
) -> bool {
    status.is_redirection()
        && location
            .and_then(|location| probed.join(location).ok())
            .is_some_and(|next| {
                next.scheme() == "http"
                    && next.host() == advertised.host()
                    && next.port_or_known_default() == advertised.port_or_known_default()
            })
}

fn artifact_session_origin_matches(original: &url::Url, actual: &url::Url) -> bool {
    if original.origin() == actual.origin() {
        return true;
    }
    if original.scheme() != "http" {
        return false;
    }
    let mut upgraded = original.clone();
    upgraded
        .set_scheme("https")
        .expect("HTTP URL supports HTTPS");
    upgraded.origin() == actual.origin()
}
fn rate_limited(headers: Option<&serde_json::Value>) -> AppError {
    let retry_after = solver::retry_after_from_solution_headers(headers);
    AppError::TemporaryUnavailable {
        reason: None,
        message: solver::rate_limit_message_with_retry_after(retry_after),
        retry_after,
        rate_limit_cooldown: RateLimitCooldownAction::RecordFallback,
    }
}
fn should_refetch(
    original: &str,
    final_url: Option<&str>,
    headers: Option<&serde_json::Value>,
) -> bool {
    solver::solution_header_string(headers, "content-type")
        .is_some_and(|v| v.contains("bittorrent") || v.contains("octet-stream"))
        || [Some(original), final_url]
            .into_iter()
            .flatten()
            .any(|raw| {
                url::Url::parse(raw)
                    .ok()
                    .is_some_and(|u| u.path().to_ascii_lowercase().ends_with(".torrent"))
            })
}
pub(crate) fn classify(
    name: &str,
    final_url: Option<&str>,
    headers: Option<&serde_json::Value>,
    bytes: impl Into<ArtifactBytes>,
    hint: Option<String>,
) -> AppResult<ResolvedDownloadArtifact> {
    let bytes: ArtifactBytes = bytes.into();
    if final_url.is_some_and(is_valid_magnet_uri)
        || std::str::from_utf8(&bytes)
            .ok()
            .is_some_and(|v| is_valid_magnet_uri(v.trim()))
    {
        let uri = final_url
            .filter(|url| is_valid_magnet_uri(url))
            .unwrap_or_else(|| std::str::from_utf8(&bytes).unwrap().trim())
            .to_string();
        return Ok(ResolvedDownloadArtifact::Magnet {
            info_hash_hint: extract_magnet_info_hash(&uri).or(hint),
            uri,
        });
    }
    let captured = CapturedIndexerHttpResponse {
        status: 200,
        headers: Vec::new(),
        body: bytes.slice(..bytes.len().min(64 * 1024)),
    };
    if let Some(error) = scryer_application::classify_indexer_http_response(&captured) {
        match error.provider_error_code {
            Some(code @ (500 | 501)) => {
                return Err(AppError::NewznabQuotaExceeded {
                    code,
                    message: error.message.to_string(),
                });
            }
            Some(910) => {
                return Err(AppError::NewznabQuotaExceeded {
                    code: 910,
                    message: format!("{name} returned Newznab error 910: {}.", error.message),
                });
            }
            _ => {}
        }
    }
    let content_type = solver::solution_header_string(headers, "content-type");
    let file_name = solver::solution_header_string(headers, "content-disposition").and_then(|v| {
        v.split(';').find_map(|p| {
            p.trim()
                .strip_prefix("filename=")
                .map(|x| x.trim_matches('"').to_string())
        })
    });
    if looks_nzb(&bytes)
        || content_type
            .as_deref()
            .is_some_and(|v| v.to_ascii_lowercase().starts_with("application/x-nzb"))
    {
        if !looks_nzb(&bytes) {
            return Err(AppError::validation_refused(
                crate::error_reasons::NzbReason::ResolvedInvalid,
                format!("{name} resolved invalid NZB bytes."),
            ));
        }
        return Ok(ResolvedDownloadArtifact::Nzb {
            password_candidates: nzb_header_passwords(headers),
            bytes,
            file_name,
            content_type,
        });
    }
    let torrent = torrent_hash(&bytes);
    if torrent.is_some() {
        let info_hash_hint = if torrent.as_ref().is_some_and(|hash| hash.len() == 40)
            && hint
                .as_deref()
                .and_then(|h| normalize_torrent_info_hash(Some(h)))
                .is_some_and(|h| h.len() == 64)
        {
            hint
        } else {
            torrent.or(hint)
        };
        return Ok(ResolvedDownloadArtifact::TorrentFile {
            bytes,
            file_name,
            content_type,
            info_hash_hint,
        });
    }
    Err(AppError::validation_refused(
        crate::error_reasons::ArtifactReason::TypeUnsupported,
        format!(
            "{name} resolved the download URL, but the result was not an NZB, magnet URI, or torrent file."
        ),
    ))
}

pub(crate) fn nzb_header_passwords(
    headers: Option<&serde_json::Value>,
) -> scryer_application::DownloadPasswordCandidates {
    let mut passwords = scryer_application::DownloadPasswordCandidates::default();
    if let Some(headers) = headers.and_then(serde_json::Value::as_object) {
        for (name, value) in headers {
            if name.eq_ignore_ascii_case("x-dnzb-password") {
                if let Some(value) = value
                    .as_str()
                    .filter(|value| !scryer_application::is_password_protection_marker(value))
                {
                    passwords.push(value);
                }
                if let Some(values) = value.as_array() {
                    passwords.extend(
                        values
                            .iter()
                            .filter_map(serde_json::Value::as_str)
                            .filter(|value| {
                                !scryer_application::is_password_protection_marker(value)
                            }),
                    );
                }
            }
        }
    }
    passwords
}
/// Whether the first 4 KiB read as an NZB document.
///
/// The check is on bytes, not text: an older NZB declares a single-byte
/// encoding such as ISO-8859-1, and a multi-byte UTF-8 character may straddle
/// the 4 KiB cut, so neither may decide. A UTF-8 byte order mark and leading
/// whitespace, comments and processing instructions before the root are
/// skipped, as an XML reader does.
fn looks_nzb(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(4096)];
    let head = head.trim_prefix(b"\xef\xbb\xbf");
    let head = head.trim_ascii_start().to_ascii_lowercase();
    let contains = |needle: &[u8]| head.windows(needle.len()).any(|window| window == needle);
    (head.starts_with(b"<?xml") && contains(b"<nzb"))
        || skip_xml_prolog_misc(&head).starts_with(b"<nzb")
        || contains(b"<!doctype nzb")
}

/// Skip whitespace, comments and processing instructions (the XML
/// declaration among them) at the start of `head`.
fn skip_xml_prolog_misc(mut head: &[u8]) -> &[u8] {
    loop {
        head = head.trim_ascii_start();
        let (open, close): (&[u8], &[u8]) = if head.starts_with(b"<!--") {
            (b"<!--", b"-->")
        } else if head.starts_with(b"<?") {
            (b"<?", b"?>")
        } else {
            return head;
        };
        let body = &head[open.len()..];
        match body.windows(close.len()).position(|window| window == close) {
            Some(end) => head = &body[end + close.len()..],
            None => return head,
        }
    }
}
// BitTorrent fixes the info hash: SHA-1 for v1 metadata, SHA-256 for v2.
#[allow(clippy::disallowed_methods)]
pub(crate) fn torrent_hash(bytes: &[u8]) -> Option<String> {
    if bytes.len() > ARTIFACT_MAX_BYTES || !bytes.starts_with(b"d") {
        return None;
    }
    let (consumed, info) = parse_bencode_dict(bytes, 0, 0).ok()?;
    if consumed != bytes.len() {
        return None;
    }
    let (start, end) = info?;
    let mut cursor = start + 1;
    let mut meta_version = None;
    let mut has_v1_pieces = false;
    while cursor < end - 1 {
        let (value_start, key_start, key_end) = parse_bencode_string(bytes, cursor).ok()?;
        let value_end = parse_bencode_value(bytes, value_start, 1).ok()?;
        match &bytes[key_start..key_end] {
            b"meta version" => {
                if meta_version
                    .replace(&bytes[value_start..value_end])
                    .is_some()
                {
                    return None;
                }
            }
            b"pieces" => has_v1_pieces = true,
            _ => {}
        }
        cursor = value_end;
    }
    if meta_version.is_some_and(|version| version != b"i2e") {
        return None;
    }
    // Hybrids retain their v1 identity; pure v2 metadata has no v1 piece list.
    let algorithm = if meta_version.is_some() && !has_v1_pieces {
        &aws_lc_rs::digest::SHA256
    } else {
        &aws_lc_rs::digest::SHA1_FOR_LEGACY_USE_ONLY
    };
    let digest = aws_lc_rs::digest::digest(algorithm, &bytes[start..end]);
    Some(digest.as_ref().iter().map(|b| format!("{b:02x}")).collect())
}

fn parse_bencode_value(bytes: &[u8], offset: usize, depth: usize) -> Result<usize, ()> {
    if depth > 64 || offset >= bytes.len() {
        return Err(());
    }
    match bytes[offset] {
        b'i' => {
            let end = bytes[offset + 1..]
                .iter()
                .position(|b| *b == b'e')
                .map(|p| offset + p + 1)
                .ok_or(())?;
            let integer = &bytes[offset + 1..end];
            let digits = integer.trim_prefix(b"-");
            if digits.is_empty()
                || !digits.iter().all(u8::is_ascii_digit)
                || (digits.len() > 1 && digits[0] == b'0')
                || integer == b"-0"
            {
                return Err(());
            }
            Ok(end + 1)
        }
        b'l' => {
            let mut cursor = offset + 1;
            while bytes.get(cursor) != Some(&b'e') {
                cursor = parse_bencode_value(bytes, cursor, depth + 1)?;
            }
            Ok(cursor + 1)
        }
        b'd' => parse_bencode_dict(bytes, offset, depth + 1).map(|(cursor, _)| cursor),
        b'0'..=b'9' => parse_bencode_string(bytes, offset).map(|(cursor, _, _)| cursor),
        _ => Err(()),
    }
}

fn parse_bencode_dict(
    bytes: &[u8],
    offset: usize,
    depth: usize,
) -> Result<(usize, Option<(usize, usize)>), ()> {
    if depth > 64 || bytes.get(offset) != Some(&b'd') {
        return Err(());
    }
    let mut cursor = offset + 1;
    let mut info = None;
    while bytes.get(cursor) != Some(&b'e') {
        let (after_key, start, end) = parse_bencode_string(bytes, cursor)?;
        let is_info = depth == 0 && &bytes[start..end] == b"info";
        if is_info && bytes.get(after_key) != Some(&b'd') {
            return Err(());
        }
        let after_value = parse_bencode_value(bytes, after_key, depth + 1)?;
        if is_info && info.replace((after_key, after_value)).is_some() {
            return Err(());
        }
        cursor = after_value;
    }
    Ok((cursor + 1, info))
}

fn parse_bencode_string(bytes: &[u8], offset: usize) -> Result<(usize, usize, usize), ()> {
    let colon = bytes
        .get(offset..)
        .ok_or(())?
        .iter()
        .position(|b| *b == b':')
        .map(|p| offset + p)
        .ok_or(())?;
    let length_token = &bytes[offset..colon];
    if length_token.is_empty()
        || !length_token.iter().all(u8::is_ascii_digit)
        || (length_token.len() > 1 && length_token[0] == b'0')
    {
        return Err(());
    }
    let length = std::str::from_utf8(length_token)
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .ok_or(())?;
    let start = colon + 1;
    let end = start.checked_add(length).ok_or(())?;
    if end > bytes.len() {
        return Err(());
    }
    Ok((end, start, end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use chrono::Utc;
    use scryer_application::{IndexerConfigUpdate, IndexerQueryStats};
    use scryer_outbound_http::DestinationCooldownReason;
    use std::assert_matches;
    use std::sync::atomic::{AtomicU32, Ordering};
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

    #[test]
    fn artifact_domain_trust_uses_registrable_domains() {
        for (base, target, allowed) in [
            (
                "https://api.nzbgeek.info/api",
                "http://api.nzbgeek.info/get",
                true,
            ),
            (
                "https://api.fixture.co.uk/api",
                "http://downloads.fixture.co.uk/get",
                true,
            ),
            (
                "https://fixture.co.uk",
                "https://nested.downloads.fixture.co.uk:8443/get",
                true,
            ),
            (
                "https://API.FIXTURE.CO.UK.",
                "https://downloads.fixture.co.uk/get",
                true,
            ),
            (
                "https://api.fixture.co.uk",
                "https://other.co.uk/get",
                false,
            ),
            (
                "https://api.fixture.co.uk",
                "https://fixture.co.uk.attacker.test/get",
                false,
            ),
            (
                "https://api.fixture.co.uk",
                "https://notfixture.co.uk/get",
                false,
            ),
            (
                "https://first.github.io",
                "https://second.github.io/get",
                false,
            ),
            (
                "https://first.github.io",
                "https://downloads.first.github.io/get",
                true,
            ),
            ("https://127.0.0.1:8443", "http://127.0.0.1/get", true),
            ("https://127.0.0.1", "http://127.0.0.2/get", false),
            ("https://[::1]", "http://[::1]/get", true),
            ("https://[::1]", "http://[::2]/get", false),
            ("https://indexer", "http://indexer/get", true),
            ("https://indexer", "http://downloads.indexer/get", false),
            ("https://co.uk", "http://other.co.uk/get", false),
            ("https://fixture.test", "ftp://fixture.test/get", false),
        ] {
            assert_eq!(
                artifact_domain_matches(base, target),
                allowed,
                "{base} -> {target}"
            );
        }
    }

    #[test]
    fn https_probe_falls_back_only_when_sent_back_to_the_advertised_http_host() {
        let advertised = url::Url::parse("http://api.fixture.test/grab?id=1").unwrap();
        let probed = url::Url::parse("https://api.fixture.test/grab?id=1").unwrap();
        let found = reqwest::StatusCode::FOUND;
        for (status, location, back) in [
            (found, Some("http://api.fixture.test/grab?id=1"), true),
            (found, Some("http://api.fixture.test/other"), true),
            (found, Some("http://API.fixture.test:80/other"), true),
            (found, Some("/final"), false),
            (found, Some("https://api.fixture.test/final"), false),
            (found, Some("http://downloads.fixture.test/grab"), false),
            (found, Some("http://api.fixture.test:8080/grab"), false),
            (found, Some("magnet:?xt=urn:btih:0"), false),
            (found, None, false),
            (
                reqwest::StatusCode::OK,
                Some("http://api.fixture.test/grab"),
                false,
            ),
        ] {
            assert_eq!(
                https_redirects_back_to_http(status, location, &probed, &advertised),
                back,
                "{status} {location:?}"
            );
        }
    }

    #[test]
    fn session_headers_follow_https_upgrade_but_not_sibling_hosts_or_other_ports() {
        let original = url::Url::parse("http://api.fixture.test/grab").unwrap();
        let upgraded = url::Url::parse("https://api.fixture.test/grab").unwrap();
        let redirected = upgraded.join("/final").unwrap();
        assert!(artifact_session_origin_matches(&original, &redirected));
        assert!(artifact_session_origin_matches(
            &original,
            &original.join("/final").unwrap()
        ));
        for target in [
            "https://downloads.fixture.test/final",
            "https://api.fixture.test:8443/final",
            "http://api.fixture.test:8080/final",
        ] {
            assert!(!artifact_session_origin_matches(
                &original,
                &url::Url::parse(target).unwrap()
            ));
        }
        assert!(!artifact_session_origin_matches(&upgraded, &original));
        let custom = url::Url::parse("http://api.fixture.test:8080/grab").unwrap();
        assert!(artifact_session_origin_matches(
            &custom,
            &url::Url::parse("https://api.fixture.test:8080/final").unwrap()
        ));
    }

    /// Reject CONNECT immediately, then serve HTTP only through this proxy.
    /// The target need not resolve locally; a direct fallback cannot pass.
    struct ArtifactProxyFixture {
        endpoint: String,
        requests: Arc<Mutex<Vec<String>>>,
        task: tokio::task::JoinHandle<()>,
    }

    impl Drop for ArtifactProxyFixture {
        fn drop(&mut self) {
            self.task.abort();
        }
    }

    impl ArtifactProxyFixture {
        async fn start(status: u16) -> Self {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let endpoint = format!("http://{}", listener.local_addr().unwrap());
            let requests = Arc::new(Mutex::new(Vec::new()));
            let recorded = Arc::clone(&requests);
            let task = tokio::spawn(async move {
                loop {
                    let (mut stream, _) = listener.accept().await.unwrap();
                    timeout(Duration::from_secs(30), async {
                        let mut request = Vec::new();
                        while !request.ends_with(b"\r\n\r\n") {
                            assert!(request.len() < 8192);
                            request.push(stream.read_u8().await.unwrap());
                        }
                        let request = String::from_utf8(request).unwrap();
                        let first = request.lines().next().unwrap().to_string();
                        let connect = first.starts_with("CONNECT ");
                        recorded.lock().unwrap().push(first);
                        let status = if connect { 502 } else { status };
                        let body = match status {
                            200 => "<nzb></nzb>",
                            429 => r#"<error code="429" description="Indexer is disabled till later due to recent failures." />"#,
                            _ => "",
                        };
                        let response = format!(
                            "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\nContent-Type: application/x-nzb\r\nConnection: close\r\n\r\n{body}",
                            body.len(),
                        );
                        stream.write_all(response.as_bytes()).await.unwrap();
                        stream.shutdown().await.unwrap();
                    }).await.expect("proxy request must complete");
                }
            });
            Self {
                endpoint,
                requests,
                task,
            }
        }

        fn transport(&self, stats: Arc<CountingStats>) -> IndexerArtifactTransport {
            self.transport_for(
                stats,
                test_config("https://api.fixture.test/api", Some("solver")),
            )
        }

        fn transport_for(
            &self,
            stats: Arc<CountingStats>,
            config: IndexerConfig,
        ) -> IndexerArtifactTransport {
            let mut proxy = test_proxy(&self.endpoint, true);
            proxy.provider_type = scryer_domain::ProxyProviderType::Http;
            proxy.protocol = None;
            let mut transport = transport_with_config_and_proxy(stats, config, proxy);
            transport.outbound_http = OutboundHttpClient::new(
                generic_reqwest_client(),
                RateLimitRegistry::isolated_indexers(),
            );
            transport
        }
    }

    async fn artifact_bytes(
        transport: &IndexerArtifactTransport,
        streaming: bool,
        url: &str,
    ) -> AppResult<Vec<u8>> {
        timeout(Duration::from_secs(30), async {
            if streaming {
                let Some(ArtifactFetchResponse::Http(response)) =
                    transport.fetch_response(Some("indexer"), url).await?
                else {
                    panic!("expected streaming artifact")
                };
                Ok(response.response.bytes().await.unwrap().to_vec())
            } else {
                let ResolvedDownloadArtifact::Nzb { bytes, .. } =
                    transport.resolve(Some("indexer"), url, None).await?
                else {
                    panic!("expected buffered NZB")
                };
                Ok(bytes.to_vec())
            }
        })
        .await
        .expect("artifact request must complete")
    }

    #[tokio::test]
    async fn both_artifact_paths_upgrade_then_fall_back_through_assigned_proxy() {
        for streaming in [false, true] {
            for host in ["api.fixture.test", "downloads.fixture.test"] {
                let proxy = ArtifactProxyFixture::start(200).await;
                let stats = Arc::new(CountingStats::default());
                let transport = proxy.transport(Arc::clone(&stats));
                let bytes = artifact_bytes(
                    &transport,
                    streaming,
                    &format!("http://{host}/grab?id=fixture"),
                )
                .await
                .unwrap();
                assert_eq!(bytes, b"<nzb></nzb>");
                assert_eq!(
                    *proxy.requests.lock().unwrap(),
                    vec![
                        format!("CONNECT {host}:443 HTTP/1.1"),
                        format!("GET http://{host}/grab?id=fixture HTTP/1.1"),
                    ]
                );
                assert_eq!(stats.sent.load(Ordering::SeqCst), 1);
            }
        }
    }

    #[tokio::test]
    async fn both_artifact_paths_do_not_downgrade_explicit_https() {
        for streaming in [false, true] {
            let proxy = ArtifactProxyFixture::start(200).await;
            assert!(
                artifact_bytes(
                    &proxy.transport(Arc::new(CountingStats::default())),
                    streaming,
                    "https://downloads.fixture.test/grab"
                )
                .await
                .is_err()
            );
            assert_eq!(
                *proxy.requests.lock().unwrap(),
                ["CONNECT downloads.fixture.test:443 HTTP/1.1"]
            );
        }
    }

    #[tokio::test]
    async fn both_artifact_paths_reject_unrelated_domains_before_proxy_dispatch() {
        for streaming in [false, true] {
            let proxy = ArtifactProxyFixture::start(200).await;
            let error = artifact_bytes(
                &proxy.transport(Arc::new(CountingStats::default())),
                streaming,
                "http://other.test/grab",
            )
            .await
            .unwrap_err();
            assert_eq!(
                error.validation_reason(),
                Some(crate::error_reasons::ArtifactReason::OriginMismatch.code())
            );
            assert!(proxy.requests.lock().unwrap().is_empty());
        }
    }

    #[tokio::test]
    async fn both_artifact_paths_preserve_rate_limits_and_proxy_failures() {
        for streaming in [false, true] {
            // The last column is the host of the link: the indexer's own, or a sibling one.
            for (status, prowlarr_child, host) in [
                (429, true, "api"),
                (429, true, "downloads"),
                (429, false, "api"),
                (502, false, "api"),
            ] {
                let proxy = ArtifactProxyFixture::start(status).await;
                let mut config = test_config("http://api.fixture.test/api", Some("solver"));
                if prowlarr_child {
                    config.managed_parent_config_id = Some("parent".into());
                    config.managed_child_key = Some("7".into());
                }
                let key = config.rate_limit_domain_key();
                let transport = proxy.transport_for(Arc::new(CountingStats::default()), config);
                let link = format!("http://{host}.fixture.test/grab");
                let error = artifact_bytes(&transport, streaming, &link)
                    .await
                    .unwrap_err();
                if status == 429 {
                    assert_matches!(error, AppError::TemporaryUnavailable { .. });
                    assert_eq!(
                        transport
                            .outbound_http
                            .registry()
                            .destination_cooldown_reason(&DestinationKey::from(key))
                            .map(|(reason, _)| reason)
                            .as_deref(),
                        (prowlarr_child && host == "api")
                            .then_some(DestinationCooldownReason::ProwlarrDisabled.code()),
                        "a refused grab keeps why, for Prowlarr's own answer about a child only"
                    );
                } else {
                    assert_matches!(error, AppError::DownloadSubmitUnavailable(_));
                }
                assert_eq!(proxy.requests.lock().unwrap().len(), 2);
            }
        }
    }

    #[test]
    fn nzb_header_passwords_drop_protection_markers_and_keep_literal_values() {
        let headers = serde_json::json!({
            "X-DNZB-Password": ["-1", "1", " synthetic "],
            "x-dnzb-password": "true",
            "X-DNZB-Name": "quiet.harbor"
        });
        let candidates = nzb_header_passwords(Some(&headers));
        assert_eq!(
            candidates.iter().map(String::as_str).collect::<Vec<_>>(),
            [" synthetic "]
        );

        let marker_only = serde_json::json!({ "X-DNZB-Password": "-1" });
        assert!(nzb_header_passwords(Some(&marker_only)).is_empty());
    }

    #[tokio::test]
    async fn final_nzb_headers_keep_literal_passwords_and_drop_protection_markers() {
        let server = MockServer::start().await;
        let body = b"<?xml version=\"1.0\"?>\r\n<nzb><head><meta type=\"password\">body-only</meta></head></nzb>\r\n";
        Mock::given(method("GET"))
            .and(path("/grab"))
            .respond_with(
                ResponseTemplate::new(302)
                    .insert_header("Location", format!("{}/final", server.uri()))
                    .insert_header("X-DNZB-Password", "redirect-only"),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/final"))
            .respond_with(
                ResponseTemplate::new(200)
                    .append_header("X-DNZB-Password", "1")
                    .append_header("x-dnzb-password", "true")
                    .append_header("X-Dnzb-Password", "synthetic-雪,!".as_bytes())
                    .append_header("x-dnzb-password", "-1")
                    .append_header("x-dnzb-password", "synthetic-雪,!".as_bytes())
                    .set_body_bytes(body),
            )
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats::default());
        let transport = transport(Arc::clone(&stats));
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats,
        );
        let fetched = transport
            .fetch_response_direct(
                "fixture",
                &format!("{}/grab", server.uri()),
                Duration::from_secs(30),
                &PluginEgressPolicy::for_operator_configured_url(&server.uri()),
                Some(&server.uri()),
                None,
                tally,
                ArtifactEgress::Direct,
            )
            .await
            .unwrap();
        let ArtifactFetchResponse::Http(fetched) = fetched else {
            panic!("expected NZB response")
        };
        let bytes = fetched.response.bytes().await.unwrap().to_vec();
        assert_eq!(bytes, body);
        let artifact = classify(
            "fixture",
            fetched.final_url.as_deref(),
            fetched.headers.as_ref(),
            bytes,
            None,
        )
        .unwrap();
        let ResolvedDownloadArtifact::Nzb {
            bytes,
            password_candidates,
            ..
        } = &artifact
        else {
            panic!("expected NZB")
        };
        assert_eq!(bytes.as_ref(), body);
        assert_eq!(
            password_candidates
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["synthetic-雪,!"]
        );
        assert!(!format!("{artifact:?}").contains("synthetic-雪"));
        assert!(!format!("{artifact:?}").contains("body-only"));
    }

    struct ChallengeThenArtifact(AtomicU32);

    impl Respond for ChallengeThenArtifact {
        fn respond(&self, _: &Request) -> ResponseTemplate {
            if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
                ResponseTemplate::new(500)
            } else {
                ResponseTemplate::new(200).set_body_bytes(b"<nzb></nzb>")
            }
        }
    }

    #[derive(Default)]
    struct TestConfigRepository {
        configs: Vec<IndexerConfig>,
    }

    #[async_trait]
    impl IndexerConfigRepository for TestConfigRepository {
        async fn list(&self, _provider_type: Option<String>) -> AppResult<Vec<IndexerConfig>> {
            Ok(self.configs.clone())
        }
        async fn get_by_id(&self, id: &str) -> AppResult<Option<IndexerConfig>> {
            Ok(self.configs.iter().find(|config| config.id == id).cloned())
        }
        async fn create(&self, config: IndexerConfig) -> AppResult<IndexerConfig> {
            Ok(config)
        }
        async fn touch_last_error(&self, _id: &str) -> AppResult<()> {
            Ok(())
        }
        async fn update(&self, _update: IndexerConfigUpdate) -> AppResult<IndexerConfig> {
            Err(AppError::Validation(
                "not used by artifact transport tests".into(),
            ))
        }
        async fn delete(&self, _id: &str) -> AppResult<()> {
            Ok(())
        }
    }

    #[derive(Default)]
    struct CountingStats {
        sent: AtomicU32,
        gate: Option<scryer_application::IndexerDispatchGate>,
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn artifact_proxy_client_cache_reuses_clients_and_expires_on_profile_edits() {
        use scryer_tunnel::test_support::{CLIENT_ED25519_PEM, SshServerDouble, SshServerOptions};
        let ssh = SshServerDouble::start(SshServerOptions::default()).await;
        let origin = MockServer::start().await;
        Mock::given(path("/artifact"))
            .respond_with(ResponseTemplate::new(200).set_body_string("artifact"))
            .mount(&origin)
            .await;
        Mock::given(path("/redirect"))
            .respond_with(ResponseTemplate::new(302).insert_header("location", "/artifact"))
            .mount(&origin)
            .await;
        let transport = transport(Arc::new(CountingStats::default()));
        let mut proxy = test_proxy(&format!("ssh://{}", ssh.addr()), true);
        proxy.id = "artifact-proxy-pool".into();
        proxy.provider_type = scryer_domain::ProxyProviderType::SshTunnel;
        proxy.protocol = None;
        proxy.username_encrypted = Some("operator".into());
        proxy.private_key_encrypted = Some(CLIENT_ED25519_PEM.into());
        transport.proxy_client(&proxy).unwrap();
        let cached_at = transport.proxy_clients.lock().unwrap()[&proxy.id].created_at;
        for _ in 0..3 {
            let client = transport.proxy_client(&proxy).unwrap();
            // Hyper returns connections to its idle pool asynchronously, even after
            // the body is consumed. Verify reuse of our cached client directly.
            assert_eq!(
                transport.proxy_clients.lock().unwrap()[&proxy.id].created_at,
                cached_at,
                "requests reuse the cached client"
            );
            assert_eq!(
                client
                    .get(format!("{}/artifact", origin.uri()))
                    .send()
                    .await
                    .unwrap()
                    .text()
                    .await
                    .unwrap(),
                "artifact"
            );
        }
        let client = transport.proxy_client(&proxy).unwrap();
        let response = client
            .get(format!("{}/redirect", origin.uri()))
            .send()
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            302,
            "redirect policy remains owned by the artifact loop"
        );
        response.bytes().await.unwrap();
        let channels_before_edit = ssh.forwarded_targets().len();
        proxy.updated_at += chrono::Duration::seconds(1);
        let client = transport.proxy_client(&proxy).unwrap();
        assert_eq!(
            client
                .get(format!("{}/artifact", origin.uri()))
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap(),
            "artifact"
        );
        assert_eq!(ssh.forwarded_targets().len(), channels_before_edit + 1);
        let channels_before_expiry = ssh.forwarded_targets().len();
        {
            let mut clients = transport.proxy_clients.lock().unwrap();
            clients.get_mut(&proxy.id).unwrap().created_at -= ARTIFACT_PROXY_CLIENT_TTL;
        }
        let client = transport.proxy_client(&proxy).unwrap();
        assert_eq!(
            client
                .get(format!("{}/artifact", origin.uri()))
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap(),
            "artifact"
        );
        assert_eq!(ssh.forwarded_targets().len(), channels_before_expiry + 1);
        scryer_application::tunnel_proxy::stop_tunnel(&proxy.id);
        for i in 0..40 {
            let mut proxy = test_proxy("http://127.0.0.1:1", true);
            proxy.id = format!("bounded-cache-{i}");
            proxy.provider_type = scryer_domain::ProxyProviderType::Http;
            proxy.protocol = None;
            transport.proxy_client(&proxy).unwrap();
        }
        assert_eq!(
            transport.proxy_clients.lock().unwrap().len(),
            MAX_ARTIFACT_PROXY_CLIENTS
        );
    }

    impl IndexerStatsTracker for CountingStats {
        fn dispatch_gate(&self) -> Option<scryer_application::IndexerDispatchGate> {
            self.gate.clone()
        }
        fn record_query(&self, _: &str, _: &str, _: bool) {}
        fn record_grab(&self, _: &str, _: &str) {}
        fn record_api_limits(
            &self,
            _: &str,
            _: Option<u32>,
            _: Option<u32>,
            _: Option<u32>,
            _: Option<u32>,
        ) {
        }
        fn record_api_request_sent(&self, _: &str, _: &str) {
            self.sent.fetch_add(1, Ordering::SeqCst);
        }
        fn all_stats(&self) -> Vec<IndexerQueryStats> {
            Vec::new()
        }
    }

    #[derive(Default)]
    struct ResultRecorder(std::sync::Mutex<Vec<(String, Arc<std::sync::atomic::AtomicU64>)>>);

    struct RecordedCounter(Arc<std::sync::atomic::AtomicU64>);
    impl metrics::CounterFn for RecordedCounter {
        fn increment(&self, value: u64) {
            self.0
                .fetch_add(value, std::sync::atomic::Ordering::Relaxed);
        }
        fn absolute(&self, value: u64) {
            self.0
                .fetch_max(value, std::sync::atomic::Ordering::Relaxed);
        }
    }
    impl metrics::Recorder for ResultRecorder {
        fn describe_counter(
            &self,
            _: metrics::KeyName,
            _: Option<metrics::Unit>,
            _: metrics::SharedString,
        ) {
        }
        fn describe_gauge(
            &self,
            _: metrics::KeyName,
            _: Option<metrics::Unit>,
            _: metrics::SharedString,
        ) {
        }
        fn describe_histogram(
            &self,
            _: metrics::KeyName,
            _: Option<metrics::Unit>,
            _: metrics::SharedString,
        ) {
        }
        fn register_counter(
            &self,
            key: &metrics::Key,
            _: &metrics::Metadata<'_>,
        ) -> metrics::Counter {
            if key.name() != scryer_application::INDEXER_API_REQUESTS_METRIC {
                return metrics::Counter::noop();
            }
            let result = key
                .labels()
                .find(|label| label.key() == "result")
                .unwrap()
                .value()
                .to_string();
            let counter = Arc::new(std::sync::atomic::AtomicU64::new(0));
            self.0.lock().unwrap().push((result, counter.clone()));
            metrics::Counter::from_arc(Arc::new(RecordedCounter(counter)))
        }
        fn register_gauge(&self, _: &metrics::Key, _: &metrics::Metadata<'_>) -> metrics::Gauge {
            metrics::Gauge::noop()
        }
        fn register_histogram(
            &self,
            _: &metrics::Key,
            _: &metrics::Metadata<'_>,
        ) -> metrics::Histogram {
            metrics::Histogram::noop()
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn streaming_artifact_timeout_records_no_response() {
        let recorder = ResultRecorder::default();
        let _recording = metrics::set_default_local_recorder(&recorder);
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(1)))
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport(stats.clone());
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats,
        );
        let result = transport
            .fetch_response_direct(
                "fixture",
                &server.uri(),
                Duration::from_millis(100),
                &PluginEgressPolicy::default(),
                None,
                None,
                tally,
                ArtifactEgress::Direct,
            )
            .await;
        assert!(matches!(
            result,
            Err(AppError::DownloadSubmitUnavailable(_))
        ));
        let recorded = recorder.0.lock().unwrap();
        assert!(!recorded.is_empty());
        // A stalled HTTPS probe may consume the deadline before HTTP is sent.
        // Every dispatched attempt, including the fallback, has no response.
        for (outcome, count) in recorded.iter() {
            assert_eq!(outcome, "no_response");
            assert_eq!(count.load(Ordering::Relaxed), 1);
        }
    }

    /// A dead grab link is the operator's to fix by searching again, so the
    /// source-gone error says that rather than only quoting the status code.
    #[tokio::test(flavor = "current_thread")]
    async fn a_dead_artifact_link_tells_the_operator_to_search_again() {
        for status in [404u16, 410] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .respond_with(
                    ResponseTemplate::new(status).set_body_string("This download URL has expired"),
                )
                .mount(&server)
                .await;
            let stats = Arc::new(CountingStats {
                sent: AtomicU32::new(0),
                gate: None,
            });
            let transport = transport(stats.clone());
            let tally = IndexerRequestTally::new(
                "id".into(),
                "fixture".into(),
                IndexerErrorOperation::IndexerAction,
                stats,
            );
            let result = transport
                .fetch_response_direct(
                    "fixture",
                    &server.uri(),
                    Duration::from_secs(5),
                    &PluginEgressPolicy::default(),
                    None,
                    None,
                    tally,
                    ArtifactEgress::Direct,
                )
                .await;
            let Err(AppError::DownloadSourceGone(message)) = result else {
                panic!("HTTP {status} must be a source-gone error");
            };
            assert!(message.contains(&format!("HTTP {status}")), "{message}");
            assert!(message.contains("expired"), "{message}");
            assert!(message.contains("search again"), "{message}");
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn streaming_artifact_tally_survives_handoff_and_classifies_body() {
        for (body, outcome, succeeds) in [
            ("<nzb/>", "success", true),
            ("d4:infod4:name6:Titleaee", "success", true),
            (
                "<error code=\"500\" description=\"limit\"/>",
                "newznab_request_limit_reached",
                false,
            ),
        ] {
            let recorder = ResultRecorder::default();
            let _recording = metrics::set_default_local_recorder(&recorder);
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .respond_with(ResponseTemplate::new(200).set_body_string(body))
                .expect(1)
                .mount(&server)
                .await;
            let stats = Arc::new(CountingStats {
                sent: AtomicU32::new(0),
                gate: None,
            });
            let response = transport(stats)
                .fetch_response(None, &server.uri())
                .await
                .unwrap()
                .unwrap();
            let super::ArtifactFetchResponse::Http(response) = response else {
                panic!("HTTP response");
            };
            assert_request_outcomes(&recorder, &[]);
            let temp = tempfile::tempdir().unwrap();
            let store: Arc<dyn scryer_application::StagedNzbStore> = Arc::new(
                crate::downloads::staged_nzb_store::FileSystemStagedNzbStore::new(temp.path())
                    .await
                    .unwrap(),
            );
            let result = crate::indexers::artifact_staging::stage_or_buffer_nzb_response(
                response.response,
                Some(&response.tally),
                &store,
                &Arc::new(tokio::sync::Semaphore::new(1)),
                "fixture",
                None,
                None,
                &tokio_util::sync::CancellationToken::new(),
            )
            .await;
            assert_eq!(result.is_ok(), succeeds);
            drop(response.tally);
            let recorded: Vec<_> = recorder
                .0
                .lock()
                .unwrap()
                .iter()
                .map(|(label, count)| {
                    (
                        label.clone(),
                        count.load(std::sync::atomic::Ordering::Relaxed),
                    )
                })
                .collect();
            assert_eq!(recorded, vec![(outcome.to_string(), 1)]);
        }
    }

    fn transport(stats: Arc<CountingStats>) -> IndexerArtifactTransport {
        IndexerArtifactTransport::new(
            Arc::new(TestConfigRepository::default()),
            Arc::new(scryer_application::NullProxyConfigRepository),
        )
        .with_indexer_stats_tracker(stats)
    }

    fn test_config(base_url: &str, proxy_id: Option<&str>) -> IndexerConfig {
        let now = Utc::now();
        IndexerConfig {
            last_error_code: None,
            id: "indexer".into(),
            name: "fixture".into(),
            provider_type: "newznab".into(),
            base_url: base_url.into(),
            api_key_encrypted: None,
            rate_limit_seconds: None,
            rate_limit_burst: None,
            max_queries_per_minute: None,
            max_requests_per_month: None,
            max_grabs_per_month: None,
            max_requests_per_day: None,
            max_grabs_per_day: None,
            disabled_until: None,
            is_enabled: true,
            enable_interactive_search: true,
            enable_auto_search: true,
            proxy_config_id: proxy_id.map(str::to_string),
            download_client_id: None,
            seeding_profile_id: None,
            managed_parent_config_id: None,
            managed_child_key: None,
            managed_metadata_json: None,
            caps_snapshot_json: None,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            config_json: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn transport_with_config(
        stats: Arc<CountingStats>,
        config: IndexerConfig,
    ) -> IndexerArtifactTransport {
        IndexerArtifactTransport::new(
            Arc::new(TestConfigRepository {
                configs: vec![config],
            }),
            Arc::new(scryer_application::NullProxyConfigRepository),
        )
        .with_indexer_stats_tracker(stats)
    }

    fn transport_with_config_and_proxy(
        stats: Arc<CountingStats>,
        config: IndexerConfig,
        proxy: scryer_domain::ProxyConfig,
    ) -> IndexerArtifactTransport {
        IndexerArtifactTransport::new(
            Arc::new(TestConfigRepository {
                configs: vec![config],
            }),
            Arc::new(SingleProxyRepository(proxy)),
        )
        .with_indexer_stats_tracker(stats)
    }

    fn test_proxy(base_url: &str, is_enabled: bool) -> scryer_domain::ProxyConfig {
        let now = Utc::now();
        scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "solver".into(),
            name: "fixture solver".into(),
            provider_type: scryer_domain::ProxyProviderType::Byparr,
            protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
            base_url: base_url.into(),
            request_timeout_seconds: 5,
            is_enabled,
            username_encrypted: None,
            password_encrypted: None,
            remote_dns: false,
            private_key_encrypted: None,
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    struct SingleProxyRepository(scryer_domain::ProxyConfig);

    #[async_trait]
    impl ProxyConfigRepository for SingleProxyRepository {
        async fn list(
            &self,
            _: Option<scryer_domain::ProxyProviderType>,
        ) -> AppResult<Vec<scryer_domain::ProxyConfig>> {
            Ok(vec![self.0.clone()])
        }
        async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::ProxyConfig>> {
            Ok((id == self.0.id).then(|| self.0.clone()))
        }
        async fn create(
            &self,
            config: scryer_domain::ProxyConfig,
        ) -> AppResult<scryer_domain::ProxyConfig> {
            Ok(config)
        }
        async fn update(
            &self,
            config: scryer_domain::ProxyConfig,
        ) -> AppResult<scryer_domain::ProxyConfig> {
            Ok(config)
        }
        async fn delete(&self, _: &str) -> AppResult<()> {
            Ok(())
        }
        async fn record_health(
            &self,
            _: &str,
            _: scryer_domain::ProxyHealthStatus,
            _: Option<String>,
            _: Option<chrono::DateTime<Utc>>,
        ) -> AppResult<()> {
            Ok(())
        }
        async fn pin_host_key(
            &self,
            _: &str,
            _: &str,
            _: chrono::DateTime<Utc>,
            _: chrono::DateTime<Utc>,
        ) -> AppResult<bool> {
            Ok(true)
        }
        async fn clear_host_key(&self, _: &str) -> AppResult<()> {
            Ok(())
        }
        async fn count_solvers_reaching_through(&self, _: &str, _: bool) -> AppResult<u64> {
            Ok(0)
        }
    }

    #[tokio::test]
    async fn missing_assigned_solver_fails_before_artifact_http() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport_with_config(
            Arc::clone(&stats),
            test_config(&server.uri(), Some("missing")),
        );
        let result = transport
            .resolve(Some("indexer"), &format!("{}/grab", server.uri()), None)
            .await;
        let Err(error) = result else {
            panic!("missing solver must fail");
        };
        assert!(error.to_string().contains("proxy is no longer available"));
        assert!(server.received_requests().await.unwrap().is_empty());
        assert_eq!(stats.sent.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn metadata_destination_is_rejected_before_dispatch() {
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport_with_config(
            Arc::clone(&stats),
            test_config("http://169.254.169.254", None),
        );
        let result = transport
            .resolve(
                Some("indexer"),
                "http://169.254.169.254/latest/meta-data/",
                None,
            )
            .await;
        let Err(error) = result else {
            panic!("metadata destination must fail");
        };
        assert!(
            error
                .to_string()
                .contains("unsafe download artifact destination")
        );
        assert_eq!(stats.sent.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn disabled_assigned_solver_fails_before_artifact_http() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport_with_config_and_proxy(
            Arc::clone(&stats),
            test_config(&server.uri(), Some("solver")),
            test_proxy(&server.uri(), false),
        );
        let result = transport
            .resolve(Some("indexer"), &format!("{}/grab", server.uri()), None)
            .await;
        let Err(error) = result else {
            panic!("disabled solver must fail");
        };
        assert!(error.to_string().contains("proxy is disabled"));
        assert!(server.received_requests().await.unwrap().is_empty());
        assert_eq!(stats.sent.load(Ordering::SeqCst), 0);
    }

    /// An HTTP proxy that stands in for the route a solver is reached through.
    /// It refuses CONNECT, so the HTTPS-first probe falls back; answers a solve
    /// POST with a clearance cookie; serves the NZB only to a GET that presents
    /// that cookie; and challenges every other GET. Neither the indexer nor the
    /// solver name resolves, so only this proxy can answer.
    struct RoutedSolverFixture {
        endpoint: String,
        requests: Arc<Mutex<Vec<(String, bool)>>>,
        task: tokio::task::JoinHandle<()>,
    }

    impl Drop for RoutedSolverFixture {
        fn drop(&mut self) {
            self.task.abort();
        }
    }

    impl RoutedSolverFixture {
        async fn start(target: &'static str) -> Self {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let endpoint = format!("http://{}", listener.local_addr().unwrap());
            let requests = Arc::new(Mutex::new(Vec::new()));
            let recorded = Arc::clone(&requests);
            let task = tokio::spawn(async move {
                loop {
                    let (mut stream, _) = listener.accept().await.unwrap();
                    timeout(Duration::from_secs(30), async {
                        let mut head = Vec::new();
                        while !head.ends_with(b"\r\n\r\n") {
                            assert!(head.len() < 8192);
                            head.push(stream.read_u8().await.unwrap());
                        }
                        let head = String::from_utf8(head).unwrap();
                        let content_length = head
                            .lines()
                            .filter_map(|line| line.split_once(':'))
                            .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
                            .and_then(|(_, value)| value.trim().parse::<usize>().ok())
                            .unwrap_or(0);
                        let mut body = vec![0u8; content_length];
                        stream.read_exact(&mut body).await.unwrap();
                        let first = head.lines().next().unwrap().to_string();
                        let cleared = head.lines().any(|line| {
                            line.to_ascii_lowercase().starts_with("cookie:")
                                && line.contains("cf_clearance=synthetic")
                        });
                        recorded.lock().unwrap().push((first.clone(), cleared));
                        let (status, content_type, body) = if first.starts_with("CONNECT ") {
                            (502, "text/plain", String::new())
                        } else if first.starts_with("POST ") {
                            (
                                200,
                                "application/json",
                                serde_json::json!({
                                    "status": "ok",
                                    "solution": {
                                        "url": target,
                                        "status": 503,
                                        "headers": { "content-type": "text/html" },
                                        "cookies": [{ "name": "cf_clearance", "value": "synthetic" }],
                                        "userAgent": "Synthetic UA",
                                        "response": "<html>Just a moment</html>"
                                    }
                                })
                                .to_string(),
                            )
                        } else if cleared {
                            (200, "application/x-nzb", "<nzb></nzb>".to_string())
                        } else {
                            (
                                403,
                                "text/html",
                                "<html><title>Just a moment...</title></html>".to_string(),
                            )
                        };
                        let response = format!(
                            "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\nContent-Type: {content_type}\r\nConnection: close\r\n\r\n{body}",
                            body.len(),
                        );
                        stream.write_all(response.as_bytes()).await.unwrap();
                        stream.shutdown().await.unwrap();
                    })
                    .await
                    .expect("route request must complete");
                }
            });
            Self {
                endpoint,
                requests,
                task,
            }
        }

        fn lines(&self) -> Vec<(String, bool)> {
            self.requests.lock().unwrap().clone()
        }
    }

    #[tokio::test]
    async fn a_routed_solver_fetches_solves_and_reuses_clearance_through_its_route() {
        const TARGET: &str = "http://api.routed-fixture.test/grab?id=fixture";
        let route_proxy = RoutedSolverFixture::start(TARGET).await;
        let mut route = test_proxy(&route_proxy.endpoint, true);
        route.id = "route".into();
        route.provider_type = scryer_domain::ProxyProviderType::Http;
        route.protocol = None;
        let mut solver = test_proxy("http://solver.invalid:8191", true);
        solver.id = "routed-artifact-solver".into();
        solver.reach_through_proxy_config_id = Some(route.id.clone());
        solver.reach_through = Some(Box::new(route));
        let stats = Arc::new(CountingStats::default());
        let mut config = test_config("https://api.routed-fixture.test/api", Some("solver"));
        config.proxy_config_id = Some(solver.id.clone());
        let mut transport = transport_with_config_and_proxy(Arc::clone(&stats), config, solver);
        transport.outbound_http = OutboundHttpClient::new(
            generic_reqwest_client(),
            RateLimitRegistry::isolated_indexers(),
        );

        for _ in 0..2 {
            let resolved = timeout(
                Duration::from_secs(30),
                transport.resolve(Some("indexer"), TARGET, None),
            )
            .await
            .expect("artifact request must complete")
            .expect("the routed solver should resolve the artifact");
            let ResolvedDownloadArtifact::Nzb { bytes, .. } = resolved else {
                panic!("expected buffered NZB");
            };
            assert_eq!(bytes.as_ref(), b"<nzb></nzb>");
        }

        let connect = "CONNECT api.routed-fixture.test:443 HTTP/1.1".to_string();
        let get = format!("GET {TARGET} HTTP/1.1");
        assert_eq!(
            route_proxy.lines(),
            vec![
                // The first attempt, HTTPS first, both through the route.
                (connect.clone(), false),
                (get.clone(), false),
                // The solve POST dials the solver through the route.
                (
                    "POST http://solver.invalid:8191/v1 HTTP/1.1".to_string(),
                    false
                ),
                // The fetch after the solve presents the clearance.
                (connect.clone(), false),
                (get.clone(), true),
                // The next artifact reuses the cached clearance, still routed.
                (connect, false),
                (get, true),
            ]
        );
    }

    #[tokio::test]
    async fn a_solver_whose_route_is_unresolved_never_fetches_an_artifact() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        let mut solver = test_proxy(&server.uri(), true);
        solver.reach_through_proxy_config_id = Some("route-gone".into());
        let stats = Arc::new(CountingStats::default());
        let transport = transport_with_config_and_proxy(
            Arc::clone(&stats),
            test_config(&server.uri(), Some("solver")),
            solver,
        );
        let result = transport
            .resolve(Some("indexer"), &format!("{}/grab", server.uri()), None)
            .await;
        match result {
            Err(AppError::DownloadSubmitUnavailable(_)) => {}
            Err(other) => panic!("an unresolved route must refuse as unavailable, got {other}"),
            Ok(_) => panic!("an unresolved route must refuse"),
        }
        assert!(server.received_requests().await.unwrap().is_empty());
        assert_eq!(stats.sent.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn assigned_solver_rejects_other_host_before_artifact_http() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport_with_config_and_proxy(
            Arc::clone(&stats),
            test_config(&server.uri(), Some("solver")),
            test_proxy(&server.uri(), true),
        );
        let result = transport
            .resolve(Some("indexer"), "http://127.0.0.2:1/grab", None)
            .await;
        let Err(error) = result else {
            panic!("host mismatch must fail");
        };
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::ArtifactReason::OriginMismatch.code())
        );
        assert!(server.received_requests().await.unwrap().is_empty());
        assert_eq!(stats.sent.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn configured_hop_and_external_redirect_have_exact_dashboard_count() {
        let external = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/final"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"<nzb></nzb>"))
            .mount(&external)
            .await;
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/grab"))
            .respond_with(ResponseTemplate::new(302).insert_header(
                "Location",
                format!("{}/final", external.uri().replace("127.0.0.1", "localhost")),
            ))
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport(Arc::clone(&stats));
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats.clone(),
        );
        let response = transport
            .fetch_response_direct(
                "fixture",
                &format!("{}/grab", server.uri()),
                Duration::from_secs(5),
                &PluginEgressPolicy::for_operator_configured_url(&server.uri()),
                Some(&server.uri()),
                None,
                tally,
                ArtifactEgress::Direct,
            )
            .await
            .expect("redirect fetch");
        drop(response);
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        assert_eq!(external.received_requests().await.unwrap().len(), 1);
        assert_eq!(stats.sent.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn closed_gate_prevents_artifact_http() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        let gate = scryer_application::IndexerDispatchGate::default();
        gate.close();
        let stats = Arc::new(CountingStats {
            gate: Some(gate),
            ..Default::default()
        });
        let transport = transport(Arc::clone(&stats));
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats.clone(),
        );
        let result = transport
            .fetch_response_direct(
                "fixture",
                &server.uri(),
                Duration::from_secs(5),
                &PluginEgressPolicy::default(),
                None,
                None,
                tally,
                ArtifactEgress::Direct,
            )
            .await;
        let Err(error) = result else {
            panic!("closed gate must reject before HTTP");
        };
        assert_matches!(error, AppError::DownloadSubmitUnavailable(_));
        assert!(server.received_requests().await.unwrap().is_empty());
        assert_eq!(stats.sent.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn redirects_resolve_magnets_and_reject_loops() {
        let server = MockServer::start().await;
        let magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
        Mock::given(method("GET"))
            .and(path("/magnet"))
            .respond_with(ResponseTemplate::new(302).insert_header("Location", magnet))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/a"))
            .respond_with(ResponseTemplate::new(302).insert_header("Location", "/b"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/b"))
            .respond_with(ResponseTemplate::new(302).insert_header("Location", "/a"))
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport(Arc::clone(&stats));
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats.clone(),
        );
        let resolved = transport
            .fetch_response_direct(
                "fixture",
                &format!("{}/magnet", server.uri()),
                Duration::from_secs(5),
                &PluginEgressPolicy::default(),
                None,
                None,
                tally,
                ArtifactEgress::Direct,
            )
            .await
            .expect("magnet redirect");
        assert!(matches!(
            resolved,
            ArtifactFetchResponse::Resolved(ResolvedDownloadArtifact::Magnet { .. })
        ));
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats,
        );
        let loop_result = transport
            .fetch_response_direct(
                "fixture",
                &format!("{}/a", server.uri()),
                Duration::from_secs(5),
                &PluginEgressPolicy::default(),
                None,
                None,
                tally,
                ArtifactEgress::Direct,
            )
            .await;
        let Err(error) = loop_result else {
            panic!("loop must fail");
        };
        assert!(error.to_string().contains("redirect looped"));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cross_origin_redirect_strips_session_headers() {
        let recorder = ResultRecorder::default();
        let _recording = metrics::set_default_local_recorder(&recorder);
        let target = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/final"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"<nzb></nzb>"))
            .mount(&target)
            .await;
        let origin = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/grab"))
            .and(header("cookie", "secret=yes"))
            .respond_with(
                ResponseTemplate::new(302)
                    .insert_header("Location", format!("{}/final", target.uri())),
            )
            .mount(&origin)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport(Arc::clone(&stats));
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats,
        );
        transport
            .fetch(
                "fixture",
                &format!("{}/grab", origin.uri()),
                &[("Cookie".into(), "secret=yes".into())],
                Duration::from_secs(5),
                &PluginEgressPolicy::default(),
                Some(&origin.uri()),
                None,
                &tally,
                ArtifactEgress::Direct,
            )
            .await
            .expect("fetch succeeds");
        let target_request = target.received_requests().await.unwrap().pop().unwrap();
        assert!(target_request.headers.get("cookie").is_none());
        drop(tally);
        assert_request_outcomes(&recorder, &["http_302", "success"]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn quota_response_with_assigned_solver_does_not_dispatch_solver() {
        let recorder = ResultRecorder::default();
        let _recording = metrics::set_default_local_recorder(&recorder);
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/grab"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"<error code="500"/>"#))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport(Arc::clone(&stats));
        let now = Utc::now();
        let proxy = scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "solver".into(),
            name: "fixture solver".into(),
            provider_type: scryer_domain::ProxyProviderType::Byparr,
            protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
            base_url: server.uri(),
            request_timeout_seconds: 5,
            is_enabled: true,
            username_encrypted: None,
            password_encrypted: None,
            remote_dns: false,
            private_key_encrypted: None,
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
        };
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats.clone(),
        );
        let policy = PluginEgressPolicy::for_operator_configured_url(&server.uri());
        let quota_result = transport
            .resolve_via_solver(
                &proxy,
                &format!("{}/grab", server.uri()),
                None,
                &policy,
                &server.uri(),
                ArtifactCooldown::fixture(),
                &tally,
            )
            .await;
        let Err(error) = quota_result else {
            panic!("quota must propagate");
        };
        assert_matches!(error, AppError::NewznabQuotaExceeded { code: 500, .. });
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        assert_eq!(stats.sent.load(Ordering::SeqCst), 1);
        drop(tally);
        assert_request_outcomes(&recorder, &["newznab_request_limit_reached"]);
    }

    #[tokio::test]
    async fn assigned_solver_preserves_rate_limit_source_gone_and_api_disabled_without_solver() {
        for (status, body, label) in [
            (429, "", "rate limit"),
            (404, "", "not found"),
            (410, "", "gone"),
            (200, r#"<error code="501"/>"#, "grab quota"),
            (200, r#"<error code="910"/>"#, "api disabled"),
        ] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/grab"))
                .respond_with(ResponseTemplate::new(status).set_body_string(body))
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(path("/v1"))
                .respond_with(ResponseTemplate::new(500))
                .expect(0)
                .mount(&server)
                .await;
            let stats = Arc::new(CountingStats {
                sent: AtomicU32::new(0),
                gate: None,
            });
            let mut transport = transport(Arc::clone(&stats));
            // Each response case is independent of the preceding 429 cooldown.
            transport.outbound_http =
                OutboundHttpClient::new(generic_reqwest_client(), RateLimitRegistry::isolated());
            let now = Utc::now();
            let proxy = scryer_domain::ProxyConfig {
                reach_through_proxy_config_id: None,
                reach_through: None,
                id: "solver".into(),
                name: "fixture solver".into(),
                provider_type: scryer_domain::ProxyProviderType::Byparr,
                protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
                base_url: server.uri(),
                request_timeout_seconds: 5,
                is_enabled: true,
                username_encrypted: None,
                password_encrypted: None,
                remote_dns: false,
                private_key_encrypted: None,
                private_key_passphrase_encrypted: None,
                peer_public_key: None,
                preshared_key_encrypted: None,
                tunnel_public_key: None,
                tunnel_addresses: Vec::new(),
                tunnel_dns_servers: Vec::new(),
                tunnel_mtu: None,
                tunnel_keepalive_seconds: None,
                host_key_fingerprint: None,
                host_key_pinned_at: None,
                last_health_status: None,
                last_error_message: None,
                last_error_at: None,
                created_at: now,
                updated_at: now,
            };
            let tally = IndexerRequestTally::new(
                "id".into(),
                "fixture".into(),
                IndexerErrorOperation::IndexerAction,
                stats.clone(),
            );
            let policy = PluginEgressPolicy::for_operator_configured_url(&server.uri());
            let result = transport
                .resolve_via_solver(
                    &proxy,
                    &format!("{}/grab", server.uri()),
                    None,
                    &policy,
                    &server.uri(),
                    ArtifactCooldown::fixture(),
                    &tally,
                )
                .await;
            let Err(error) = result else {
                panic!("{label} must propagate");
            };
            match status {
                429 => assert_matches!(error, AppError::TemporaryUnavailable { .. }),
                404 | 410 => assert_matches!(
                    &error, AppError::DownloadSourceGone(message) if message.contains("search again"),
                    "{label}: {error:?}"
                ),
                _ if body.contains("501") => {
                    assert_matches!(error, AppError::NewznabQuotaExceeded { code: 501, .. })
                }
                _ => assert_matches!(error, AppError::NewznabQuotaExceeded { code: 910, .. }),
            }
            assert_eq!(
                server.received_requests().await.unwrap().len(),
                1,
                "{label}"
            );
            assert_eq!(stats.sent.load(Ordering::SeqCst), 1, "{label}");
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn assigned_solver_uses_successful_direct_artifact_without_solver_post() {
        let recorder = ResultRecorder::default();
        let _recording = metrics::set_default_local_recorder(&recorder);
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/grab"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"<nzb></nzb>"))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport(Arc::clone(&stats));
        let now = Utc::now();
        let proxy = scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "solver".into(),
            name: "fixture solver".into(),
            provider_type: scryer_domain::ProxyProviderType::Byparr,
            protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
            base_url: server.uri(),
            request_timeout_seconds: 5,
            is_enabled: true,
            username_encrypted: None,
            password_encrypted: None,
            remote_dns: false,
            private_key_encrypted: None,
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
        };
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats.clone(),
        );
        let policy = PluginEgressPolicy::for_operator_configured_url(&server.uri());
        let artifact = transport
            .resolve_via_solver(
                &proxy,
                &format!("{}/grab", server.uri()),
                None,
                &policy,
                &server.uri(),
                ArtifactCooldown::fixture(),
                &tally,
            )
            .await
            .expect("direct artifact");
        assert_matches!(artifact, ResolvedDownloadArtifact::Nzb { .. });
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        assert_eq!(stats.sent.load(Ordering::SeqCst), 1);
        drop(tally);
        assert_request_outcomes(&recorder, &["success"]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn solver_post_counts_as_an_indexer_request_alongside_direct_grabs() {
        let recorder = ResultRecorder::default();
        let _recording = metrics::set_default_local_recorder(&recorder);
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/grab"))
            .respond_with(ChallengeThenArtifact(AtomicU32::new(0)))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": { "status": 500, "cookies": ["clearance=x"] }
            })))
            .mount(&server)
            .await;
        let stats = Arc::new(CountingStats {
            sent: AtomicU32::new(0),
            gate: None,
        });
        let transport = transport(Arc::clone(&stats));
        let now = Utc::now();
        let proxy = scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "solver".into(),
            name: "fixture solver".into(),
            provider_type: scryer_domain::ProxyProviderType::Byparr,
            protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
            base_url: server.uri(),
            request_timeout_seconds: 5,
            is_enabled: true,
            username_encrypted: None,
            password_encrypted: None,
            remote_dns: false,
            private_key_encrypted: None,
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
        };
        let tally = IndexerRequestTally::new(
            "id".into(),
            "fixture".into(),
            IndexerErrorOperation::IndexerAction,
            stats.clone(),
        );
        let policy = PluginEgressPolicy::for_operator_configured_url(&server.uri());
        let artifact = transport
            .resolve_via_solver(
                &proxy,
                &format!("{}/grab", server.uri()),
                None,
                &policy,
                &server.uri(),
                ArtifactCooldown::fixture(),
                &tally,
            )
            .await
            .expect("solver retry resolves artifact");
        assert_matches!(artifact, ResolvedDownloadArtifact::Nzb { .. });
        let requests = server.received_requests().await.unwrap();
        assert_eq!(
            requests
                .iter()
                .filter(|request| request.url.path() == "/grab")
                .count(),
            2
        );
        assert_eq!(
            requests
                .iter()
                .filter(|request| request.url.path() == "/v1")
                .count(),
            1
        );
        assert_eq!(
            stats.sent.load(Ordering::SeqCst),
            3,
            "two HTTP grabs and one solver-relayed grab each count as dispatches; the HTTPS probes never connect"
        );
        drop(tally);
        assert_request_outcomes(
            &recorder,
            &["http_server_error", "http_server_error", "success"],
        );
    }

    fn assert_request_outcomes(recorder: &ResultRecorder, expected: &[&str]) {
        let actual: Vec<_> = recorder
            .0
            .lock()
            .unwrap()
            .iter()
            .map(|(label, count)| (label.clone(), count.load(Ordering::Relaxed)))
            .collect();
        assert_eq!(
            actual,
            expected
                .iter()
                .map(|label| (label.to_string(), 1))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn artifact_classification_keeps_body_magnets_and_rejects_fake_torrents() {
        let magnet = "magnet:?xt=urn:btih:0123456789012345678901234567890123456789";
        let artifact = classify(
            "fixture",
            Some("https://example.invalid/get"),
            None,
            magnet.as_bytes().to_vec(),
            None,
        )
        .unwrap();
        assert_matches!(artifact, ResolvedDownloadArtifact::Magnet { uri, .. } if uri == magnet);
        assert!(
            classify(
                "fixture",
                Some("https://example.invalid/file.torrent"),
                None,
                b"<html>Login required</html>".to_vec(),
                None
            )
            .is_err()
        );
    }

    #[test]
    fn newznab_grab_quota_errors_are_typed() {
        for code in [500, 501] {
            let error = classify(
                "fixture",
                None,
                None,
                format!(r#"<?xml version="1.0"?><error code="{code}"/>"#).into_bytes(),
                None,
            )
            .expect_err("quota error must not be treated as an artifact");
            assert_matches!(
                error, AppError::NewznabQuotaExceeded { code: actual, .. } if actual == code
            );
        }
    }

    /// A UTF-8 NZB whose 2-byte character starts at byte 4095, so a 4 KiB cut
    /// splits it.
    fn nzb_with_character_across_the_probe_cut() -> Vec<u8> {
        let mut bytes =
            br#"<?xml version="1.0" encoding="utf-8"?><nzb><head><meta type="name">"#.to_vec();
        bytes.resize(4095, b'a');
        bytes.extend_from_slice("\u{e9}</meta></head><file/></nzb>".as_bytes());
        bytes
    }

    #[test]
    fn nzbs_that_are_not_strict_utf8_or_open_with_a_prolog_classify_as_nzb() {
        let latin1 = b"<?xml version=\"1.0\" encoding=\"iso-8859-1\"?>\n<nzb xmlns=\"http://www.newzbin.com/DTD/2003/nzb\"><head><meta type=\"poster\">Andr\xe9</meta></head><file poster=\"Andr\xe9 &lt;a@example.invalid&gt;\" date=\"1\" subject=\"Synthetic.Caf\xe9.mkv yEnc (1/1)\"><groups><group>alt.binaries.test</group></groups><segments><segment bytes=\"1\" number=\"1\">a@example.invalid</segment></segments></file></nzb>".to_vec();
        let straddling = nzb_with_character_across_the_probe_cut();
        let mut bom = b"\xef\xbb\xbf".to_vec();
        bom.extend_from_slice(br#"<?xml version="1.0" encoding="utf-8"?><nzb><file/></nzb>"#);
        let comment = b"<!-- generated by a synthetic indexer -->\n<nzb><file/></nzb>".to_vec();
        let whitespace = b" \r\n\t<nzb><file/></nzb>".to_vec();
        let bom_comment =
            b"\xef\xbb\xbf\n<!-- a --><?pi x?>  <!-- b -->\n<NZB><file/></NZB>".to_vec();

        // The two fixtures that a strict UTF-8 read of the probe window refuses.
        assert!(std::str::from_utf8(&latin1[..latin1.len().min(4096)]).is_err());
        assert!(std::str::from_utf8(&straddling[..4096]).is_err());

        for (label, bytes) in [
            ("latin-1", latin1),
            ("straddling character", straddling),
            ("byte order mark", bom),
            ("leading comment", comment),
            ("leading whitespace", whitespace),
            ("byte order mark and prolog", bom_comment),
        ] {
            assert!(super::looks_nzb(&bytes), "{label}");
            let artifact = classify("fixture", None, None, bytes.clone(), None)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"));
            assert_matches!(
                &artifact, ResolvedDownloadArtifact::Nzb { bytes: kept, .. } if *kept == bytes,
                "{label}"
            );
        }
    }

    #[test]
    fn html_rss_and_newznab_errors_still_do_not_classify_as_nzb() {
        for (label, bytes) in [
            ("html", b"<!DOCTYPE html><html><body>Login required</body></html>".to_vec()),
            ("html with bom", b"\xef\xbb\xbf<!DOCTYPE html><html></html>".to_vec()),
            ("html after a comment", b"<!-- nzb --><html><nzb></html>".to_vec()),
            ("latin-1 html", b"<html><body>Caf\xe9 <nzb></body></html>".to_vec()),
            (
                "rss",
                br#"<?xml version="1.0"?><rss version="2.0"><channel><title>feed</title></channel></rss>"#.to_vec(),
            ),
            (
                "newznab error",
                br#"<?xml version="1.0"?><error code="100" description="Incorrect user credentials"/>"#.to_vec(),
            ),
            ("unterminated comment", b"<!-- <nzb>".to_vec()),
            ("plain text", b"nzb not found".to_vec()),
        ] {
            assert!(!super::looks_nzb(&bytes), "{label}");
            let error = classify("fixture", None, None, bytes, None)
                .expect_err(label);
            assert_eq!(
                error.validation_reason(),
                Some(crate::error_reasons::ArtifactReason::TypeUnsupported.code()),
                "{label}: {error:?}"
            );
        }
        let error = classify(
            "fixture",
            None,
            Some(&serde_json::json!({"content-type": "application/x-nzb"})),
            b"<html><body>Login required</body></html>".to_vec(),
            None,
        )
        .expect_err("an html page served as an NZB is refused");
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::NzbReason::ResolvedInvalid.code())
        );
    }

    #[test]
    fn newznab_api_disabled_is_a_hard_error() {
        let error = classify(
            "fixture",
            None,
            None,
            br#"<?xml version="1.0"?><error code="910"/>"#.to_vec(),
            None,
        )
        .expect_err("disabled API must not be treated as an artifact");
        assert_matches!(error, AppError::NewznabQuotaExceeded { code: 910, .. });
    }

    #[test]
    fn torrent_classification_keeps_validated_v1_info_hash() {
        let bytes = b"d4:infod3:foo3:baree".to_vec();
        let artifact = classify(
            "fixture",
            Some("https://indexer.test/file.torrent"),
            None,
            bytes,
            None,
        )
        .expect("valid torrent must resolve");
        let ResolvedDownloadArtifact::TorrentFile { info_hash_hint, .. } = artifact else {
            panic!("expected torrent artifact");
        };
        assert_eq!(
            info_hash_hint.as_deref(),
            Some("6d2262126feb6ec7bd3464935025c8c609c0119d")
        );
    }

    #[test]
    fn torrent_classification_hashes_pure_v2_and_preserves_hybrid_v1_identity() {
        for (info, expected) in [
            (
                "d9:file treed10:Titlea.bind0:d6:lengthi0eeee12:meta versioni2e4:name6:Titlea12:piece lengthi16384ee",
                "9049909a59fbd17feba71152334e41bbe9dcb75d3421130d0de9dcedd7c2d011",
            ),
            (
                "d6:lengthi0e12:meta versioni2e4:name6:Titlea12:piece lengthi16384e6:pieces0:e",
                "e72f7c79ef4428064ae525a67227bddd68d60e83",
            ),
        ] {
            let bytes = format!("d4:info{info}e").into_bytes();
            let artifact = classify("fixture", None, None, bytes, None).unwrap();
            let ResolvedDownloadArtifact::TorrentFile { info_hash_hint, .. } = artifact else {
                panic!("expected torrent");
            };
            assert_eq!(info_hash_hint.as_deref(), Some(expected));
        }
        // A similarly named nested field or opaque string is not the version.
        assert_eq!(
            super::torrent_hash(b"d4:infod4:metad12:meta versioni2eeee")
                .unwrap()
                .len(),
            40
        );
    }

    #[test]
    fn torrent_classification_rejects_noncanonical_integers() {
        for integer in ["", "abc", "-", "+1", "01", "-01", "-0", "1.0", "1 2", " 1"] {
            for value in [format!("i{integer}e"), format!("li{integer}ee")] {
                let bytes = format!("d4:infod6:length{value}ee").into_bytes();
                assert!(
                    classify("fixture", None, None, bytes, None).is_err(),
                    "{integer}"
                );
            }
        }
        // Bencode integers have no fixed-width limit; their lexical form does.
        for integer in ["0", "1", "-1", "999999999999999999999999999999999999"] {
            let bytes = format!("d4:infod6:lengthi{integer}eee").into_bytes();
            assert!(super::torrent_hash(&bytes).is_some(), "{integer}");
        }
    }

    #[test]
    fn torrent_classification_rejects_noncanonical_string_lengths() {
        for bytes in [
            &b"d04:infode"[..],
            b"d+4:infode",
            b"d 4:infode",
            b"d4:infod4:name04:testee",
            b"d4:infod4:name00:ee",
            b"d4:infod04:name4:testee",
            b"d4:infod4:name999999999999999999999999999999:testee",
            b"d4:infod4:name4:tes",
        ] {
            assert!(classify("fixture", None, None, bytes.to_vec(), None).is_err());
        }
        for bytes in [&b"d4:infod4:name0:ee"[..], b"d4:infod4:name4:testee"] {
            assert!(torrent_hash(bytes).is_some());
        }
    }

    struct ResolvingIndexerClient {
        calls: std::sync::Mutex<Vec<String>>,
        artifact: Option<ResolvedDownloadArtifact>,
    }

    #[async_trait]
    impl scryer_application::IndexerClient for ResolvingIndexerClient {
        async fn search(
            &self,
            _query: String,
            _ids: std::collections::HashMap<String, String>,
            _category: Option<String>,
            _facet: Option<String>,
            _id_search_facet: Option<String>,
            _newznab_categories: Option<Vec<String>>,
            _indexer_routing: Option<scryer_application::IndexerRoutingPlan>,
            _mode: scryer_application::SearchMode,
            _operation: scryer_application::IndexerErrorOperation,
            _season: Option<u32>,
            _episode: Option<u32>,
            _absolute_episode: Option<u32>,
            _year: Option<i32>,
            _tagged_aliases: Vec<scryer_domain::TaggedAlias>,
            _learning_context: Option<scryer_application::IndexerSearchLearningContext>,
            _cancel_token: CancellationToken,
        ) -> AppResult<scryer_application::IndexerSearchResponse> {
            Err(AppError::Repository(
                "search is not used in this test".to_string(),
            ))
        }

        async fn resolve_download(
            &self,
            download_url: &str,
        ) -> AppResult<Option<ResolvedDownloadArtifact>> {
            self.calls.lock().unwrap().push(download_url.to_string());
            Ok(self.artifact.clone())
        }
    }

    struct ResolvingIndexerProvider {
        client: Arc<dyn scryer_application::IndexerClient>,
    }

    impl IndexerPluginProvider for ResolvingIndexerProvider {
        fn client_for_provider(
            &self,
            _config: &IndexerConfig,
        ) -> Option<Arc<dyn scryer_application::IndexerClient>> {
            Some(Arc::clone(&self.client))
        }

        fn available_provider_types(&self) -> Vec<String> {
            vec!["cardigann".to_string()]
        }

        fn scoring_policies(&self) -> Vec<scryer_rules::UserPolicy> {
            vec![]
        }
    }

    #[tokio::test]
    async fn indexer_owned_download_resolution_runs_before_direct_fallback() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        let client = Arc::new(ResolvingIndexerClient {
            calls: std::sync::Mutex::new(Vec::new()),
            artifact: Some(ResolvedDownloadArtifact::TorrentFile {
                bytes: b"torrent bytes".to_vec().into(),
                file_name: Some("release.torrent".to_string()),
                content_type: Some("application/x-bittorrent".to_string()),
                info_hash_hint: Some("0123456789012345678901234567890123456789".to_string()),
            }),
        });
        let transport = transport_with_config(
            Arc::new(CountingStats {
                sent: AtomicU32::new(0),
                gate: None,
            }),
            test_config(&server.uri(), None),
        )
        .with_indexer_plugin_provider(Arc::new(ResolvingIndexerProvider {
            client: client.clone(),
        }));
        let download_url = format!("{}/download/1", server.uri());

        let response = transport
            .fetch_response(Some("indexer"), &download_url)
            .await
            .expect("indexer-owned resolution should avoid the direct fallback");

        assert_eq!(
            client.calls.lock().unwrap().as_slice(),
            std::slice::from_ref(&download_url)
        );
        assert!(
            matches!(response, Some(ArtifactFetchResponse::Resolved(ResolvedDownloadArtifact::TorrentFile {
                ref bytes,
                ..
            })) if bytes.as_ref() == b"torrent bytes")
        );
    }

    #[tokio::test]
    async fn indexers_without_a_grab_flow_fall_through_to_the_direct_fetch() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-type", "application/x-nzb")
                    .set_body_bytes(b"<nzb/>".to_vec()),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client = Arc::new(ResolvingIndexerClient {
            calls: std::sync::Mutex::new(Vec::new()),
            artifact: None,
        });
        let transport = transport_with_config(
            Arc::new(CountingStats {
                sent: AtomicU32::new(0),
                gate: None,
            }),
            test_config(&server.uri(), None),
        )
        .with_indexer_plugin_provider(Arc::new(ResolvingIndexerProvider {
            client: client.clone(),
        }));
        let download_url = format!("{}/download/2", server.uri());

        let response = transport
            .fetch_response(Some("indexer"), &download_url)
            .await
            .expect("a `None` grab answer keeps the direct fetch");

        assert_eq!(client.calls.lock().unwrap().len(), 1);
        assert!(matches!(response, Some(ArtifactFetchResponse::Http(_))));
    }
}
