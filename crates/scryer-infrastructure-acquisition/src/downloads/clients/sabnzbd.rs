use std::path::PathBuf;

use async_compression::tokio::bufread::ZstdDecoder;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::{StatusCode, Url, multipart};
use scryer_application::disk::{Disk, Open, Remove};
use scryer_application::{
    AppError, AppResult, DownloadClient, DownloadClientAddRequest, DownloadClientStatus,
    DownloadGrabResult, NullStagedNzbStore, PluginFailureReason, RateLimitCooldownAction,
    StagedNzbRef, StagedNzbStore,
};
use scryer_domain::{CompletedDownload, DownloadQueueItem, DownloadQueueState};
use scryer_outbound_http::{
    OutboundHttpClient, OutboundHttpError, RateLimitRegistry, RequestPolicy, generic_reqwest_client,
};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::sync::{OnceCell, Semaphore};
use tokio_util::io::ReaderStream;
use tracing::{debug, info, warn};

use super::{lenient_f64, lenient_i64};
use super::{parse_duration_seconds, reply_text, resolve_staged_nzb_for_request};
use scryer_codec::json::lenient::Scalar;

#[path = "sabnzbd_reply.rs"]
mod reply;
use reply::{
    SabAttention, SabJobStatus, SabListing, SabMode, SabPriority, SabReply, SabSlot,
    SabSlotElement, SabSlotName, SabStatusFlag, reply_matches_mode, reply_reports_empty_removal,
};

/// Rows requested when this adapter reads history on its own account.
///
/// The poller reads one history page per tick and both projections (the queue
/// view's rows and the recent-completed lookup's rows) come out of it, so the
/// page size is the whole recent window Scryer sees between direct per-item
/// lookups. Sonarr's equivalent bound is 60.
const SABNZBD_HISTORY_PAGE_SIZE: usize = 100;

/// Largest reply read for a call whose answer does not grow with the queue or
/// the history: an add, a status, the config, the categories, a mutation.
/// Those answer in kilobytes; a reply past this is not one and is treated as
/// a reply that could not be read.
const SABNZBD_MAX_REPLY_BYTES: usize = 32 * 1024 * 1024;

/// Largest reply read for `mode=queue` or `mode=history`. The queue mode
/// answers with the whole queue, and a history page grows with the page size a
/// caller asks for, so the bound only refuses a reply no real listing reaches.
/// It equals the codec's default decode bound, so a reply this read accepts
/// is one the decode accepts.
const SABNZBD_MAX_LISTING_REPLY_BYTES: usize = scryer_codec::json::Limits::DEFAULT.max_bytes;

/// The reply limit for one API call. `mode=queue` answers with the whole queue
/// and `mode=history` with pages a caller may size by the history it is
/// listing, so both legitimately grow with what the backend holds and take the
/// listing bound.
fn sab_reply_limit(mode: SabMode) -> usize {
    if mode.is_listing() {
        SABNZBD_MAX_LISTING_REPLY_BYTES
    } else {
        SABNZBD_MAX_REPLY_BYTES
    }
}

/// A reply body as text, refused once it passes `limit` bytes. Invalid UTF-8
/// is replaced rather than refused; a valid body is not copied.
async fn read_sab_reply(response: reqwest::Response, limit: usize) -> Result<String, String> {
    match scryer_outbound_http::read_body_bounded(response, limit).await {
        Ok(bytes) => Ok(reply_text(bytes)),
        Err(scryer_outbound_http::BoundedBodyError::TooLarge { limit }) => {
            Err(format!("reply exceeded {limit} bytes"))
        }
        Err(scryer_outbound_http::BoundedBodyError::Read(err)) => Err(err.to_string()),
    }
}

#[derive(Clone)]
pub struct SabnzbdDownloadClient {
    base_url: String,
    api_key: Option<String>,
    username: Option<String>,
    password: Option<String>,
    outbound_http: OutboundHttpClient,
    staged_nzb_store: Arc<dyn StagedNzbStore>,
    staged_nzb_pipeline_limit: Arc<Semaphore>,
    /// The SAB API path that answered a read for this backend, cached so
    /// mutations (addfile) can be pinned to it instead of guessing between
    /// `<base>/api` and `<base>/sabnzbd/api` on every submit. Real SABnzbd and
    /// nzbdav answer at `/api`; altmount serves the SAB-compat API at
    /// `/sabnzbd/api` (its `/api` is a different application). Discovering the
    /// path with an idempotent GET and pinning the POST there is what lets a
    /// landed-but-lost addfile be reconciled instead of blindly re-POSTed.
    resolved_api_url: Arc<OnceCell<String>>,
}

// The replies below keep the last value of a repeated key and skip keys the
// client does not read. A field of the wrong type still refuses the reply.
scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct SabnzbdConfigReply (exact) {
        config: Option<SabnzbdConfig> = "config",
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct SabnzbdConfig (exact) {
        misc: SabnzbdConfigMisc = "misc",
        categories: Vec<SabnzbdCategory> = "categories",
        sorters: Vec<SabnzbdSorter> = "sorters",
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct SabnzbdConfigMisc (exact) {
        complete_dir: String = "complete_dir",
        tv_categories: SabStringList = "tv_categories",
        enable_tv_sorting: bool = "enable_tv_sorting",
        movie_categories: SabStringList = "movie_categories",
        enable_movie_sorting: bool = "enable_movie_sorting",
        date_categories: SabStringList = "date_categories",
        enable_date_sorting: bool = "enable_date_sorting",
        history_retention: String = "history_retention",
        history_retention_option: String = "history_retention_option",
        history_retention_number: i64 = "history_retention_number",
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct SabnzbdCategory (exact) {
        dir: Option<String> = "dir",
        capitalized_dir: Option<String> = "Dir",
    }
}

impl SabnzbdCategory {
    /// The category's folder, sent as `dir` or `Dir`; empty when neither was.
    fn dir(&self) -> &str {
        self.dir
            .as_deref()
            .or(self.capitalized_dir.as_deref())
            .unwrap_or_default()
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct SabnzbdSorter (exact) {
        sort_cats: SabStringList = "sort_cats",
        is_active: bool = "is_active",
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct SabnzbdFullStatusReply (exact) {
        status: Option<SabnzbdFullStatus> = "status",
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct SabnzbdFullStatus (exact) {
        complete_dir: String = "completedir",
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct SabnzbdCategoriesReply (exact) {
        categories: Option<Vec<String>> = "categories",
    }
}

#[derive(Clone)]
enum SabApiAuth {
    ApiKey(String),
    Credentials { username: String, password: String },
}

// SABnzbd and NzbDav accept `name`; Decypharr requires it instead of `nzbfile`.
const SAB_ADDFILE_UPLOAD_FIELD: &str = "name";
// Safe reads may make three attempts. Ninety seconds per attempt plus the
// bounded retry backoff remains below the default 300-second feedback gate.
const SABNZBD_HTTP_REQUEST_TIMEOUT: std::time::Duration =
    scryer_outbound_http::DOWNLOAD_CLIENT_HTTP_TIMEOUT;
const SAB_SECRET_QUERY_KEYS: &[&str] = &["apikey", "api_key", "ma_password", "password"];

#[derive(Clone)]
enum SabAddfilePayload {
    File { path: PathBuf, len: u64 },
}

struct SabAddfileRequest<'a> {
    url: &'a str,
    nzb_name: &'a str,
    queue_priority: &'a str,
    upload_payload: SabAddfilePayload,
    upload_filename: &'a str,
    upload_mime: &'a str,
    cat: Option<&'a str>,
    password: Option<&'a str>,
}

/// The one category SABnzbd can be asked to filter on for this client, if any.
///
/// Sonarr — the compatibility oracle for SAB and its work-alikes — sends
/// `category=<TvCategory>` on `mode=queue` and `mode=history`, and only when
/// that single setting is non-blank. Scryer's categories are per routing scope
/// rather than per client, so a client can be responsible for several at once.
/// One request per category would undo the one-history-request-per-tick this
/// poller just gained, and filtering on a single category would blind the
/// poller to the client's other categories, so a multi-category client sends no
/// filter and reads the whole page exactly as it did before. An empty entry is
/// the scope's "a category this instance cannot name is in play" marker (a live
/// download predating the current routing), and disables the filter outright.
fn sole_feedback_category(
    scope: &scryer_application::DownloadClientFeedbackScope,
) -> Option<String> {
    let mut sole: Option<&str> = None;
    for category in &scope.categories {
        let category = category.trim();
        if category.is_empty() {
            // An unnameable category is in play on this client (a live
            // download whose grab-time category was never recorded). Filtering
            // would hide it, so the whole page is read.
            return None;
        }
        match sole {
            None => sole = Some(category),
            Some(existing) if existing.eq_ignore_ascii_case(category) => {}
            Some(_) => return None,
        }
    }
    sole.map(str::to_string)
}

impl SabnzbdDownloadClient {
    pub fn new(base_url: String, api_key: String) -> Self {
        Self::with_auth_and_staged_nzb_store(
            base_url,
            Some(api_key),
            None,
            None,
            Arc::new(NullStagedNzbStore),
            Arc::new(Semaphore::new(4)),
        )
    }

    pub fn with_auth(
        base_url: String,
        api_key: Option<String>,
        username: Option<String>,
        password: Option<String>,
    ) -> Self {
        Self::with_auth_and_staged_nzb_store(
            base_url,
            api_key,
            username,
            password,
            Arc::new(NullStagedNzbStore),
            Arc::new(Semaphore::new(4)),
        )
    }

    pub fn with_staged_nzb_store(
        base_url: String,
        api_key: String,
        staged_nzb_store: Arc<dyn StagedNzbStore>,
        staged_nzb_pipeline_limit: Arc<Semaphore>,
    ) -> Self {
        Self::with_auth_and_staged_nzb_store(
            base_url,
            Some(api_key),
            None,
            None,
            staged_nzb_store,
            staged_nzb_pipeline_limit,
        )
    }

    pub fn with_auth_and_staged_nzb_store(
        base_url: String,
        api_key: Option<String>,
        username: Option<String>,
        password: Option<String>,
        staged_nzb_store: Arc<dyn StagedNzbStore>,
        staged_nzb_pipeline_limit: Arc<Semaphore>,
    ) -> Self {
        let http_client = generic_reqwest_client();
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key: normalize_optional_auth_value(api_key),
            username: normalize_optional_auth_value(username),
            password: normalize_optional_auth_value(password),
            outbound_http: OutboundHttpClient::new(http_client.clone(), RateLimitRegistry::new()),
            staged_nzb_store,
            staged_nzb_pipeline_limit,
            resolved_api_url: Arc::new(OnceCell::new()),
        }
    }

    /// Replace the egress client, so an operator-assigned proxy carries this
    /// client's traffic. Applied after construction because every existing
    /// call site builds the default client and only the router knows whether a
    /// proxy is assigned.
    pub fn with_http_client(mut self, http_client: reqwest::Client) -> Self {
        self.outbound_http = OutboundHttpClient::new(http_client, RateLimitRegistry::new());
        self
    }

    fn sab_nzb_path(staged_nzb: &StagedNzbRef) -> PathBuf {
        staged_nzb
            .compressed_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join(format!("{}.sab.nzb.part", staged_nzb.id))
    }

    async fn build_transient_nzb_artifact(
        &self,
        staged_nzb: &StagedNzbRef,
    ) -> AppResult<(PathBuf, u64)> {
        let nzb_path = Self::sab_nzb_path(staged_nzb);
        let disk = Disk::process();
        let input = disk
            .open(&staged_nzb.compressed_path, Open::read())
            .await
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to open staged nzb {}: {}",
                    staged_nzb.compressed_path.display(),
                    error.words()
                ))
            })?;
        let mut output = disk
            .open(&nzb_path, Open::create())
            .await
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to create sabnzbd nzb file {}: {}",
                    nzb_path.display(),
                    error.words()
                ))
            })?;

        let mut decoder = ZstdDecoder::new(BufReader::new(input));
        // The file was created empty, so what was copied into it is its length.
        let nzb_len = tokio::io::copy(&mut decoder, &mut output)
            .await
            .map_err(|error| {
                AppError::Repository(format!("sabnzbd nzb decompression failed: {error}"))
            })?;
        output
            .flush()
            .await
            .map_err(|error| AppError::Repository(format!("sabnzbd nzb flush failed: {error}")))?;

        Ok((nzb_path, nzb_len))
    }

    fn api_urls(&self) -> Vec<String> {
        build_sab_api_urls(&self.base_url)
    }

    async fn api_get(&self, mode: SabMode, params: &[(&str, &str)]) -> AppResult<Value> {
        self.api_call(mode, params, self.read_policy("sabnzbd_api"))
            .await
    }

    /// A `queue` or `history` read, decoded with its slots typed.
    async fn api_listing(&self, mode: SabMode, params: &[(&str, &str)]) -> AppResult<SabListing> {
        self.api_call(mode, params, self.read_policy("sabnzbd_api"))
            .await
    }

    async fn api_get_mutation(
        &self,
        mode: SabMode,
        params: &[(&str, &str)],
        request_label: &'static str,
    ) -> AppResult<Value> {
        self.api_call(mode, params, self.mutation_policy(request_label))
            .await
    }

    /// A read whose reply decodes into `P`. The reply's status, error and
    /// shape are judged first, as for every other call, so a refusal is
    /// reported as one and not as an unreadable payload.
    async fn api_payload<P: serde::de::DeserializeOwned>(
        &self,
        mode: SabMode,
        params: &[(&str, &str)],
        unreadable: &'static str,
    ) -> AppResult<P> {
        let (_, body) = self
            .api_call_with_body::<SabListing>(mode, params, self.read_policy("sabnzbd_api"))
            .await?;
        scryer_codec::json::from_str(&body)
            .map_err(|error| AppError::Repository(format!("{unreadable}: {error}")))
    }

    async fn api_call<R: SabReply>(
        &self,
        mode: SabMode,
        params: &[(&str, &str)],
        policy: RequestPolicy,
    ) -> AppResult<R> {
        self.api_call_with_body(mode, params, policy)
            .await
            .map(|(reply, _)| reply)
    }

    /// The judged reply and the text it was read from.
    async fn api_call_with_body<R: SabReply>(
        &self,
        mode: SabMode,
        params: &[(&str, &str)],
        policy: RequestPolicy,
    ) -> AppResult<(R, String)> {
        let urls = self.api_urls();
        let mut form_or_query = vec![
            ("output".to_string(), "json".to_string()),
            ("mode".to_string(), mode.wire().to_string()),
        ];
        form_or_query.extend(
            params
                .iter()
                .map(|(key, value)| ((*key).to_string(), (*value).to_string())),
        );

        let auth = self.api_auth()?;
        let mut last_retryable_error = None;
        for (index, url) in urls.iter().enumerate() {
            let response = match &auth {
                SabApiAuth::ApiKey(api_key) => {
                    let mut form_or_query = form_or_query.clone();
                    form_or_query.push(("apikey".to_string(), api_key.clone()));
                    self.outbound_http
                        .send(policy.clone(), || {
                            self.outbound_http
                                .client()
                                .get(url)
                                .query(&form_or_query)
                                .timeout(SABNZBD_HTTP_REQUEST_TIMEOUT)
                        })
                        .await
                }
                SabApiAuth::Credentials { username, password } => {
                    let mut form_or_query = form_or_query.clone();
                    form_or_query.push(("ma_username".to_string(), username.clone()));
                    form_or_query.push(("ma_password".to_string(), password.clone()));
                    let encoded_form = url::form_urlencoded::Serializer::new(String::new())
                        .extend_pairs(
                            form_or_query
                                .iter()
                                .map(|(key, value)| (key.as_str(), value.as_str())),
                        )
                        .finish();
                    self.outbound_http
                        .send(policy.clone(), || {
                            self.outbound_http
                                .client()
                                .post(url)
                                .header("Content-Type", "application/x-www-form-urlencoded")
                                .body(encoded_form.clone())
                                .timeout(SABNZBD_HTTP_REQUEST_TIMEOUT)
                        })
                        .await
                }
            }
            .map_err(|error| map_sabnzbd_outbound_error("sabnzbd api call", error))?;

            let status = response.status();
            let body = read_sab_reply(response, sab_reply_limit(mode))
                .await
                .map_err(|err| {
                    sab_transport_failure(&format!("sabnzbd response read failed: {err}"))
                })?;

            match evaluate_sab_api_response::<R>("sabnzbd api", mode, status, &body) {
                SabApiResponseEvaluation::Success(json) => {
                    // Remember which API path this backend answers on so the
                    // addfile mutation can be pinned to it (set-if-empty).
                    let _ = self.resolved_api_url.set(url.clone());
                    return Ok((json, body));
                }
                SabApiResponseEvaluation::Retry(error) if index + 1 < urls.len() => {
                    debug!(
                        request_mode = mode.wire(),
                        url,
                        error = %error,
                        "retrying sab-compatible endpoint with alternate api path"
                    );
                    last_retryable_error = Some(error);
                }
                SabApiResponseEvaluation::Retry(error)
                | SabApiResponseEvaluation::Failure(error) => {
                    return Err(error);
                }
            }
        }
        Err(last_retryable_error.unwrap_or_else(|| {
            AppError::Repository("sabnzbd api call did not return a usable response".to_string())
        }))
    }

    /// The queue page, optionally narrowed to one SABnzbd category.
    ///
    /// `category` is the Sonarr-compatible `mode=queue&category=<cat>` filter.
    /// A real SABnzbd answers with just that category's slots; a SAB-compatible
    /// backend that does not know the parameter returns the ordinary full page,
    /// which is exactly what this client read before. Either way the rows are
    /// filtered again upstream, so the parameter is bandwidth, never contract.
    async fn queue_items(&self, category: Option<&str>) -> AppResult<Vec<DownloadQueueItem>> {
        let mut params = Vec::new();
        if let Some(category) = category {
            params.push(("category", category));
        }
        let mut listing = self.api_listing(SabMode::Queue, &params).await?;

        let paused = listing.queue_paused().unwrap_or(false);
        let total = lenient_i64(listing.queue_total());
        let slots = listing
            .take_slots(SabMode::Queue)
            .ok_or_else(|| AppError::Repository("invalid SABnzbd queue response".into()))?;
        // A filtered read legitimately returns fewer slots than the queue
        // holds, and a backend that reports the unfiltered total alongside a
        // filtered page would otherwise look truncated, so the shortfall check
        // only applies to the unfiltered read.
        let shortfall_is_truncation =
            category.is_none() && total.is_some_and(|total| total > slots.len() as i64);
        if slots
            .iter()
            .any(|slot| slot.nzo_id().is_none_or(str::is_empty))
            || shortfall_is_truncation
        {
            return Err(AppError::Repository(
                "incomplete SABnzbd queue response".into(),
            ));
        }

        Ok(slots
            .iter()
            .filter_map(|slot| queue_item_from_sab_slot(slot, paused))
            .collect())
    }
    /// The recent-history projection, optionally narrowed to one category.
    async fn history_items(&self, category: Option<&str>) -> AppResult<Vec<DownloadQueueItem>> {
        let slots = self.history_slots_page_in_category(0, 50, category).await?;
        let cutoff_ts = Utc::now().timestamp() - (7 * 24 * 60 * 60);

        Ok(slots
            .iter()
            .filter(|slot| {
                slot.as_slot()
                    .and_then(|slot| lenient_i64(slot.completed.as_ref()))
                    .is_none_or(|completed| completed >= cutoff_ts)
            })
            .filter_map(history_queue_item_from_sab_slot)
            .collect())
    }

    async fn history_slots_page(
        &self,
        start: usize,
        limit: usize,
    ) -> AppResult<Vec<SabSlotElement>> {
        self.history_slots_page_in_category(start, limit, None)
            .await
    }

    /// A history page, optionally narrowed to one SABnzbd category.
    ///
    /// Same contract as the queue read: `category` is Sonarr's
    /// `mode=history&category=<cat>` filter, an optimization a backend is free
    /// to ignore, and the rows are filtered again upstream regardless.
    async fn history_slots_page_in_category(
        &self,
        start: usize,
        limit: usize,
        category: Option<&str>,
    ) -> AppResult<Vec<SabSlotElement>> {
        let start_param = start.to_string();
        let limit_param = limit.to_string();
        let mut params = vec![
            ("start", start_param.as_str()),
            ("limit", limit_param.as_str()),
        ];
        if let Some(category) = category {
            params.push(("category", category));
        }
        let listing = self.api_listing(SabMode::History, &params).await?;

        Self::history_slots_from_response(listing)
    }

    fn history_slots_from_response(mut listing: SabListing) -> AppResult<Vec<SabSlotElement>> {
        let slots = listing
            .take_slots(SabMode::History)
            .ok_or_else(|| AppError::Repository("invalid SABnzbd history response".into()))?;
        if slots
            .iter()
            .any(|slot| slot.nzo_id().is_none_or(str::is_empty))
        {
            return Err(AppError::Repository(
                "SABnzbd history contains an invalid job identity".into(),
            ));
        }
        let mut seen = std::collections::HashSet::new();
        if slots.iter().any(|slot| !seen.insert(slot.nzo_id())) {
            return Err(AppError::Repository(
                "duplicate nzo_id in SABnzbd history response".into(),
            ));
        }
        Ok(slots)
    }

    async fn completed_downloads_page(&self, limit: usize) -> AppResult<Vec<CompletedDownload>> {
        self.completed_downloads_page_in_category(limit, None).await
    }

    async fn completed_downloads_page_in_category(
        &self,
        limit: usize,
        category: Option<&str>,
    ) -> AppResult<Vec<CompletedDownload>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let slots = self
            .history_slots_page_in_category(0, limit, category)
            .await?;
        Ok(completed_downloads_from_sab_slots(
            &slots,
            Some(Utc::now().timestamp() - (7 * 24 * 60 * 60)),
        ))
    }

    /// Look up one completed download by its SABnzbd job id.
    ///
    /// Tries SABnzbd's server-side `nzo_ids` history filter first: real SAB
    /// answers with just that row, which replaces what used to be an unbounded
    /// 50-at-a-time scan of the entire history for an id the server was willing
    /// to select. This runs once per stuck item per poll tick, so the scan cost
    /// grew with both retained history and the number of stranded downloads.
    ///
    /// The filter is an OPTIMIZATION, never a contract. SAB-compatible backends
    /// (altmount, nzbdav, older SAB) may ignore an unrecognized query parameter
    /// and return an ordinary unfiltered page — Sonarr, the de-facto
    /// compatibility oracle here, only ever sends start/limit/category. So the
    /// id is re-verified on the response and a miss falls back to the full
    /// paged scan; a backend without the filter behaves exactly as it did
    /// before, one cheap request later.
    async fn completed_download_for_source(
        &self,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        const HISTORY_PAGE_SIZE: usize = 50;

        let targeted = self
            .api_listing(
                SabMode::History,
                &[
                    ("nzo_ids", download_client_item_id),
                    ("start", "0"),
                    ("limit", "1"),
                ],
            )
            .await
            .ok()
            .map(|mut listing| listing.take_slots(SabMode::History).unwrap_or_default())
            .and_then(|slots| {
                completed_downloads_from_sab_slots(&slots, None)
                    .into_iter()
                    .find(|download| download.download_client_item_id == download_client_item_id)
            });
        if targeted.is_some() {
            return Ok(targeted);
        }

        let mut start = 0;
        let mut seen_ids = std::collections::HashSet::new();
        loop {
            let slots = self.history_slots_page(start, HISTORY_PAGE_SIZE).await?;
            if let Some(download) = completed_downloads_from_sab_slots(&slots, None)
                .into_iter()
                .find(|download| download.download_client_item_id == download_client_item_id)
            {
                return Ok(Some(download));
            }
            // Compatible services can cap pages below the requested size.
            // A short page is not the end; an empty page is.
            if slots.is_empty() {
                return Ok(None);
            }
            let mut progressed = false;
            for id in slots.iter().filter_map(SabSlotElement::nzo_id) {
                progressed |= seen_ids.insert(id.to_string());
            }
            if !progressed {
                return Err(AppError::Repository(
                    "SABnzbd history pagination made no progress; completed payload lookup is unresolved"
                        .to_string(),
                ));
            }
            start = start.checked_add(slots.len()).ok_or_else(|| {
                AppError::Repository("SABnzbd history offset overflow".to_string())
            })?;
        }
    }

    async fn get_config(&self) -> AppResult<SabnzbdConfig> {
        self.api_payload::<SabnzbdConfigReply>(
            SabMode::GetConfig,
            &[],
            "sabnzbd config response parse failed",
        )
        .await?
        .config
        .ok_or_else(|| {
            AppError::Repository("sabnzbd config response is missing its config".to_string())
        })
    }

    async fn get_full_status(&self) -> AppResult<SabnzbdFullStatus> {
        self.api_payload::<SabnzbdFullStatusReply>(
            SabMode::FullStatus,
            &[("skip_dashboard", "1")],
            "sabnzbd fullstatus response parse failed",
        )
        .await?
        .status
        .ok_or_else(|| {
            AppError::Repository("sabnzbd fullstatus response is missing its status".to_string())
        })
    }

    fn api_auth(&self) -> AppResult<SabApiAuth> {
        if let Some(api_key) = self.api_key.as_ref() {
            return Ok(SabApiAuth::ApiKey(api_key.clone()));
        }

        match (self.username.as_ref(), self.password.as_ref()) {
            (Some(username), Some(password)) => Ok(SabApiAuth::Credentials {
                username: username.clone(),
                password: password.clone(),
            }),
            _ => Err(AppError::validation_refused(
                crate::error_reasons::DownloadClientReason::SabnzbdCredentialsRequired,
                "sabnzbd requires an API key or username/password".to_string(),
            )),
        }
    }

    fn api_auth_strategy_label(&self) -> &'static str {
        if self.api_key.is_some() {
            "api_key"
        } else if self.username.is_some() && self.password.is_some() {
            "credentials"
        } else {
            "missing"
        }
    }

    async fn post_addfile_request(
        &self,
        request: SabAddfileRequest<'_>,
    ) -> AppResult<(reqwest::StatusCode, String)> {
        let auth = self.api_auth()?;
        let upload_payload = request.upload_payload.clone();
        let upload_filename = request.upload_filename.to_string();
        let url = request.url.to_string();
        let nzb_name = request.nzb_name.to_string();
        let queue_priority = request.queue_priority.to_string();
        let upload_mime = request.upload_mime.to_string();
        let cat = request.cat.map(str::to_string);
        let password = request.password.map(str::to_string);
        let auth_strategy = self.api_auth_strategy_label();

        debug!(
            request_mode = "addfile",
            auth_strategy,
            has_category = cat.is_some(),
            has_password = password.is_some(),
            "building sabnzbd enqueue request"
        );

        let response = self
            .outbound_http
            .send_async(self.mutation_policy("sabnzbd_addfile"), move || {
                let auth = auth.clone();
                let url = url.clone();
                let nzb_name = nzb_name.clone();
                let queue_priority = queue_priority.clone();
                let upload_payload = upload_payload.clone();
                let upload_filename = upload_filename.clone();
                let upload_mime = upload_mime.clone();
                let cat = cat.clone();
                let password = password.clone();
                async move {
                    let nzb_part = match upload_payload {
                        SabAddfilePayload::File { path, len } => {
                            let upload_file = Disk::process()
                                .open(&path, Open::read())
                                .await
                                .map_err(|error| {
                                    AppError::Repository(format!(
                                        "failed to reopen sabnzbd upload file {}: {}",
                                        path.display(),
                                        error.words()
                                    ))
                                })?;
                            multipart::Part::stream_with_length(
                                reqwest::Body::wrap_stream(ReaderStream::new(upload_file)),
                                len,
                            )
                        }
                    }
                    .file_name(upload_filename)
                    .mime_str(&upload_mime)
                    .map_err(|err| {
                        AppError::Repository(format!("sabnzbd multipart build failed: {err}"))
                    })?;

                    let query_params = sab_addfile_query_params(
                        &auth,
                        &nzb_name,
                        &queue_priority,
                        cat.as_deref(),
                        password.as_deref(),
                    );
                    let form = multipart::Form::new().part(SAB_ADDFILE_UPLOAD_FIELD, nzb_part);
                    let request_builder =
                        self.outbound_http.client().post(&url).query(&query_params);

                    Ok::<_, AppError>(
                        request_builder
                            .multipart(form)
                            .timeout(SABNZBD_HTTP_REQUEST_TIMEOUT),
                    )
                }
            })
            .await
            .map_err(|error| map_sabnzbd_addfile_send_error("sabnzbd addfile call", error))?;

        let status = response.status();
        let body = read_sab_reply(response, SABNZBD_MAX_REPLY_BYTES)
            .await
            .map_err(|err| {
                // The request was fully sent; a reply that cannot be read, or
                // one too large to be an add reply, means we cannot tell
                // whether SABnzbd enqueued the job.
                AppError::DownloadSubmitAmbiguous(format!(
                    "sabnzbd addfile response body was lost after the upload was sent: {}",
                    redact_sab_secret_values(&err)
                ))
            })?;

        Ok((status, body))
    }

    fn derive_sorting_mode(config: &SabnzbdConfig) -> Option<String> {
        if config
            .sorters
            .iter()
            .any(|sorter| sorter.is_active && !sorter.sort_cats.0.is_empty())
            || (config.misc.enable_tv_sorting && !config.misc.tv_categories.0.is_empty())
        {
            return Some("TV".to_string());
        }

        if config.misc.enable_movie_sorting && !config.misc.movie_categories.0.is_empty() {
            return Some("Movie".to_string());
        }

        if config.misc.enable_date_sorting && !config.misc.date_categories.0.is_empty() {
            return Some("Date".to_string());
        }

        None
    }

    fn removes_completed_downloads(config: &SabnzbdConfig) -> bool {
        match config.misc.history_retention_option.as_str() {
            "all" => false,
            "number-archive" | "number-delete" | "all-archive" | "all-delete" => true,
            "days-archive" | "days-delete" => config.misc.history_retention_number < 14,
            _ => {
                let retention = config.misc.history_retention.trim();
                if retention.is_empty() {
                    return false;
                }

                if let Some(days) = retention.strip_suffix('d') {
                    return days.parse::<i64>().unwrap_or(i64::MAX) < 14;
                }

                retention != "0"
            }
        }
    }

    fn output_roots_from_config(
        &self,
        config: &SabnzbdConfig,
        full_status: Option<&SabnzbdFullStatus>,
    ) -> Vec<String> {
        let complete_dir = resolved_complete_dir(&config.misc.complete_dir, full_status);
        let mut roots = Vec::new();

        if !complete_dir.is_empty() {
            roots.push(complete_dir.clone());
        }

        for category in &config.categories {
            let path = category_output_root(&complete_dir, category.dir());
            if !path.is_empty() {
                roots.push(path);
            }
        }

        dedupe_strings(roots)
    }

    pub async fn test_connection(&self) -> AppResult<String> {
        let json = self
            .api_call::<Value>(
                SabMode::Version,
                &[],
                self.read_policy("sabnzbd_test_connection"),
            )
            .await?;

        let version = json
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("sabnzbd")
            .to_string();

        // Check version >= 3.0.0
        let mut warnings = Vec::new();
        let version_parts: Vec<u32> = version.split('.').filter_map(|p| p.parse().ok()).collect();
        if version_parts.len() >= 2 && version_parts[0] < 3 {
            warnings.push(format!(
                "SABnzbd {version} is outdated; version 3.0.0+ is recommended"
            ));
        }

        // Validate the configured auth mode by making an authenticated request.
        self.api_get(SabMode::Queue, &[("limit", "0")])
            .await
            .map_err(map_sabnzbd_auth_validation_error)?;

        if warnings.is_empty() {
            Ok(version)
        } else {
            Ok(format!("{version} ({})", warnings.join("; ")))
        }
    }
}

#[async_trait]
impl DownloadClient for SabnzbdDownloadClient {
    async fn discover_categories(&self, _client_id: &str) -> AppResult<Option<Vec<String>>> {
        let names = self
            .api_payload::<SabnzbdCategoriesReply>(
                SabMode::GetCats,
                &[],
                "invalid SABnzbd categories",
            )
            .await?
            .categories
            .ok_or_else(|| {
                AppError::Repository("SABnzbd category response is missing categories".into())
            })?;
        Ok(Some(names))
    }

    async fn observe_download(
        &self,
        locator: &scryer_application::ClientJobLocator,
        offset: usize,
    ) -> AppResult<scryer_application::DownloadClientObservation> {
        use scryer_application::DownloadClientObservation;
        if let Some(item) = self
            .list_queue()
            .await?
            .into_iter()
            .find(|item| item.download_client_item_id == locator.item_id)
        {
            return Ok(DownloadClientObservation::Present(Box::new(item)));
        }
        // Real SAB can resolve one retained job regardless of history size.
        // A compatible backend that ignores the filter returns an ordinary
        // nonempty page; a different row must never establish absence.
        match self
            .api_listing(
                SabMode::History,
                &[
                    ("nzo_ids", locator.item_id.as_str()),
                    ("start", "0"),
                    ("limit", "1"),
                ],
            )
            .await
        {
            Ok(listing) => {
                let slots = Self::history_slots_from_response(listing)?;
                if slots.is_empty() {
                    return Ok(DownloadClientObservation::Absent);
                }
                if let Some(slot) = slots
                    .iter()
                    .find(|slot| slot.nzo_id() == Some(locator.item_id.as_str()))
                {
                    return Ok(match history_queue_item_from_sab_slot(slot) {
                        Some(item) => DownloadClientObservation::Present(Box::new(item)),
                        None => DownloadClientObservation::Unknown {
                            reason: "SABnzbd job is present but its state could not be read".into(),
                            next_history_offset: offset,
                        },
                    });
                }
            }
            Err(error) => {
                debug!(error = %error, "SABnzbd exact history lookup unavailable; trying bounded pages");
            }
        }
        let mut start = offset;
        for _ in 0..4 {
            let slots = self.history_slots_page(start, 100).await?;
            let count = slots.len();
            if slots
                .iter()
                .any(|slot| slot.nzo_id() == Some(locator.item_id.as_str()))
            {
                if let Some(item) = slots
                    .iter()
                    .filter_map(history_queue_item_from_sab_slot)
                    .find(|item| item.download_client_item_id == locator.item_id)
                {
                    return Ok(DownloadClientObservation::Present(Box::new(item)));
                }
                return Ok(DownloadClientObservation::Unknown {
                    reason: "SABnzbd job is present but its state could not be read".into(),
                    next_history_offset: start,
                });
            }
            // Compatible backends may cap a page below the requested limit.
            // Advance by the actual count; only an empty page ends this scan.
            if count == 0 {
                return Ok(DownloadClientObservation::Absent);
            }
            start = start.saturating_add(count);
        }
        Ok(DownloadClientObservation::Unknown {
            reason: "job absent from this SAB history page; retaining its durable claim".into(),
            next_history_offset: start,
        })
    }

    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        let title = &request.title;
        let source_title = request.source_title_without_password();
        let nzb_name = source_title
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .unwrap_or(title.name.as_str());

        let staged = resolve_staged_nzb_for_request(
            &self.staged_nzb_store,
            &self.staged_nzb_pipeline_limit,
            request,
        )
        .await?;
        let mut transient_nzb_path: Option<PathBuf> = None;

        let result: AppResult<DownloadGrabResult> = async {
            let cat = request
                .category
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string);
            let password = request.password_candidates().first().map(str::to_string);
            let nzb_name_owned = nzb_name.to_string();
            let queue_priority = SabPriority::from_wire(request.queue_priority.as_deref())
                .value()
                .to_string();
            let (nzb_path, nzb_len) = self
                .build_transient_nzb_artifact(&staged.staged_nzb)
                .await?;
            self.staged_nzb_store.mark_artifact_active(&nzb_path)?;
            transient_nzb_path = Some(nzb_path.clone());

            let plain_nzb_filename = if nzb_name.to_ascii_lowercase().ends_with(".nzb") {
                nzb_name.to_string()
            } else {
                format!("{nzb_name}.nzb")
            };

            // Discover (or reuse) the single API path this backend serves and
            // POST the addfile there ONLY. Probing is an idempotent GET, so it
            // is safe to try both candidate paths; the mutation is not, so it
            // never falls through — a landed-but-lost response is reconciled
            // instead of blindly re-POSTed to the alternate path.
            let addfile_url = self.resolve_addfile_url().await?;

            let (status, body) = match self
                .post_addfile_request(SabAddfileRequest {
                    url: &addfile_url,
                    nzb_name: &nzb_name_owned,
                    queue_priority: &queue_priority,
                    upload_payload: SabAddfilePayload::File {
                        path: nzb_path.clone(),
                        len: nzb_len,
                    },
                    upload_filename: &plain_nzb_filename,
                    upload_mime: "application/x-nzb",
                    cat: cat.as_deref(),
                    password: password.as_deref(),
                })
                .await
            {
                Ok(response) => response,
                Err(error) => {
                    debug!(
                        request_mode = "addfile",
                        auth_strategy = self.api_auth_strategy_label(),
                        title = title.name.as_str(),
                        error = %error,
                        "sabnzbd enqueue request failed before a usable response"
                    );
                    // An ambiguous transport failure may already have enqueued
                    // the job — reconcile before giving up. A connect/build
                    // failure (Unavailable) or a rate-limit refusal
                    // (TemporaryUnavailable) never reached SAB and is safe to
                    // defer as-is.
                    if error.is_download_submit_ambiguous() {
                        return self
                            .reconcile_ambiguous_sab_addfile(&nzb_name_owned, error)
                            .await;
                    }
                    return Err(error);
                }
            };

            match evaluate_sab_addfile_response(status, &body) {
                SabAddfileOutcome::Accepted(nzo_id) => {
                    debug!(
                        nzo_id = nzo_id.as_str(),
                        title = title.name.as_str(),
                        nzb_name = nzb_name,
                        "sabnzbd addfile succeeded"
                    );
                    Ok(DownloadGrabResult {
                        download_id: None,
                        job_id: nzo_id,
                        client_id: None,
                        client_type: "sabnzbd".to_string(),
                        info_hash: None,
                        seed_goals: None,
                        grabbed_file_names: Vec::new(),
                    })
                }
                SabAddfileOutcome::Rejected(detail) => {
                    debug!(
                        title = title.name.as_str(),
                        nzb_name = nzb_name,
                        detail = detail.as_str(),
                        "sabnzbd rejected the enqueue request"
                    );
                    Err(AppError::DownloadSubmitRejected(detail))
                }
                SabAddfileOutcome::Auth(detail) => {
                    Err(AppError::download_submit_unavailable(detail))
                }
                SabAddfileOutcome::Ambiguous(error) => {
                    self.reconcile_ambiguous_sab_addfile(&nzb_name_owned, error)
                        .await
                }
            }
        }
        .await;

        if let Some(nzb_path) = transient_nzb_path {
            if let Err(error) = self.staged_nzb_store.mark_artifact_inactive(&nzb_path) {
                warn!(
                    path = %nzb_path.display(),
                    error = %error,
                    "failed to mark transient sabnzbd nzb artifact inactive"
                );
            }
            if let Err(error) = Disk::process().remove(&nzb_path, Remove::File).await {
                warn!(
                    path = %nzb_path.display(),
                    error = %error,
                    "failed to delete transient sabnzbd nzb artifact"
                );
            }
        }

        if staged.self_staged
            && let Err(error) = self
                .staged_nzb_store
                .delete_staged_nzb(&staged.staged_nzb)
                .await
        {
            warn!(
                staged_nzb_id = staged.staged_nzb.id.as_str(),
                error = %error,
                "failed to delete self-staged sabnzbd nzb artifact"
            );
        }

        result
    }

    async fn test_connection(&self) -> AppResult<String> {
        SabnzbdDownloadClient::test_connection(self).await
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        self.queue_items(None).await
    }

    async fn list_queue_with_feedback_scope(
        &self,
        scope: &scryer_application::DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.queue_items(sole_feedback_category(scope).as_deref())
            .await
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        self.history_items(None).await
    }

    async fn list_history_with_feedback_scope(
        &self,
        scope: &scryer_application::DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.history_items(sole_feedback_category(scope).as_deref())
            .await
    }

    async fn list_history_page_with_feedback_scope(
        &self,
        offset: usize,
        limit: usize,
        scope: &scryer_application::DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let slots = self
            .history_slots_page_in_category(offset, limit, sole_feedback_category(scope).as_deref())
            .await?;
        Ok(slots
            .iter()
            .filter_map(history_queue_item_from_sab_slot)
            .collect())
    }

    async fn list_history_page(
        &self,
        offset: usize,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let slots = self.history_slots_page(offset, limit).await?;
        Ok(slots
            .iter()
            .filter_map(history_queue_item_from_sab_slot)
            .collect())
    }

    /// One `mode=history` page serving both projections.
    ///
    /// The poller used to read history twice a tick: once for the queue view
    /// and once for the recent-completed lookup. Both are built from the same
    /// slots, so this hands back the pair and the second request disappears.
    async fn list_recent_activity_with_completed_with_feedback_scope(
        &self,
        limit: usize,
        scope: &scryer_application::DownloadClientFeedbackScope,
    ) -> AppResult<(Vec<DownloadQueueItem>, Option<Vec<CompletedDownload>>)> {
        if limit == 0 {
            return Ok((Vec::new(), Some(Vec::new())));
        }
        let slots = self
            .history_slots_page_in_category(0, limit, sole_feedback_category(scope).as_deref())
            .await?;
        let items = slots
            .iter()
            .filter_map(history_queue_item_from_sab_slot)
            .collect();
        let completed = completed_downloads_from_sab_slots(
            &slots,
            Some(Utc::now().timestamp() - (7 * 24 * 60 * 60)),
        );
        Ok((items, Some(completed)))
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        self.completed_downloads_page(SABNZBD_HISTORY_PAGE_SIZE)
            .await
    }

    async fn list_completed_downloads_with_feedback_scope(
        &self,
        scope: &scryer_application::DownloadClientFeedbackScope,
    ) -> AppResult<Vec<CompletedDownload>> {
        self.completed_downloads_page_in_category(
            SABNZBD_HISTORY_PAGE_SIZE,
            sole_feedback_category(scope).as_deref(),
        )
        .await
    }

    async fn list_recent_completed_downloads_with_feedback_scope(
        &self,
        limit: usize,
        scope: &scryer_application::DownloadClientFeedbackScope,
    ) -> AppResult<Vec<CompletedDownload>> {
        self.completed_downloads_page_in_category(limit, sole_feedback_category(scope).as_deref())
            .await
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<CompletedDownload>> {
        self.completed_downloads_page(limit).await
    }

    async fn get_completed_download_for_source(
        &self,
        _client_id: &str,
        _client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        let download_client_item_id = download_client_item_id.trim();
        if download_client_item_id.is_empty() {
            return Ok(None);
        }
        self.completed_download_for_source(download_client_item_id)
            .await
    }

    fn reads_client_status(&self) -> bool {
        true
    }

    async fn get_client_status(&self) -> AppResult<DownloadClientStatus> {
        let config = self.get_config().await?;
        let full_status = self.get_full_status().await.ok();

        Ok(DownloadClientStatus {
            version: None,
            is_localhost: is_localhost_base_url(&self.base_url),
            remote_output_roots: self.output_roots_from_config(&config, full_status.as_ref()),
            removes_completed_downloads: Some(Self::removes_completed_downloads(&config)),
            sorting_mode: Self::derive_sorting_mode(&config),
            warnings: Vec::new(),
        })
    }

    async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
        self.api_get_mutation(
            SabMode::Queue,
            &[("name", "pause"), ("value", id)],
            "sabnzbd_pause_queue_item",
        )
        .await?;
        Ok(())
    }

    async fn resume_queue_item(&self, id: &str) -> AppResult<()> {
        self.api_get_mutation(
            SabMode::Queue,
            &[("name", "resume"), ("value", id)],
            "sabnzbd_resume_queue_item",
        )
        .await?;
        Ok(())
    }

    async fn retry_failed_job(
        &self,
        id: &str,
        password: &str,
    ) -> AppResult<scryer_application::DownloadClientRetryOutcome> {
        use scryer_application::DownloadClientRetryOutcome as Outcome;
        if password.is_empty() || id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::DownloadClientReason::PasswordRetryInputRequired,
                "job ID and replacement password are required",
            ));
        }
        let url = self.resolve_addfile_url().await?;
        let mut fields = vec![
            ("output", "json".to_string()),
            ("mode", SabMode::Retry.wire().to_string()),
            ("value", id.to_string()),
            ("password", password.to_string()),
        ];
        match self.api_auth()? {
            SabApiAuth::ApiKey(key) => fields.push(("apikey", key)),
            SabApiAuth::Credentials { username, password } => {
                fields.push(("ma_username", username));
                fields.push(("ma_password", password));
            }
        }
        // Secrets stay in the POST body. Dispatch once to one resolved endpoint.
        let body = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields.iter().map(|(name, value)| (*name, value.as_str())))
            .finish();
        let response = match self
            .outbound_http
            .send(self.mutation_policy("sabnzbd_retry"), || {
                self.outbound_http
                    .client()
                    .post(&url)
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .body(body.clone())
                    .timeout(SABNZBD_HTTP_REQUEST_TIMEOUT)
            })
            .await
        {
            Ok(response) => response,
            Err(_) => return Ok(Outcome::Uncertain),
        };
        if !response.status().is_success() {
            return Ok(Outcome::Uncertain);
        }
        let Ok(body) =
            scryer_outbound_http::read_body_bounded(response, SABNZBD_MAX_REPLY_BYTES).await
        else {
            return Ok(Outcome::Uncertain);
        };
        Ok(sab_retry_outcome(&body))
    }

    /// A history delete includes `del_files=1` only when `remove_data` is
    /// requested, alongside nzbdav's non-standard `del_completed_files=1`
    /// (see `send_delete`). Queue deletes always send `del_files`, as `1` when
    /// `remove_data` is requested and `0` otherwise.
    ///
    /// `is_history` is only a hint: the caller derives it from the last polled
    /// state, and SAB moves a job into history the moment post-processing
    /// starts. A queue delete for an id that only lives in history answers
    /// `{"status": false, "nzo_ids": []}` — nothing removed, no error text
    /// (`sabnzbd/api.py::_api_queue_delete`) — and a history delete answers a
    /// bare `{"status": true}` whether or not the id existed
    /// (`_api_history_delete`). So a wrong hint in either direction has to
    /// fall through to the other mode or the row silently comes back on the
    /// next poll.
    async fn delete_queue_item(
        &self,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        let response = self.send_delete(id, is_history, remove_data).await?;

        match sab_delete_removed_hinted_id(&response, id) {
            // The backend reported which ids it removed and ours was there.
            Some(true) => Ok(()),
            // The backend reported its removals and ours was not among them,
            // so the item lives in the other list.
            Some(false) => {
                debug!(
                    nzo_id = id,
                    hinted_history = is_history,
                    "sabnzbd delete removed nothing; retrying in the other mode"
                );
                self.send_delete(id, !is_history, remove_data).await?;
                Ok(())
            }
            // No `nzo_ids` at all: real SAB history deletes never report them,
            // and SAB-compatible backends (altmount, nzbdav, decypharr) report
            // them for neither mode. Probe instead of guessing.
            None => match self.queue_contains_nzo_id(id).await {
                // `in_queue == is_history` is the contradiction: still queued
                // after a history-hinted delete, or already gone from the
                // queue after a queue-hinted delete that reported nothing.
                Ok(in_queue) if in_queue == is_history => {
                    debug!(
                        nzo_id = id,
                        hinted_history = is_history,
                        in_queue,
                        "sabnzbd queue probe contradicts the delete hint; retrying in the other mode"
                    );
                    // A positive queue observation proves the job remains.
                    // Only an absent job permits a best-effort fallback for
                    // compatible backends that reject already removed IDs.
                    let fallback = self
                        .send_delete(id, !is_history, remove_data)
                        .await
                        .and_then(|response| {
                            if in_queue
                                && sab_delete_removed_hinted_id(&response, id) == Some(false)
                            {
                                Err(AppError::Repository(
                                    "SABnzbd did not remove the observed queue job".into(),
                                ))
                            } else {
                                Ok(())
                            }
                        });
                    if let Err(error) = fallback {
                        if in_queue {
                            return Err(error);
                        }
                        debug!(
                            nzo_id = id,
                            hinted_history = is_history,
                            error = %error,
                            "sabnzbd fallback delete after queue probe failed; keeping the hinted delete"
                        );
                    }
                    Ok(())
                }
                Ok(_) => Ok(()),
                Err(error) => {
                    // The hinted delete already went through; a probe that
                    // cannot run is no reason to fail the removal.
                    debug!(
                        nzo_id = id,
                        hinted_history = is_history,
                        error = %error,
                        "sabnzbd queue probe failed; keeping the hinted delete"
                    );
                    Ok(())
                }
            },
        }
    }
}

impl SabnzbdDownloadClient {
    /// Issue one delete in the requested mode and hand back the raw response so
    /// the caller can tell whether anything was actually removed.
    async fn send_delete(&self, id: &str, is_history: bool, remove_data: bool) -> AppResult<Value> {
        if is_history {
            // Only an exact job mapped to Failed authorizes permanent history removal.
            // Unknown states and compatible APIs retain the archive default.
            let failed = self
                .api_listing(
                    SabMode::History,
                    &[("nzo_ids", id), ("start", "0"), ("limit", "1")],
                )
                .await
                .ok()
                .and_then(|listing| Self::history_slots_from_response(listing).ok())
                .is_some_and(|slots| {
                    slots.iter().any(|slot| {
                        slot.nzo_id() == Some(id)
                            && slot.as_slot().is_some_and(|slot| {
                                sabnzbd_history_state(
                                    SabSlot::text(&slot.status).unwrap_or(""),
                                    SabSlot::text(&slot.fail_message),
                                )
                                .is_some_and(|(state, _)| state == DownloadQueueState::Failed)
                            })
                    })
                });
            let mut params = vec![
                ("name", "delete"),
                ("value", id),
                ("archive", if failed { "0" } else { "1" }),
            ];
            if remove_data {
                params.push(("del_files", "1"));
                // nzbdav ignores `del_files` on history deletes and only drops
                // a completed job's mounted files for its own
                // `del_completed_files` flag
                // (backend/Api/SabControllers/RemoveFromHistory). Real SAB
                // reads just `del_files` (`api.py::_api_history_delete`) and
                // altmount/decypharr read neither, so the extra param is inert
                // everywhere else.
                params.push(("del_completed_files", "1"));
            }
            self.api_get_mutation(SabMode::History, &params, "sabnzbd_delete_history_item")
                .await
        } else {
            self.api_get_mutation(
                SabMode::Queue,
                &[
                    ("name", "delete"),
                    ("value", id),
                    ("del_files", if remove_data { "1" } else { "0" }),
                ],
                "sabnzbd_delete_queue_item",
            )
            .await
        }
    }

    /// Whether `id` is still in the active queue.
    ///
    /// Reads the same `mode=queue` listing `list_queue` uses and matches
    /// client-side. Asking SAB to filter by `nzo_ids` would be cheaper but
    /// SAB-compatible backends ignore unknown filters and answer with the whole
    /// queue, which a server-side check would read as a match for anything.
    async fn queue_contains_nzo_id(&self, id: &str) -> AppResult<bool> {
        let mut listing = self.api_listing(SabMode::Queue, &[]).await?;
        Ok(listing
            .take_slots(SabMode::Queue)
            .is_some_and(|slots| slots.iter().any(|slot| slot.nzo_id() == Some(id))))
    }

    fn read_policy(&self, request_label: &'static str) -> RequestPolicy {
        RequestPolicy::safe_read(format!("sabnzbd:{}", self.base_url), request_label)
            .with_max_retries(2)
            .with_backoff(
                std::time::Duration::from_secs(1),
                std::time::Duration::from_secs(15),
            )
    }

    fn mutation_policy(&self, request_label: &'static str) -> RequestPolicy {
        RequestPolicy::no_retry(format!("sabnzbd:{}", self.base_url), request_label).with_backoff(
            std::time::Duration::from_secs(1),
            std::time::Duration::from_secs(15),
        )
    }

    /// Resolve the SAB API path to send the addfile POST to.
    ///
    /// Returns the cached path if a prior read already discovered it. Otherwise
    /// probes with an idempotent GET (`mode=queue&limit=0`, exactly what
    /// `test_connection` issues), which caches the winning path as a side
    /// effect via `api_get`. The probe is idempotent, so trying both candidate
    /// paths cannot create a duplicate. If the probe can't complete (backend
    /// momentarily unreachable), fall back to the first candidate path rather
    /// than failing the submit — the POST classification and reconciliation
    /// still guard against duplicates, and an unresolved backend simply defers.
    async fn resolve_addfile_url(&self) -> AppResult<String> {
        if let Some(url) = self.resolved_api_url.get() {
            return Ok(url.clone());
        }

        let _ = self.api_get(SabMode::Queue, &[("limit", "0")]).await;

        Ok(self
            .resolved_api_url
            .get()
            .cloned()
            .unwrap_or_else(|| self.api_urls().into_iter().next().unwrap_or_default()))
    }

    /// After an ambiguous addfile outcome, poll the queue then the history for
    /// a job whose name matches the release we uploaded. Ports NZBGet's
    /// `reconcile_append_after_transport_error` to SAB's server-side search
    /// (`mode=queue&search=...` / `mode=history&search=...`). Returns the
    /// adopted `nzo_id` on the first match, or `None` after the ladder is
    /// exhausted.
    async fn reconcile_addfile_after_ambiguous(&self, nzb_name: &str) -> Option<String> {
        const RECONCILE_DELAYS: [std::time::Duration; 5] = [
            std::time::Duration::from_millis(0),
            std::time::Duration::from_millis(100),
            std::time::Duration::from_millis(250),
            std::time::Duration::from_millis(500),
            std::time::Duration::from_millis(1000),
        ];

        let expected = normalize_sab_job_name(nzb_name);
        warn!(
            nzb_name,
            "sabnzbd addfile response was ambiguous; reconciling queue and history before returning failure"
        );

        for delay in RECONCILE_DELAYS {
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }

            // Check the queue first — an active copy is the most relevant
            // landing spot and minimizes adopting a stale same-name history
            // entry.
            //
            // We do NOT pass SAB's `search` param: it substring-matches the
            // sanitized `final_name`, whereas `nzb_name` is the raw release
            // title. A title with SAB-illegal characters (`/ : " * ? < > |`)
            // would never match server-side, the job would be missed, and the
            // next cycle would re-submit into a duplicate — exactly what this
            // reconciliation exists to prevent. Fetch the (small) queue
            // unfiltered and match client-side via `normalize_sab_job_name`.
            match self.api_listing(SabMode::Queue, &[("limit", "0")]).await {
                Ok(mut listing) => {
                    let matched = listing.take_slots(SabMode::Queue).and_then(|slots| {
                        slots.iter().find_map(|slot| {
                            sab_reconcile_slot_nzo_id(slot, SabSlotName::Filename, &expected)
                        })
                    });
                    if let Some(nzo_id) = matched {
                        info!(
                            nzo_id = nzo_id.as_str(),
                            nzb_name, "reconciled ambiguous sabnzbd addfile from queue"
                        );
                        return Some(nzo_id);
                    }
                }
                Err(error) => {
                    warn!(
                        error = %error,
                        nzb_name,
                        "failed to read sabnzbd queue while reconciling ambiguous addfile"
                    );
                }
            }

            // History is a legitimate landing spot too (reject-to-history and
            // fast-failing jobs, per SAB's process_single_nzb); the existing
            // failure-detection flow handles a failed state normally. Same
            // reason as the queue probe above: no server-side `search`, match
            // client-side. `limit=50` bounds the recent window (the just-added
            // job is always recent).
            match self
                .api_listing(SabMode::History, &[("start", "0"), ("limit", "50")])
                .await
            {
                Ok(mut listing) => {
                    let matched = listing.take_slots(SabMode::History).and_then(|slots| {
                        slots.iter().find_map(|slot| {
                            sab_reconcile_slot_nzo_id(slot, SabSlotName::Name, &expected)
                        })
                    });
                    if let Some(nzo_id) = matched {
                        info!(
                            nzo_id = nzo_id.as_str(),
                            nzb_name, "reconciled ambiguous sabnzbd addfile from history"
                        );
                        return Some(nzo_id);
                    }
                }
                Err(error) => {
                    warn!(
                        error = %error,
                        nzb_name,
                        "failed to read sabnzbd history while reconciling ambiguous addfile"
                    );
                }
            }
        }

        warn!(
            nzb_name,
            "ambiguous sabnzbd addfile was not found in queue or history"
        );
        None
    }

    /// Reconcile an ambiguous addfile outcome: adopt a matching queue/history
    /// job if one is found, otherwise surface the ambiguous error so the
    /// orchestration layer defers without blocklisting or failing over.
    async fn reconcile_ambiguous_sab_addfile(
        &self,
        nzb_name: &str,
        ambiguous_error: AppError,
    ) -> AppResult<DownloadGrabResult> {
        match self.reconcile_addfile_after_ambiguous(nzb_name).await {
            Some(nzo_id) => Ok(DownloadGrabResult {
                download_id: None,
                job_id: nzo_id,
                client_id: None,
                client_type: "sabnzbd".to_string(),
                info_hash: None,
                seed_goals: None,
                grabbed_file_names: Vec::new(),
            }),
            None => Err(ambiguous_error),
        }
    }
}

fn map_sabnzbd_outbound_error(operation: &str, error: OutboundHttpError) -> AppError {
    match error {
        OutboundHttpError::RateLimited(rate_limited) => {
            let retry_after = rate_limited.retry_after.filter(|delay| !delay.is_zero());
            AppError::rate_limited_temporary_unavailable(
                match retry_after {
                    Some(delay) => {
                        format!(
                            "{operation} was rate limited; retry after {}s",
                            delay.as_secs()
                        )
                    }
                    None => format!("{operation} was rate limited"),
                },
                retry_after,
                RateLimitCooldownAction::AlreadyRecorded,
            )
        }
        OutboundHttpError::DispatchRejected => AppError::canceled("outbound dispatch is closed"),
        OutboundHttpError::Transport { source, .. } => {
            sab_transport_failure(&format!("{operation} failed: {source}"))
        }
    }
}

/// SABnzbd could not be reached, or its answer could not be read.
fn sab_transport_failure(message: &str) -> AppError {
    AppError::native_client_failed(
        PluginFailureReason::UpstreamUnavailable,
        redact_sab_secret_values(message),
    )
}

/// Classify a transport-level failure of the addfile POST.
///
/// The mutation policy is `no_retry`, so there is exactly one POST attempt per
/// URL. A failure that provably happened before the request left the client
/// (request build failure or connect/DNS failure) enqueued nothing and is a
/// plain "unavailable, retry later". A rate-limiter refusal likewise never sent
/// the request. Any other transport failure (timeout, connection reset, body or
/// decode error) may have reached SAB after the upload streamed, so it is
/// ambiguous and must be reconciled — SABnzbd's addfile response carries no
/// idempotency key, so a blind re-POST would risk a duplicate job.
fn map_sabnzbd_addfile_send_error(
    operation: &str,
    error: scryer_outbound_http::OutboundRequestError<AppError>,
) -> AppError {
    match error {
        scryer_outbound_http::OutboundRequestError::Build(error) => {
            error.into_download_submit_unavailable()
        }
        scryer_outbound_http::OutboundRequestError::Http(OutboundHttpError::RateLimited(
            rate_limited,
        )) => map_sabnzbd_outbound_error(operation, OutboundHttpError::RateLimited(rate_limited)),
        scryer_outbound_http::OutboundRequestError::Http(OutboundHttpError::DispatchRejected) => {
            AppError::canceled("outbound dispatch is closed")
        }
        scryer_outbound_http::OutboundRequestError::Http(OutboundHttpError::Transport {
            attempts,
            source,
            ..
        }) => {
            let redacted = redact_sab_secret_values(&source.to_string());
            if source.is_connect() {
                AppError::download_submit_unavailable(format!(
                    "{operation} could not connect to sabnzbd: {redacted}"
                ))
            } else {
                warn!(
                    attempts,
                    error = %source,
                    is_timeout = source.is_timeout(),
                    is_connect = source.is_connect(),
                    is_request = source.is_request(),
                    is_body = source.is_body(),
                    is_decode = source.is_decode(),
                    "sabnzbd addfile transport failed after sending the enqueue request"
                );
                AppError::DownloadSubmitAmbiguous(format!(
                    "sabnzbd addfile response was lost after the upload was sent: {redacted}"
                ))
            }
        }
    }
}

fn sab_addfile_query_params(
    auth: &SabApiAuth,
    nzb_name: &str,
    queue_priority: &str,
    cat: Option<&str>,
    password: Option<&str>,
) -> Vec<(&'static str, String)> {
    let mut fields = vec![
        ("mode", SabMode::AddFile.wire().to_string()),
        ("output", "json".to_string()),
        ("nzbname", nzb_name.to_string()),
        ("priority", queue_priority.to_string()),
    ];
    match auth {
        SabApiAuth::ApiKey(api_key) => {
            fields.push(("apikey", api_key.clone()));
        }
        SabApiAuth::Credentials { username, password } => {
            fields.push(("ma_username", username.clone()));
            fields.push(("ma_password", password.clone()));
        }
    }
    if let Some(cat) = cat {
        fields.push(("cat", cat.to_string()));
    }
    if let Some(password) = password {
        fields.push(("password", password.to_string()));
    }
    fields
}

fn redact_sab_secret_values(message: &str) -> String {
    SAB_SECRET_QUERY_KEYS
        .iter()
        .fold(message.to_string(), |redacted, key| {
            redact_key_value(&redacted, key)
        })
}

fn redact_key_value(input: &str, key: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let needle = format!("{key}=");
    let mut output = String::with_capacity(input.len());
    let mut cursor = 0;
    let mut search_from = 0;

    while let Some(relative_start) = lower[search_from..].find(&needle) {
        let start = search_from + relative_start;
        let value_start = start + needle.len();
        output.push_str(&input[cursor..value_start]);
        output.push_str("<redacted>");

        let value_end = input[value_start..]
            .char_indices()
            .find(|(_, ch)| {
                matches!(
                    ch,
                    '&' | '#' | ' ' | '\t' | '\r' | '\n' | '\'' | '"' | ')' | '(' | '<' | '>'
                )
            })
            .map(|(idx, _)| value_start + idx)
            .unwrap_or(input.len());
        cursor = value_end;
        search_from = value_end;
    }

    output.push_str(&input[cursor..]);
    output
}

fn map_sabnzbd_auth_validation_error(error: AppError) -> AppError {
    match error {
        AppError::RepositoryFailure { message, kind } => AppError::repository_failure(
            kind,
            format!("sabnzbd authentication validation failed: {message}"),
        ),
        AppError::RepositoryFailed { message, reason } => AppError::RepositoryFailed {
            message: format!("sabnzbd authentication validation failed: {message}"),
            reason,
        },
        AppError::Repository(message) => AppError::Repository(format!(
            "sabnzbd authentication validation failed: {message}"
        )),
        AppError::ValidationRefused {
            message, reason, ..
        }
        | AppError::ValidationRefusedWithCount {
            message, reason, ..
        } => AppError::RepositoryFailed {
            message: format!("sabnzbd authentication validation failed: {message}"),
            reason,
        },
        AppError::Validation(message) => AppError::Repository(format!(
            "sabnzbd authentication validation failed: {message}"
        )),
        // The client already named the failure; only the sentence says it was
        // the authentication check.
        AppError::PluginFailed { message, failure } => AppError::PluginFailed {
            message: format!("sabnzbd authentication validation failed: {message}"),
            failure,
        },
        other => AppError::Repository(format!("sabnzbd authentication validation failed: {other}")),
    }
}

fn map_sabnzbd_response_error(operation: &str, status: StatusCode, body: &str) -> AppError {
    let detail = extract_sab_error_detail(body);
    let reason = classify_sab_failure(Some(status), &detail);
    let message = if reason == PluginFailureReason::AuthFailed {
        format!("sabnzbd authentication failed: {detail}")
    } else {
        format!("{operation} returned status {status}: {detail}")
    };
    AppError::native_client_failed(reason, redact_sab_secret_values(&message))
}

fn map_sabnzbd_api_error(operation: &str, status: Option<StatusCode>, detail: &str) -> AppError {
    let reason = classify_sab_failure(status, detail);
    let message = if reason == PluginFailureReason::AuthFailed {
        format!("sabnzbd authentication failed: {detail}")
    } else {
        format!("{operation} error: {detail}")
    };
    AppError::native_client_failed(reason, redact_sab_secret_values(&message))
}

fn is_sab_auth_failure(error: &AppError) -> bool {
    error
        .plugin_failure()
        .is_some_and(|failure| failure.reason == PluginFailureReason::AuthFailed)
}

enum SabApiResponseEvaluation<R> {
    Success(R),
    Retry(AppError),
    Failure(AppError),
}

fn evaluate_sab_api_response<R: SabReply>(
    operation: &str,
    mode: SabMode,
    status: StatusCode,
    body: &str,
) -> SabApiResponseEvaluation<R> {
    if !status.is_success() {
        let error = map_sabnzbd_response_error(operation, status, body);
        // A rejected credential fails the same way on the alternate path, so
        // only other refusals try it.
        return if is_sab_auth_failure(&error) {
            SabApiResponseEvaluation::Failure(error)
        } else {
            SabApiResponseEvaluation::Retry(error)
        };
    }

    let json: R = match scryer_codec::json::from_str(body) {
        Ok(json) => json,
        Err(err) => {
            return SabApiResponseEvaluation::Retry(AppError::Repository(format!(
                "{operation} returned non-json response: {err}"
            )));
        }
    };

    if !reply_matches_mode(mode, &json) {
        return SabApiResponseEvaluation::Retry(AppError::Repository(format!(
            "{operation} returned unexpected response shape for mode '{mode}'"
        )));
    }

    if json.status() == SabStatusFlag::False && !reply_reports_empty_removal(&json) {
        let error_msg = json.error_message().unwrap_or("unknown error");
        return SabApiResponseEvaluation::Failure(map_sabnzbd_api_error(
            operation,
            Some(status),
            error_msg,
        ));
    }

    SabApiResponseEvaluation::Success(json)
}

/// Classification of a fully-received SABnzbd addfile HTTP response.
///
/// The addfile POST is sent to a single, already-resolved API path (see
/// [`SabnzbdDownloadClient::resolve_addfile_url`]), so — unlike the shared
/// [`SabApiResponseEvaluation`] used for idempotent GET reads — it never falls
/// through to an alternate path. Any non-definitive response is therefore
/// ambiguous and must be reconciled rather than re-POSTed, since a blind
/// re-POST would risk a duplicate job (SAB's addfile carries no idempotency
/// key).
#[derive(Debug)]
enum SabAddfileOutcome {
    /// `status:true` with an nzo_id — the job is in the queue.
    Accepted(String),
    /// Definitive rejection of this NZB (status:false, empty nzo_ids). Never
    /// retried against this client; the release is blocklisted downstream.
    Rejected(String),
    /// Authentication failure — a configuration problem, nothing was enqueued.
    Auth(String),
    /// The POST was fully sent but the outcome is unknown (any non-success
    /// status, non-JSON body, or unexpected shape). Reconcile against the
    /// queue/history before failing.
    Ambiguous(AppError),
}

fn evaluate_sab_addfile_response(status: StatusCode, body: &str) -> SabAddfileOutcome {
    const OPERATION: &str = "sabnzbd addfile";

    if !status.is_success() {
        let detail = extract_sab_error_detail(body);
        if classify_sab_failure(Some(status), &detail) == PluginFailureReason::AuthFailed {
            return SabAddfileOutcome::Auth(format!("sabnzbd authentication failed: {detail}"));
        }
        // The request was sent to the resolved API path but returned a
        // non-success status; the job may or may not have been enqueued, so
        // reconcile rather than guessing.
        return SabAddfileOutcome::Ambiguous(AppError::DownloadSubmitAmbiguous(format!(
            "{OPERATION} returned status {status} after the upload was sent: {detail}"
        )));
    }

    let json: Value = match scryer_codec::json::from_str(body) {
        Ok(json) => json,
        Err(err) => {
            return SabAddfileOutcome::Ambiguous(AppError::DownloadSubmitAmbiguous(format!(
                "{OPERATION} returned a non-json response after the upload was sent: {err}"
            )));
        }
    };

    if !reply_matches_mode(SabMode::AddFile, &json) {
        return SabAddfileOutcome::Ambiguous(AppError::DownloadSubmitAmbiguous(format!(
            "{OPERATION} returned an unexpected response shape after the upload was sent"
        )));
    }

    if json.status() == SabStatusFlag::False {
        let detail = json.error_message().unwrap_or("unknown error");
        if classify_sab_failure(None, detail) == PluginFailureReason::AuthFailed {
            return SabAddfileOutcome::Auth(format!("sabnzbd authentication failed: {detail}"));
        }
        return SabAddfileOutcome::Rejected(format!("sabnzbd rejected the nzb: {detail}"));
    }

    match sab_addfile_nzo_id(&json) {
        Some(nzo_id) => SabAddfileOutcome::Accepted(nzo_id.to_string()),
        None => SabAddfileOutcome::Rejected(
            "sabnzbd accepted the request but returned no nzo_id".to_string(),
        ),
    }
}

fn build_sab_api_urls(base_url: &str) -> Vec<String> {
    dedupe_strings(vec![
        build_sab_api_url_with_suffix(base_url, &["api"]),
        build_sab_api_url_with_suffix(base_url, &["sabnzbd", "api"]),
    ])
}

fn build_sab_api_url_with_suffix(base_url: &str, suffix: &[&str]) -> String {
    let fallback = || format!("{}/api", base_url.trim_end_matches('/'));
    let Ok(mut url) = Url::parse(base_url) else {
        return fallback();
    };

    let mut path_segments = url
        .path()
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    let suffix_segments = suffix
        .iter()
        .copied()
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    if path_segments
        .as_slice()
        .ends_with(suffix_segments.as_slice())
    {
        // Already normalized.
    } else {
        path_segments.extend(suffix_segments);
    }
    let normalized_path = if path_segments.is_empty() {
        "/api".to_string()
    } else {
        format!("/{}", path_segments.join("/"))
    };
    url.set_path(&normalized_path);
    url.set_query(None);
    url.set_fragment(None);
    url.to_string().trim_end_matches('/').to_string()
}

/// Whether a delete response says it removed `id`.
///
/// SAB reports the ids a queue delete actually removed in `nzo_ids`, so an
/// empty or non-matching array is a delete that succeeded without removing
/// anything. `None` means the backend reported no `nzo_ids` field at all —
/// real SAB history deletes and some SAB-compatible backends — in which case
/// the response says nothing either way and only a probe can tell.
fn sab_delete_removed_hinted_id(response: &Value, id: &str) -> Option<bool> {
    let reported = response.get("nzo_ids")?.as_array()?;
    Some(reported.iter().any(|value| value.as_str() == Some(id)))
}

/// What a `mode=retry` reply says. The body is decoded as JSON straight from
/// its bytes, so a reply that is not valid UTF-8 is unreadable and the retry's
/// fate stays uncertain.
fn sab_retry_outcome(body: &[u8]) -> scryer_application::DownloadClientRetryOutcome {
    use scryer_application::DownloadClientRetryOutcome as Outcome;
    let Ok(response) = scryer_codec::json::from_slice::<Value>(body) else {
        return Outcome::Uncertain;
    };
    match response.get("status").and_then(Value::as_bool) {
        Some(false) => Outcome::Refused,
        Some(true) => response
            .get("nzo_id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(|id| Outcome::Accepted {
                item_id: id.to_string(),
            })
            .unwrap_or(Outcome::Uncertain),
        None => Outcome::Uncertain,
    }
}

fn sab_addfile_nzo_id(json: &Value) -> Option<&str> {
    json.get("nzo_ids")
        .and_then(Value::as_array)
        .and_then(|ids| ids.first())
        .and_then(Value::as_str)
}

/// Normalize a name for comparing against SABnzbd job names during
/// reconciliation.
///
/// Mirrors SAB's `create_work_name` →
/// `sanitize_foldername(strip_extensions(...))` (`nzb/object.py`,
/// `filesystem.py`) so the release title we sent and the `final_name` SAB
/// derived compare equal. The full Windows / `sanitize_safe` illegal-char
/// superset is folded on both sides, making the comparison insensitive to
/// SAB's platform and `sanitize_safe` configuration.
fn normalize_sab_job_name(value: &str) -> String {
    use unicode_normalization::UnicodeNormalization;

    // Mirror SAB's create_work_name = sanitize(strip_extensions(sanitize(name)))
    // in order. The FIRST sanitize strips trailing dots/spaces *before* the
    // extension is removed, so e.g. "Show.nzb." → "Show" (not "Show.nzb"):
    // strip the trailing junk first, then the extension.
    let pre_sanitized = value.trim().trim_end_matches(['.', ' ']);
    let without_ext = strip_sab_nzb_extension(pre_sanitized);

    // Second sanitize: NFC-normalize and fold illegal / control characters to
    // '_' (folding legal `.nzb` chars is a no-op, so it cannot resurrect an
    // extension).
    let folded: String = without_ext
        .nfc()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '"' | '*' | '?' | '<' | '>' | '|')
            {
                '_'
            } else {
                ch
            }
        })
        .collect();

    // Strip leading/trailing whitespace and any trailing dots (SAB keeps
    // leading dots), then lowercase for a case-insensitive compare.
    folded.trim().trim_end_matches(['.', ' ']).to_lowercase()
}

fn strip_sab_nzb_extension(value: &str) -> &str {
    for ext in [".nzb", ".par2", ".par"] {
        // `get` keeps a name whose last bytes split a character from
        // panicking; such a name cannot end in an ASCII extension anyway.
        let stem_len = value.len().saturating_sub(ext.len());
        if stem_len > 0
            && let (Some(stem), Some(tail)) = (value.get(..stem_len), value.get(stem_len..))
            && tail.eq_ignore_ascii_case(ext)
        {
            return stem;
        }
    }
    value
}

/// Return the `nzo_id` of a queue/history slot whose name matches `expected`
/// after normalization. `name_key` is `filename` for queue slots and `name`
/// for history slots.
fn sab_reconcile_slot_nzo_id(
    slot: &SabSlotElement,
    name_key: SabSlotName,
    expected: &str,
) -> Option<String> {
    let nzo_id = slot.nzo_id()?;
    let name = slot.as_slot()?.name_for(name_key)?;
    (normalize_sab_job_name(name) == expected).then(|| nzo_id.to_string())
}

fn extract_sab_error_detail(body: &str) -> String {
    scryer_codec::json::from_str::<Value>(body)
        .ok()
        .and_then(|json| json.error_message().map(str::to_string))
        .filter(|detail| !detail.trim().is_empty())
        .unwrap_or_else(|| body.chars().take(600).collect())
}

/// The one place a SABnzbd failure is classified.
///
/// The HTTP status decides first. SABnzbd reports a rejected API key or login
/// as error text, often under a 200, and that text is the only signal it
/// gives, so it is read here and nowhere else, and only to recognise
/// authentication. A refusal SABnzbd answered without a failing status is
/// permanent: asking again unchanged gets the same answer.
fn classify_sab_failure(status: Option<StatusCode>, detail: &str) -> PluginFailureReason {
    let status_reason = status
        .filter(|status| !status.is_success())
        .map(PluginFailureReason::for_http_status);
    if status_reason == Some(PluginFailureReason::AuthFailed)
        || sab_detail_names_authentication(detail)
    {
        return PluginFailureReason::AuthFailed;
    }
    status_reason.unwrap_or(PluginFailureReason::Permanent)
}

fn sab_detail_names_authentication(message: &str) -> bool {
    let normalized = message.to_ascii_lowercase();
    normalized.contains("authentication")
        || normalized.contains("unauthorized")
        || normalized.contains("forbidden")
        || normalized.contains("api key required")
        || normalized.contains("api key incorrect")
        || normalized.contains("apikey required")
        || normalized.contains("apikey incorrect")
        || normalized.contains("login failed")
        || normalized.contains("invalid api key")
        || normalized.contains("invalid credentials")
}

fn sabnzbd_queue_state(status: &str) -> Option<DownloadQueueState> {
    use SabJobStatus as S;
    match SabJobStatus::from_wire(status) {
        S::Deleted => None,
        S::Downloading | S::Checking | S::Fetching => Some(DownloadQueueState::Downloading),
        S::Queued | S::Propagating | S::Grabbing => Some(DownloadQueueState::Queued),
        S::Paused => Some(DownloadQueueState::Paused),
        // Post-processing stages reported in queue (SABnzbd 4.x can show these)
        S::Verifying | S::QuickCheck => Some(DownloadQueueState::Verifying),
        S::Repairing => Some(DownloadQueueState::Repairing),
        S::Extracting => Some(DownloadQueueState::Extracting),
        S::Moving | S::Running => Some(DownloadQueueState::Downloading),
        S::Idle | S::Completed | S::Failed | S::Missing | S::Unrecognized => {
            Some(DownloadQueueState::Queued)
        }
    }
}

fn sabnzbd_queue_status_is_download_phase(status: SabJobStatus) -> bool {
    use SabJobStatus as S;
    match status {
        S::Downloading | S::Checking | S::Fetching | S::Queued | S::Propagating | S::Grabbing => {
            true
        }
        S::Deleted
        | S::Paused
        | S::Verifying
        | S::QuickCheck
        | S::Repairing
        | S::Extracting
        | S::Moving
        | S::Running
        | S::Idle
        | S::Completed
        | S::Failed
        | S::Missing
        | S::Unrecognized => false,
    }
}

fn sabnzbd_postprocessing_stage(status: &str) -> Option<SabAttention> {
    use SabJobStatus as S;
    let stage = match SabJobStatus::from_wire(status) {
        S::Verifying | S::QuickCheck => SabAttention::Verifying,
        S::Repairing => SabAttention::Repairing,
        S::Extracting => SabAttention::Unpacking,
        S::Moving => SabAttention::Moving,
        S::Running => SabAttention::ExecutingScript,
        S::Deleted
        | S::Downloading
        | S::Checking
        | S::Fetching
        | S::Queued
        | S::Propagating
        | S::Grabbing
        | S::Paused
        | S::Idle
        | S::Completed
        | S::Failed
        | S::Missing
        | S::Unrecognized => return None,
    };
    Some(stage)
}

fn sabnzbd_history_state(
    status: &str,
    fail_message: Option<&str>,
) -> Option<(DownloadQueueState, Option<String>)> {
    const UNPACK_WRITE_FAILURE: &str = "Unpacking failed, write error or disk is full?";

    use SabJobStatus as S;
    let (state, mut reason) = match SabJobStatus::from_wire(status) {
        S::Deleted => return None,
        S::Completed => (DownloadQueueState::Completed, None),
        S::Failed => (DownloadQueueState::Failed, None),
        S::Queued => (DownloadQueueState::Queued, None),
        // Active post-processing stages in history
        S::Verifying | S::QuickCheck => (DownloadQueueState::Verifying, None),
        S::Repairing => (DownloadQueueState::Repairing, None),
        S::Extracting => (DownloadQueueState::Extracting, None),
        S::Moving | S::Running => (DownloadQueueState::Downloading, None),
        S::Idle
        | S::Checking
        | S::Downloading
        | S::Fetching
        | S::Grabbing
        | S::Paused
        | S::Propagating => (DownloadQueueState::Downloading, None),
        S::Missing => (
            DownloadQueueState::Warning,
            Some("SABnzbd history entry has no status".to_string()),
        ),
        S::Unrecognized => (
            DownloadQueueState::Warning,
            Some(format!("Unrecognized SABnzbd history status: {status}")),
        ),
    };

    if state == DownloadQueueState::Failed
        && let Some(fail_message) = fail_message
            .map(str::trim)
            .filter(|value| !value.is_empty())
    {
        if fail_message.eq_ignore_ascii_case("Unpacking failed, archive requires a password") {
            return Some((
                DownloadQueueState::Failed,
                Some(
                    scryer_domain::DownloadPasswordFailure::Required
                        .message()
                        .into(),
                ),
            ));
        }
        // Deliberately broader than Sonarr's exact match: SAB emits the same
        // recoverable write failure with additional details and a disk-full variant.
        if fail_message
            .get(..UNPACK_WRITE_FAILURE.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(UNPACK_WRITE_FAILURE))
            || fail_message.eq_ignore_ascii_case("Unpacking failed, disk full")
        {
            return Some((DownloadQueueState::Warning, Some(fail_message.to_string())));
        }
        if reason.is_none() {
            reason = Some(fail_message.to_string());
        }
    }

    Some((state, reason))
}

fn extract_sabnzbd_category(slot: &SabSlot) -> Option<String> {
    slot.cat
        .as_ref()
        .or(slot.category.as_ref())
        .and_then(Scalar::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "*")
        .map(str::to_string)
}

/// SABnzbd history `nzb_name` is `nzo.filename`: the raw filename the job was
/// added with (an `addfile` upload name, or the Content-Disposition/URL-derived
/// name of an `addurl` fetch), fixed at add time — unlike `name`
/// (`nzo.final_name`), which the `nzbname` API parameter, user renames,
/// pre-queue scripts, and the replace_spaces/dots options all rewrite. It
/// almost always carries the `.nzb` (or `.par2`) extension, which would
/// otherwise parse into the release group (`-NTb.nzb` → group `NTb.nzb`), so
/// strip it exactly the way SAB's own `create_work_name` does.
fn extract_sabnzbd_release_name(slot: &SabSlot) -> Option<String> {
    slot.nzb_name
        .as_ref()
        .or(slot.nzb_name_camel.as_ref())
        .or(slot.nzbname.as_ref())
        .and_then(Scalar::as_str)
        .map(str::trim)
        .map(|value| strip_sab_nzb_extension(value.trim_end_matches(['.', ' '])).trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// One `mode=queue` slot as a queue row; `None` for a slot the queue view
/// does not show. `paused` is the queue's global pause.
fn queue_item_from_sab_slot(slot: &SabSlotElement, paused: bool) -> Option<DownloadQueueItem> {
    let slot = slot.as_slot()?;

    let nzo_id = SabSlot::text(&slot.nzo_id)?.to_string();

    let raw_filename = SabSlot::text(&slot.filename).unwrap_or("Unnamed download");
    let (title_name, is_encrypted) =
        if let Some(stripped) = raw_filename.strip_prefix("ENCRYPTED / ") {
            (stripped.to_string(), true)
        } else {
            (raw_filename.to_string(), false)
        };

    let status_text = SabSlot::text(&slot.status).unwrap_or("");
    let status = SabJobStatus::from_wire(status_text);
    let mut state = sabnzbd_queue_state(status_text)?;
    // A global pause stops downloading only; verification, repair,
    // extraction, moving and scripts keep running. This deliberately
    // diverges from Sonarr, which reports every slot as paused.
    if paused
        && sabnzbd_queue_status_is_download_phase(status)
        && SabPriority::from_wire(SabSlot::text(&slot.priority)) != SabPriority::Force
    {
        state = DownloadQueueState::Paused;
    }

    let percentage = sab_queue_percentage(slot.percentage.as_ref());

    let size_bytes = lenient_f64(slot.mb.as_ref()).map(|mb| {
        if !mb.is_finite() || mb <= 0.0 {
            0
        } else {
            (mb * 1_048_576f64).round() as i64
        }
    });

    let remaining_seconds = SabSlot::text(&slot.timeleft).and_then(parse_duration_seconds);

    let pp_status = if state == DownloadQueueState::Downloading {
        sabnzbd_postprocessing_stage(status_text)
    } else {
        None
    };

    let attention_required = is_encrypted;
    let attention = if is_encrypted {
        Some(SabAttention::Encrypted)
    } else {
        pp_status
    };
    let attention_reason = attention.map(|attention| attention.wire().to_string());
    let post_processing_stage = attention.and_then(SabAttention::queue_stage);
    let category = extract_sabnzbd_category(slot);

    Some(DownloadQueueItem {
        post_processing_stage,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        attention_reason_code: None,
        id: nzo_id.clone(),
        title_id: None,
        episode_id: None,
        title_name,
        facet: None,
        category,
        client_id: String::new(),
        client_name: String::new(),
        client_type: "sabnzbd".to_string(),
        state,
        progress_percent: percentage,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes,
        downloaded_bytes: None,
        remaining_seconds,
        queued_at: None,
        last_updated_at: None,
        attention_required,
        attention_reason,
        download_client_item_id: nzo_id.clone(),
        download_id: Some(nzo_id),
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        source_provider: None,
        is_scryer_origin: false,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    })
}

/// A queue slot's `percentage`: a whole-number string, or a non-negative JSON
/// integer (truncated to `u8` as before); anything else reads as 0.
fn sab_queue_percentage(value: Option<&Scalar<'static>>) -> u8 {
    match value {
        Some(Scalar::Str(text)) if !text.is_empty() => text.parse::<u8>().unwrap_or(0),
        Some(other) => other.as_u64().map_or(0, |value| value as u8),
        None => 0,
    }
}

fn history_queue_item_from_sab_slot(slot: &SabSlotElement) -> Option<DownloadQueueItem> {
    let slot = slot.as_slot()?;
    let nzo_id = SabSlot::text(&slot.nzo_id)?.to_string();
    let completed_ts = lenient_i64(slot.completed.as_ref());
    let title_name = SabSlot::text(&slot.name)
        .unwrap_or("Unnamed download")
        .to_string();
    let status = SabSlot::text(&slot.status).unwrap_or("");
    let fail_message = SabSlot::text(&slot.fail_message);
    let (state, attention_reason) = sabnzbd_history_state(status, fail_message)?;
    let category = extract_sabnzbd_category(slot);
    Some(DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        attention_reason_code: None,
        id: nzo_id.clone(),
        title_id: None,
        episode_id: None,
        title_name,
        facet: None,
        category,
        client_id: String::new(),
        client_name: String::new(),
        client_type: "sabnzbd".to_string(),
        state,
        progress_percent: if state == DownloadQueueState::Completed {
            100
        } else {
            0
        },
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: lenient_i64(slot.bytes.as_ref()),
        downloaded_bytes: None,
        remaining_seconds: None,
        queued_at: lenient_i64(slot.time_added.as_ref()).map(|value| value.to_string()),
        last_updated_at: completed_ts.map(|value| value.to_string()),
        attention_required: matches!(state, DownloadQueueState::Failed),
        attention_reason,
        download_client_item_id: nzo_id.clone(),
        download_id: Some(nzo_id),
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        source_provider: None,
        is_scryer_origin: false,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    })
}

fn completed_downloads_from_sab_slots(
    slots: &[SabSlotElement],
    cutoff_ts: Option<i64>,
) -> Vec<CompletedDownload> {
    slots
        .iter()
        .filter_map(|slot| {
            let slot = slot.as_slot()?;

            let status = SabSlot::text(&slot.status).unwrap_or("");
            if SabJobStatus::from_wire(status) != SabJobStatus::Completed {
                return None;
            }

            let nzo_id = SabSlot::text(&slot.nzo_id)?.to_string();

            let completed_ts = lenient_i64(slot.completed.as_ref());
            if let Some(cutoff_ts) = cutoff_ts
                && let Some(ts) = completed_ts
                && ts < cutoff_ts
            {
                return None;
            }

            let dest_dir = slot
                .storage
                .as_ref()
                .or(slot.path.as_ref())
                .and_then(Scalar::as_str)
                .unwrap_or("")
                .to_string();

            if dest_dir.is_empty() {
                return None;
            }

            let name = SabSlot::text(&slot.name)
                .unwrap_or("Unnamed download")
                .to_string();

            let category = extract_sabnzbd_category(slot);
            let size_bytes = lenient_i64(slot.bytes.as_ref());
            let completed_at =
                completed_ts.map(|ts| DateTime::from_timestamp(ts, 0).unwrap_or_else(Utc::now));

            Some(CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "sabnzbd".to_string(),
                client_id: String::new(),
                download_client_item_id: nzo_id.clone(),
                download_id: Some(nzo_id),
                name,
                release_name: extract_sabnzbd_release_name(slot),
                dest_dir,
                category,
                size_bytes,
                completed_at,
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            })
        })
        .collect()
}

/// A list SABnzbd sends as an array or as comma-separated text. Blank and
/// non-text entries are dropped, and any other value is an empty list.
#[derive(Debug, Default, PartialEq)]
struct SabStringList(Vec<String>);

impl<'de> Deserialize<'de> for SabStringList {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Value::deserialize(deserializer).map(|value| Self(sab_string_list(value)))
    }
}

fn sab_string_list(value: Value) -> Vec<String> {
    match value {
        Value::Null => Vec::new(),
        Value::String(value) => value
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect(),
        Value::Array(values) => values
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect(),
        Value::Bool(_) | Value::Number(_) | Value::Object(_) => Vec::new(),
    }
}

fn normalize_optional_auth_value(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn dedupe_strings(values: Vec<String>) -> Vec<String> {
    let mut deduped = Vec::new();
    for value in values {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        if deduped.iter().any(|existing| existing == trimmed) {
            continue;
        }
        deduped.push(trimmed.to_string());
    }
    deduped
}

fn resolved_complete_dir(
    configured_complete_dir: &str,
    full_status: Option<&SabnzbdFullStatus>,
) -> String {
    let complete_dir = configured_complete_dir.trim();
    if complete_dir.is_empty() {
        return full_status.map_or_default(|status| status.complete_dir.trim().to_string());
    }

    let configured_path = std::path::Path::new(complete_dir);
    if configured_path.is_absolute() {
        return complete_dir.to_string();
    }

    full_status
        .map(|status| status.complete_dir.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| complete_dir.to_string())
}

fn category_output_root(complete_dir: &str, category_dir: &str) -> String {
    let trimmed_dir = category_dir.trim().trim_end_matches('*');
    if trimmed_dir.is_empty() {
        return complete_dir.trim().to_string();
    }
    if complete_dir.trim().is_empty() {
        return trimmed_dir.to_string();
    }

    join_output_root(complete_dir, trimmed_dir)
}

fn join_output_root(base: &str, suffix: &str) -> String {
    let base = base.trim().trim_end_matches(['/', '\\']);
    let suffix = suffix.trim().trim_start_matches(['/', '\\']);
    if base.is_empty() {
        return suffix.to_string();
    }
    if suffix.is_empty() {
        return base.to_string();
    }
    format!("{base}/{suffix}")
}

fn is_localhost_base_url(base_url: &str) -> Option<bool> {
    let parsed = reqwest::Url::parse(base_url).ok()?;
    let host = parsed.host_str()?;
    Some(matches!(
        host,
        "localhost" | "127.0.0.1" | "::1" | "0.0.0.0" | "host.docker.internal"
    ))
}

#[cfg(test)]
#[path = "sabnzbd_reply_tests.rs"]
mod reply_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn sab_authentication_diagnostics_have_one_typed_boundary() {
        use reqwest::StatusCode;
        use scryer_application::PluginFailureReason;

        assert_eq!(
            super::classify_sab_failure(None, "Invalid API key"),
            PluginFailureReason::AuthFailed
        );
        assert_eq!(
            super::classify_sab_failure(Some(StatusCode::OK), "API Key Incorrect"),
            PluginFailureReason::AuthFailed
        );
        assert_eq!(
            super::classify_sab_failure(Some(StatusCode::FORBIDDEN), ""),
            PluginFailureReason::AuthFailed
        );
        assert_eq!(
            super::classify_sab_failure(Some(StatusCode::TOO_MANY_REQUESTS), "slow down"),
            PluginFailureReason::RateLimited
        );
        assert_eq!(
            super::classify_sab_failure(Some(StatusCode::BAD_GATEWAY), "queue unavailable"),
            PluginFailureReason::UpstreamUnavailable
        );
        assert_eq!(
            super::classify_sab_failure(None, "queue unavailable"),
            PluginFailureReason::Permanent
        );
    }

    use super::reply::{SabMode, SabSlot, SabSlotElement, SabSlotName};
    use super::{
        SAB_ADDFILE_UPLOAD_FIELD, SabAddfileOutcome, SabApiAuth, SabApiResponseEvaluation,
        SabnzbdDownloadClient, build_sab_api_urls, completed_downloads_from_sab_slots,
        evaluate_sab_addfile_response, evaluate_sab_api_response, extract_sabnzbd_category,
        map_sabnzbd_outbound_error, normalize_sab_job_name, redact_sab_secret_values,
        reply_matches_mode, sab_addfile_query_params, sab_delete_removed_hinted_id,
        sab_reconcile_slot_nzo_id, sabnzbd_history_state, sabnzbd_queue_state,
    };

    /// One slot decoded the way a reply's slot array decodes it.
    fn sab_slot(value: Value) -> SabSlotElement {
        scryer_codec::json::from_str(&value.to_string()).expect("slot decodes")
    }

    fn sab_slot_fields(value: Value) -> SabSlot {
        match sab_slot(value) {
            SabSlotElement::Object(slot) => slot,
            SabSlotElement::Other => panic!("expected an object slot"),
        }
    }
    use chrono::Utc;
    use reqwest::StatusCode;
    use scryer_application::{
        AppError, DownloadClient, DownloadClientAddRequest, DownloadSubmissionPurpose,
        ResolvedDownloadArtifact,
    };
    use scryer_domain::{DownloadQueueState, MediaFacet, Title};
    use scryer_outbound_http::OutboundHttpError;
    use serde_json::{Value, json};
    use std::assert_matches;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::Semaphore;
    use wiremock::matchers::{method, path, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use crate::downloads::staged_nzb_store::FileSystemStagedNzbStore;

    #[tokio::test]
    async fn sabnzbd_queue_pause_respects_force_priority_and_item_pause() {
        for paused in [false, true] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(query_param("mode", "queue"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "queue": {"paused": paused, "slots": [
                        {"nzo_id": "normal", "status": "Downloading", "priority": "Normal"},
                        {"nzo_id": "force", "status": "Downloading", "priority": "Force"},
                        {"nzo_id": "item-paused", "status": "Paused", "priority": "Force"},
                        {"nzo_id": "extracting", "status": "Extracting", "priority": "Normal"},
                        {"nzo_id": "moving", "status": "Moving", "priority": "Normal"}
                    ]}
                })))
                .expect(1)
                .mount(&server)
                .await;
            let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
            let items = client.list_queue().await.unwrap();
            assert_eq!(items.len(), 5);
            assert_eq!(
                items[0].state,
                if paused {
                    DownloadQueueState::Paused
                } else {
                    DownloadQueueState::Downloading
                }
            );
            assert_eq!(items[1].state, DownloadQueueState::Downloading);
            assert_eq!(items[2].state, DownloadQueueState::Paused);
            assert_eq!(items[3].state, DownloadQueueState::Extracting);
            assert_eq!(items[4].state, DownloadQueueState::Downloading);
        }
    }

    #[test]
    fn sabnzbd_queue_distinguishes_active_work_from_waiting() {
        for status in ["Checking", "Fetching", "Downloading"] {
            assert_eq!(
                sabnzbd_queue_state(status),
                Some(DownloadQueueState::Downloading)
            );
        }
        for status in ["Queued", "Propagating", "Grabbing", "FutureStatus", ""] {
            assert_eq!(
                sabnzbd_queue_state(status),
                Some(DownloadQueueState::Queued)
            );
        }
    }

    #[tokio::test]
    async fn sab_cleanup_queue_delete_honors_keep_data() {
        for remove_data in [false, true] {
            let server = MockServer::start().await;
            mount_sab_delete(
                &server,
                "queue",
                "job",
                json!({"status": true, "nzo_ids": ["job"]}),
                1,
            )
            .await;
            let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
            client
                .delete_queue_item("job", false, remove_data)
                .await
                .unwrap();
            let requests = server.received_requests().await.unwrap();
            assert_eq!(requests.len(), 1);
            assert!(
                requests[0]
                    .url
                    .query_pairs()
                    .any(|(key, value)| key == "del_files"
                        && value == if remove_data { "1" } else { "0" })
            );
        }
    }

    #[tokio::test]
    async fn sab_cleanup_known_queued_job_propagates_delete_rejection() {
        let server = MockServer::start().await;
        mount_sab_delete(&server, "history", "job", json!({"status": true}), 1).await;
        mount_sab_queue_listing(&server, json!([{"nzo_id": "job"}]), 1).await;
        Mock::given(method("GET"))
            .and(query_param("mode", "queue"))
            .and(query_param("name", "delete"))
            .respond_with(
                ResponseTemplate::new(400)
                    .set_body_json(json!({"status": false, "error": "synthetic rejection"})),
            )
            .expect(2)
            .mount(&server)
            .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        assert!(client.delete_queue_item("job", true, false).await.is_err());
    }

    #[tokio::test]
    async fn sab_cleanup_known_queued_job_propagates_empty_removal_report() {
        let server = MockServer::start().await;
        mount_sab_delete(&server, "history", "job", json!({"status": true}), 1).await;
        mount_sab_queue_listing(&server, json!([{"nzo_id": "job"}]), 1).await;
        mount_sab_delete(
            &server,
            "queue",
            "job",
            json!({"status": false, "nzo_ids": []}),
            1,
        )
        .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        assert!(client.delete_queue_item("job", true, false).await.is_err());
    }

    #[tokio::test]
    async fn sab_cleanup_history_archives_completed_but_removes_exact_failed_record() {
        for (observed_id, status, fail_message, archive) in [
            ("job", "Failed", None, "0"),
            ("job", "Completed", None, "1"),
            ("other", "Failed", None, "1"),
            ("job", "Failed", Some("54 articles were missing"), "0"),
            (
                "job",
                "Failed",
                Some("Unpacking failed, write error or disk is full?"),
                "1",
            ),
            (
                "job",
                "Failed",
                Some("Unpacking failed, write error or disk is full? detail"),
                "1",
            ),
            ("job", "Failed", Some("Unpacking failed, disk full"), "1"),
            ("job", "FutureStatus", None, "1"),
            ("job", "FailedFuture", None, "1"),
            ("job", "Running", None, "1"),
            ("job", "", None, "1"),
        ] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(query_param("mode", "history"))
                .and(query_param_is_missing("name"))
                .respond_with(ResponseTemplate::new(200).set_body_json(
                    json!({"history": {"slots": [{"nzo_id": observed_id, "status": status, "fail_message": fail_message}]}}),
                ))
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(query_param("mode", "history"))
                .and(query_param("name", "delete"))
                .and(query_param("archive", archive))
                .and(query_param_is_missing("del_files"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"status": true, "nzo_ids": ["job"]})),
                )
                .expect(1)
                .mount(&server)
                .await;
            let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
            client.delete_queue_item("job", true, false).await.unwrap();
        }
    }

    #[tokio::test]
    async fn sab_cleanup_uncertain_history_probe_preserves_archive_and_data_flag() {
        for slots in [
            json!([]),
            json!([{"nzo_id": "job", "status": "Failed"}, {"nzo_id": "job", "status": "Running"}]),
            json!([{"status": "Failed"}]),
        ] {
            for remove_data in [false, true] {
                let server = MockServer::start().await;
                Mock::given(method("GET"))
                    .and(query_param("mode", "history"))
                    .and(query_param("nzo_ids", "job"))
                    .and(query_param_is_missing("name"))
                    .respond_with(
                        ResponseTemplate::new(200)
                            .set_body_json(json!({"history": {"slots": slots}})),
                    )
                    .expect(1)
                    .mount(&server)
                    .await;
                let delete = Mock::given(method("GET"))
                    .and(query_param("mode", "history"))
                    .and(query_param("name", "delete"))
                    .and(query_param("value", "job"))
                    .and(query_param("archive", "1"));
                let delete = if remove_data {
                    delete
                        .and(query_param("del_files", "1"))
                        .and(query_param("del_completed_files", "1"))
                } else {
                    delete
                        .and(query_param_is_missing("del_files"))
                        .and(query_param_is_missing("del_completed_files"))
                };
                delete
                    .respond_with(
                        ResponseTemplate::new(200)
                            .set_body_json(json!({"status": true, "nzo_ids": ["job"]})),
                    )
                    .expect(1)
                    .mount(&server)
                    .await;
                let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
                client
                    .delete_queue_item("job", true, remove_data)
                    .await
                    .unwrap();
            }
        }
    }

    #[tokio::test]
    async fn password_retry_posts_secret_once_and_preserves_ambiguous_outcome() {
        use scryer_application::DownloadClientRetryOutcome as Outcome;
        for valid_reply in [true, false] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/api"))
                .and(query_param("mode", "queue"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"queue": {"slots": []}})),
                )
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(path("/api"))
                .respond_with(if valid_reply {
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"status": true, "nzo_id": "new-job"}))
                } else {
                    ResponseTemplate::new(502).set_body_string("synthetic secret response")
                })
                .expect(1)
                .mount(&server)
                .await;
            let client =
                super::SabnzbdDownloadClient::new(server.uri(), "synthetic-api-key".into());
            let result = client
                .retry_failed_job("old-job", " synthetic &=密碼 ")
                .await
                .unwrap();
            assert_eq!(
                result,
                if valid_reply {
                    Outcome::Accepted {
                        item_id: "new-job".into(),
                    }
                } else {
                    Outcome::Uncertain
                }
            );
            let requests = server.received_requests().await.unwrap();
            assert_eq!(requests.len(), 2);
            let request = &requests[1];
            assert!(request.url.query().is_none());
            let fields: std::collections::HashMap<_, _> =
                url::form_urlencoded::parse(&request.body)
                    .into_owned()
                    .collect();
            assert_eq!(
                fields.get("password").map(String::as_str),
                Some(" synthetic &=密碼 ")
            );
            assert_eq!(fields.get("mode").map(String::as_str), Some("retry"));
            assert_eq!(fields.get("value").map(String::as_str), Some("old-job"));
        }
    }

    #[tokio::test]
    async fn an_oversized_addfile_reply_is_reconciled_like_a_lost_one() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "queue"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "queue": { "slots": [
                    { "nzo_id": "SABnzbd_nzo_reconciled", "filename": "Test Release" }
                ] }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/api"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![
                b' ';
                super::SABNZBD_MAX_REPLY_BYTES
                    + 1
            ]))
            .expect(1)
            .mount(&server)
            .await;

        let staged_nzb_dir = tempfile::tempdir().expect("staged nzb directory");
        let staged_nzb_store = Arc::new(
            FileSystemStagedNzbStore::new(staged_nzb_dir.path())
                .await
                .expect("staged nzb store"),
        );
        let client = SabnzbdDownloadClient::with_staged_nzb_store(
            server.uri(),
            "test-api-key".to_string(),
            staged_nzb_store,
            Arc::new(Semaphore::new(1)),
        );
        let result = tokio::time::timeout(
            Duration::from_mins(2),
            client.submit_download(&test_add_request(
                "scryer-download:00000000-0000-4000-8000-000000000031",
            )),
        )
        .await
        .expect("submit finishes")
        .expect("the job found in the queue is adopted");

        assert_eq!(result.job_id, "SABnzbd_nzo_reconciled");
    }

    #[tokio::test]
    async fn an_oversized_reply_to_a_small_call_fails_like_an_unreadable_one() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "get_cats"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![
                b' ';
                super::SABNZBD_MAX_REPLY_BYTES
                    + 1
            ]))
            .mount(&server)
            .await;
        let client = super::SabnzbdDownloadClient::new(server.uri(), "synthetic-api-key".into());
        let error = client
            .discover_categories("client-1")
            .await
            .expect_err("an oversized reply is not read");
        assert_eq!(
            error.plugin_failure().map(|failure| failure.reason.clone()),
            Some(scryer_application::PluginFailureReason::UpstreamUnavailable),
            "{error:?}"
        );

        server.reset().await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "get_cats"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "categories": ["*", "movies"] })),
            )
            .mount(&server)
            .await;
        assert_eq!(
            client
                .discover_categories("client-1")
                .await
                .expect("categories"),
            Some(vec!["*".to_string(), "movies".to_string()])
        );
    }

    fn test_add_request(download_id: &str) -> DownloadClientAddRequest {
        let facet = MediaFacet::Movie;
        DownloadClientAddRequest {
            http: None,
            title: Title {
                options: Default::default(),
                anime_facts: Default::default(),
                id: "title-1".to_string(),
                name: "Test Title".to_string(),
                library_id: scryer_domain::default_library_id_for_facet(&facet),
                facet,
                monitored: true,
                tags: vec![],
                canonical_tags: vec![],
                external_ids: vec![],
                root_folder_id: scryer_domain::root_folder_id_for_path("/data/movies"),
                created_by: None,
                created_at: Utc::now(),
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
            },
            search_facet: None,
            purpose: DownloadSubmissionPurpose::Standard,
            download_id: Some(
                scryer_domain::download_identity::DownloadId::from_wire(download_id)
                    .expect("test token should be a wire DownloadId"),
            ),
            source_hint: Some("https://example.invalid/release.nzb".to_string()),
            staged_nzb: None,
            resolved_download_artifact: Some(ResolvedDownloadArtifact::Nzb {
                password_candidates: Default::default(),
                bytes: b"<nzb></nzb>".to_vec().into(),
                file_name: Some("Test Release.nzb".to_string()),
                content_type: Some("application/x-nzb".to_string()),
            }),
            source_kind: None,
            source_title: Some("Test Release".to_string()),
            source_password: Some("archive-password".to_string()),
            category: Some("movies".to_string()),
            queue_priority: Some("high".to_string()),
            download_directory: None,
            release_title: None,
            indexer_name: None,
            indexer_id: None,
            info_hash_hint: None,
            seed_goal_ratio: None,
            seed_goal_seconds: None,
            seed_never_remove: false,
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: None,
            season_pack: None,
            pinned_download_client_id: None,
        }
    }

    #[tokio::test]
    async fn submit_addfile_request_has_no_scryer_download_id_token() {
        assert_sab_addfile_upload_contract(true).await;
    }

    #[tokio::test]
    async fn submit_addfile_in_memory_uses_compatible_upload_field() {
        assert_sab_addfile_upload_contract(false).await;
    }

    async fn assert_sab_addfile_upload_contract(staged: bool) {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/release.nzb"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"<nzb></nzb>".to_vec()))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "queue"))
            .and(query_param("limit", "0"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "queue": { "slots": [] }
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/api"))
            .respond_with(|request: &wiremock::Request| {
                // Decypharr requires `name`; SABnzbd and NzbDav also accept it.
                let body = String::from_utf8_lossy(&request.body);
                if !body.contains("Content-Disposition: form-data; name=\"name\"; filename=") {
                    return ResponseTemplate::new(400).set_body_string("No files uploaded");
                }
                ResponseTemplate::new(200).set_body_json(json!({
                    "status": true,
                    "nzo_ids": ["SABnzbd_nzo_abc123"]
                }))
            })
            .expect(1)
            .mount(&server)
            .await;

        let download_id = "scryer-download:00000000-0000-4000-8000-000000000021";
        let staged_nzb_dir = tempfile::tempdir().expect("staged nzb directory");
        let staged_nzb_store = Arc::new(
            FileSystemStagedNzbStore::new(staged_nzb_dir.path())
                .await
                .expect("staged nzb store"),
        );
        let client = SabnzbdDownloadClient::with_staged_nzb_store(
            server.uri(),
            "test-api-key".to_string(),
            staged_nzb_store.clone(),
            Arc::new(Semaphore::new(1)),
        );
        let mut add_request = test_add_request(download_id);
        if staged {
            add_request.staged_nzb = Some(
                staged_nzb_store
                    .stage_nzb_bytes_for_test(b"<nzb></nzb>")
                    .await
                    .expect("stage NZB fixture"),
            );
        }
        let result = client
            .submit_download(&add_request)
            .await
            .expect("addfile should succeed");
        assert_eq!(result.job_id, "SABnzbd_nzo_abc123");

        let requests = server
            .received_requests()
            .await
            .expect("addfile request should be recorded");
        let request = requests
            .iter()
            .find(|request| {
                request
                    .url
                    .query_pairs()
                    .any(|(key, value)| key == "mode" && value == "addfile")
            })
            .expect("addfile request");
        let query = request
            .url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect::<Vec<_>>();
        assert_eq!(
            query,
            vec![
                ("mode".to_string(), "addfile".to_string()),
                ("output".to_string(), "json".to_string()),
                ("nzbname".to_string(), "Test Release".to_string()),
                ("priority".to_string(), "1".to_string()),
                ("apikey".to_string(), "test-api-key".to_string()),
                ("cat".to_string(), "movies".to_string()),
                ("password".to_string(), "archive-password".to_string()),
            ],
        );
        let request_text = format!(
            "{}\n{}",
            request.url,
            String::from_utf8_lossy(&request.body)
        );
        assert!(request_text.contains("name=\"name\""));
        assert_eq!(request_text.matches("filename=").count(), 1);
        assert!(!request_text.contains("name=\"nzbfile\""));
        assert!(request_text.contains("filename=\"Test Release.nzb\""));
        assert!(request_text.contains("<nzb></nzb>"));
        assert!(
            !request_text.contains(download_id),
            "SABnzbd must not receive a Scryer download token: {request_text}",
        );
    }

    #[test]
    fn outbound_rate_limit_preserves_retry_after() {
        let error = OutboundHttpError::RateLimited(scryer_outbound_http::RateLimitedError {
            scope: scryer_outbound_http::RateLimitScopeKey::from("sabnzbd"),
            retry_after: Some(Duration::from_secs(35)),
            attempts: 1,
            retry_after_source: scryer_outbound_http::RetryAfterSource::Seconds,
            request_label: std::borrow::Cow::Borrowed("sabnzbd"),
        });
        let error = map_sabnzbd_outbound_error("sabnzbd queue", error);

        match error {
            AppError::TemporaryUnavailable {
                message,
                retry_after,
                ..
            } => {
                assert!(message.contains("retry after 35s"));
                assert_eq!(retry_after, Some(Duration::from_secs(35)));
            }
            other => panic!("expected temporary unavailable error, got {other:?}"),
        }
    }

    #[test]
    fn exact_completed_lookup_keeps_old_retained_history() {
        let slots = vec![sab_slot(json!({
            "status": "Completed",
            "nzo_id": "old-nzo",
            "completed": 0,
            "storage": "/downloads/complete/retained",
            "name": "Retained download",
        }))];

        assert!(
            completed_downloads_from_sab_slots(
                &slots,
                Some(Utc::now().timestamp() - (7 * 24 * 60 * 60)),
            )
            .is_empty()
        );
        assert_eq!(
            completed_downloads_from_sab_slots(&slots, None)[0].download_client_item_id,
            "old-nzo"
        );
    }

    #[test]
    fn sabnzbd_deleted_items_are_skipped() {
        assert_eq!(sabnzbd_queue_state("Deleted"), None);
        assert_eq!(sabnzbd_history_state("Deleted", None), None);
    }

    #[test]
    fn sabnzbd_unknown_history_status_is_a_warning() {
        for status in ["FutureStatus", "FailedFuture", "Failed - future detail"] {
            assert_eq!(
                sabnzbd_history_state(status, None),
                Some((
                    DownloadQueueState::Warning,
                    Some(format!("Unrecognized SABnzbd history status: {status}"))
                ))
            );
        }
        assert_eq!(
            sabnzbd_history_state("", None),
            Some((
                DownloadQueueState::Warning,
                Some("SABnzbd history entry has no status".to_string())
            ))
        );
    }

    #[test]
    fn sabnzbd_known_history_states_keep_their_mapping() {
        for (status, state) in [
            ("Idle", DownloadQueueState::Downloading),
            ("Checking", DownloadQueueState::Downloading),
            ("Downloading", DownloadQueueState::Downloading),
            ("Fetching", DownloadQueueState::Downloading),
            ("Grabbing", DownloadQueueState::Downloading),
            ("Paused", DownloadQueueState::Downloading),
            ("Propagating", DownloadQueueState::Downloading),
            ("Queued", DownloadQueueState::Queued),
            ("QuickCheck", DownloadQueueState::Verifying),
            ("Verifying", DownloadQueueState::Verifying),
            ("Repairing", DownloadQueueState::Repairing),
            ("Extracting", DownloadQueueState::Extracting),
            ("Moving", DownloadQueueState::Downloading),
            ("Running", DownloadQueueState::Downloading),
            ("Completed", DownloadQueueState::Completed),
            ("Failed", DownloadQueueState::Failed),
        ] {
            assert_eq!(
                sabnzbd_history_state(status, None),
                Some((state, None)),
                "{status}"
            );
        }
    }

    #[test]
    fn sabnzbd_unpack_write_failure_is_a_warning() {
        for message in [
            "Unpacking failed, write error or disk is full?",
            "Unpacking failed, write error or disk is full? /mnt/downloads/job.r01",
            "Unpacking failed, disk full",
            "  UNPACKING FAILED, WRITE ERROR OR DISK IS FULL? detail  ",
            "  UNPACKING FAILED, DISK FULL  ",
        ] {
            assert_eq!(
                sabnzbd_history_state("Failed", Some(message)),
                Some((
                    DownloadQueueState::Warning,
                    Some(message.trim().to_string())
                ))
            );
        }
    }

    #[test]
    fn sabnzbd_password_failure_keeps_its_retry_classification() {
        assert_eq!(
            sabnzbd_history_state(
                "Failed",
                Some("Unpacking failed, archive requires a password")
            ),
            Some((
                DownloadQueueState::Failed,
                Some(
                    scryer_domain::DownloadPasswordFailure::Required
                        .message()
                        .into()
                )
            ))
        );
    }

    #[tokio::test]
    async fn sabnzbd_duplicate_history_ids_fail_listing_and_exact_observation() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", "history"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "history": {"slots": [
                    {"nzo_id": "job", "status": "Failed"},
                    {"nzo_id": "job", "status": "Running"}
                ]}
            })))
            .expect(2)
            .mount(&server)
            .await;
        mount_sab_queue_listing(&server, json!([]), 1).await;
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        let locator = scryer_application::ClientJobLocator::new(None, "sabnzbd", "job");
        for result in [
            client.list_history_page(0, 100).await.map(|_| ()),
            client.observe_download(&locator, 0).await.map(|_| ()),
        ] {
            assert_matches!(result, Err(AppError::Repository(message))
                if message == "duplicate nzo_id in SABnzbd history response");
        }
    }

    #[test]
    fn sabnzbd_regular_failure_preserves_its_message() {
        assert_eq!(
            sabnzbd_history_state("Failed", Some("54 articles were missing")),
            Some((
                DownloadQueueState::Failed,
                Some("54 articles were missing".to_string())
            ))
        );
    }

    #[test]
    fn extract_sabnzbd_category_trims_and_ignores_star() {
        let slot = sab_slot_fields(json!({"cat": " movies "}));
        assert_eq!(extract_sabnzbd_category(&slot).as_deref(), Some("movies"));

        let slot = sab_slot_fields(json!({"category": "*"}));
        assert_eq!(extract_sabnzbd_category(&slot), None);

        let slot = sab_slot_fields(json!({"category": ""}));
        assert_eq!(extract_sabnzbd_category(&slot), None);
    }

    #[test]
    fn build_sab_api_urls_includes_sabnzbd_compatibility_path() {
        assert_eq!(
            build_sab_api_urls("http://altmount:8080"),
            vec![
                "http://altmount:8080/api".to_string(),
                "http://altmount:8080/sabnzbd/api".to_string(),
            ]
        );
    }

    #[test]
    fn build_sab_api_urls_preserves_existing_prefix() {
        assert_eq!(
            build_sab_api_urls("http://example.test/altmount"),
            vec![
                "http://example.test/altmount/api".to_string(),
                "http://example.test/altmount/sabnzbd/api".to_string(),
            ]
        );
    }

    #[test]
    fn sab_addfile_uses_common_sab_upload_field() {
        assert_eq!(SAB_ADDFILE_UPLOAD_FIELD, "name");
    }

    #[test]
    fn sab_addfile_query_params_include_api_key() {
        let fields = sab_addfile_query_params(
            &SabApiAuth::ApiKey("secret-key".to_string()),
            "release-name",
            "1",
            Some("movies"),
            Some("archive-password"),
        );

        assert_eq!(
            fields,
            vec![
                ("mode", "addfile".to_string()),
                ("output", "json".to_string()),
                ("nzbname", "release-name".to_string()),
                ("priority", "1".to_string()),
                ("apikey", "secret-key".to_string()),
                ("cat", "movies".to_string()),
                ("password", "archive-password".to_string()),
            ]
        );
    }

    #[test]
    fn sab_addfile_query_params_include_arr_credentials() {
        let fields = sab_addfile_query_params(
            &SabApiAuth::Credentials {
                username: "http://sonarr:8989".to_string(),
                password: "arr-secret".to_string(),
            },
            "release-name",
            "0",
            None,
            None,
        );

        assert!(fields.contains(&("ma_username", "http://sonarr:8989".to_string())));
        assert!(fields.contains(&("ma_password", "arr-secret".to_string())));
    }

    #[test]
    fn sab_error_redaction_removes_secret_query_values() {
        let message = "request failed for http://sab/api?mode=addfile&apikey=secret-key&ma_password=arr-secret&password=archive#frag";

        let redacted = redact_sab_secret_values(message);

        assert!(!redacted.contains("secret-key"));
        assert!(!redacted.contains("arr-secret"));
        assert!(!redacted.contains("archive"));
        assert!(redacted.contains("apikey=<redacted>"));
        assert!(redacted.contains("ma_password=<redacted>"));
        assert!(redacted.contains("password=<redacted>"));
    }

    #[test]
    fn sab_api_mode_match_rejects_non_sab_version_shape() {
        let json = json!({"data": {"api_key": "abc123"}});
        assert!(!reply_matches_mode(SabMode::Version, &json));
    }

    #[test]
    fn sab_api_mode_match_accepts_success_status_for_queue_mutations() {
        let json = json!({"status": true});
        assert!(reply_matches_mode(SabMode::Queue, &json));
        assert!(reply_matches_mode(SabMode::History, &json));
    }

    #[test]
    fn evaluate_sab_api_response_marks_non_sab_shape_retryable() {
        let outcome = evaluate_sab_api_response::<Value>(
            "sabnzbd api",
            SabMode::Queue,
            StatusCode::OK,
            r#"{"data":{"api_key":"abc123"}}"#,
        );

        assert!(matches!(outcome, SabApiResponseEvaluation::Retry(_)));
    }

    #[test]
    fn evaluate_sab_api_response_retries_non_auth_unsuccessful_statuses() {
        let not_found = evaluate_sab_api_response::<Value>(
            "sabnzbd api",
            SabMode::Queue,
            StatusCode::NOT_FOUND,
            "",
        );
        let server_error = evaluate_sab_api_response::<Value>(
            "sabnzbd api",
            SabMode::Queue,
            StatusCode::INTERNAL_SERVER_ERROR,
            "failed",
        );

        assert!(matches!(not_found, SabApiResponseEvaluation::Retry(_)));
        assert!(matches!(server_error, SabApiResponseEvaluation::Retry(_)));
    }

    // The shared GET evaluator must keep retrying idempotent reads across the
    // alternate API path (altmount/nzbdav compatibility); only the addfile
    // POST classification below changes.
    #[test]
    fn evaluate_sab_api_response_get_success_is_unchanged() {
        let outcome = evaluate_sab_api_response::<Value>(
            "sabnzbd api",
            SabMode::Queue,
            StatusCode::OK,
            r#"{"queue":{"slots":[]}}"#,
        );
        assert!(matches!(outcome, SabApiResponseEvaluation::Success(_)));
    }

    #[test]
    fn evaluate_sab_addfile_accepts_status_true_with_nzo_id() {
        let outcome = evaluate_sab_addfile_response(
            StatusCode::OK,
            r#"{"status": true, "nzo_ids": ["SABnzbd_nzo_abc123"]}"#,
        );
        match outcome {
            SabAddfileOutcome::Accepted(nzo_id) => assert_eq!(nzo_id, "SABnzbd_nzo_abc123"),
            other => panic!("expected Accepted, got {other:?}"),
        }
    }

    #[test]
    fn evaluate_sab_addfile_empty_nzo_ids_is_rejected() {
        let outcome =
            evaluate_sab_addfile_response(StatusCode::OK, r#"{"status": true, "nzo_ids": []}"#);
        assert_matches!(outcome, SabAddfileOutcome::Rejected(_));
    }

    #[test]
    fn evaluate_sab_addfile_status_false_is_rejected_with_detail() {
        let outcome = evaluate_sab_addfile_response(
            StatusCode::OK,
            r#"{"status": false, "error": "Duplicate NZB"}"#,
        );
        match outcome {
            SabAddfileOutcome::Rejected(detail) => {
                assert!(detail.contains("Duplicate NZB"), "detail was {detail}")
            }
            other => panic!("expected Rejected, got {other:?}"),
        }
    }

    #[test]
    fn evaluate_sab_addfile_auth_message_status_false_is_auth() {
        let outcome = evaluate_sab_addfile_response(
            StatusCode::OK,
            r#"{"status": false, "error": "API Key Incorrect"}"#,
        );
        assert_matches!(outcome, SabAddfileOutcome::Auth(_));
    }

    #[test]
    fn evaluate_sab_addfile_unauthorized_status_is_auth() {
        let outcome = evaluate_sab_addfile_response(StatusCode::UNAUTHORIZED, "");
        assert_matches!(outcome, SabAddfileOutcome::Auth(_));
    }

    #[test]
    fn evaluate_sab_addfile_server_error_is_ambiguous() {
        let outcome =
            evaluate_sab_addfile_response(StatusCode::INTERNAL_SERVER_ERROR, "addfile failed");
        assert_matches!(
            outcome,
            SabAddfileOutcome::Ambiguous(AppError::DownloadSubmitAmbiguous(_))
        );
    }

    #[test]
    fn evaluate_sab_addfile_non_json_body_is_ambiguous() {
        let outcome = evaluate_sab_addfile_response(StatusCode::OK, "<html>gateway error</html>");
        assert_matches!(outcome, SabAddfileOutcome::Ambiguous(_));
    }

    #[test]
    fn evaluate_sab_addfile_unexpected_shape_is_ambiguous() {
        let outcome =
            evaluate_sab_addfile_response(StatusCode::OK, r#"{"data":{"api_key":"abc123"}}"#);
        assert_matches!(outcome, SabAddfileOutcome::Ambiguous(_));
    }

    // The addfile POST targets an already-resolved API path, so a 404 there is
    // ambiguous (reconcile) — never a silent alternate-path re-POST that could
    // duplicate a landed job.
    #[test]
    fn evaluate_sab_addfile_not_found_is_ambiguous() {
        let outcome = evaluate_sab_addfile_response(StatusCode::NOT_FOUND, "");
        assert_matches!(outcome, SabAddfileOutcome::Ambiguous(_));
    }

    #[test]
    fn normalize_sab_job_name_strips_nzb_extension() {
        assert_eq!(
            normalize_sab_job_name("Show.S01E05.1080p.WEB.nzb"),
            normalize_sab_job_name("Show.S01E05.1080p.WEB")
        );
        assert_eq!(
            normalize_sab_job_name("Show.S01E05.1080p.WEB.nzb"),
            "show.s01e05.1080p.web"
        );
    }

    #[test]
    fn normalize_sab_job_name_strips_par_extensions() {
        assert_eq!(
            normalize_sab_job_name("archive.part1.par2"),
            "archive.part1"
        );
        assert_eq!(normalize_sab_job_name("archive.PAR"), "archive");
    }

    #[test]
    fn normalize_sab_job_name_folds_illegal_and_control_chars() {
        assert_eq!(normalize_sab_job_name("A:B/C\"D"), "a_b_c_d");
        assert_eq!(normalize_sab_job_name("A*B?C<D>E|F\\G"), "a_b_c_d_e_f_g");
        assert_eq!(normalize_sab_job_name("tab\there"), "tab_here");
    }

    // SAB's first sanitize pass strips trailing dots/spaces BEFORE the
    // extension is removed, so trailing junk after the extension must not keep
    // the extension in our normalized form (else reconciliation misses the
    // job SAB actually named).
    #[test]
    fn normalize_sab_job_name_strips_trailing_junk_before_extension() {
        assert_eq!(normalize_sab_job_name("Show.nzb."), "show");
        assert_eq!(normalize_sab_job_name("Show.nzb "), "show");
        assert_eq!(
            normalize_sab_job_name("Show.nzb."),
            normalize_sab_job_name("Show")
        );
    }

    #[test]
    fn normalize_sab_job_name_strips_trailing_dots_and_spaces() {
        assert_eq!(normalize_sab_job_name("  Release.Name..  "), "release.name");
    }

    #[test]
    fn normalize_sab_job_name_nfc_normalizes_and_case_folds() {
        // Composed "é" (U+00E9) vs decomposed "e" + combining acute (U+0301).
        let composed = "Caf\u{00e9}";
        let decomposed = "Cafe\u{0301}";
        assert_ne!(composed, decomposed);
        assert_eq!(
            normalize_sab_job_name(composed),
            normalize_sab_job_name(decomposed)
        );
        assert_eq!(
            normalize_sab_job_name("RELEASE"),
            normalize_sab_job_name("release")
        );
    }

    #[test]
    fn sab_reconcile_slot_matches_normalized_name() {
        let slot = sab_slot(json!({"nzo_id": "SABnzbd_nzo_1", "filename": "My.Movie.2024.1080p"}));
        let expected = normalize_sab_job_name("My.Movie.2024.1080p.nzb");
        assert_eq!(
            sab_reconcile_slot_nzo_id(&slot, SabSlotName::Filename, &expected).as_deref(),
            Some("SABnzbd_nzo_1")
        );
        assert_eq!(
            sab_reconcile_slot_nzo_id(&slot, SabSlotName::Filename, "different.release"),
            None
        );

        let history_slot =
            sab_slot(json!({"nzo_id": "SABnzbd_nzo_2", "name": "My.Movie.2024.1080p"}));
        assert_eq!(
            sab_reconcile_slot_nzo_id(&history_slot, SabSlotName::Name, &expected).as_deref(),
            Some("SABnzbd_nzo_2")
        );
    }

    #[tokio::test]
    async fn exact_observation_resolves_targeted_history_despite_large_backlog() {
        use scryer_application::{ClientJobLocator, DownloadClientObservation};
        for (id, slots) in [
            ("missing-job", json!([])),
            (
                "old-job",
                json!([{"nzo_id":"old-job","name":"old release",
                "status":"Completed","completed":1,"bytes":42}]),
            ),
        ] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(query_param("mode", "queue"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"queue":{"slots":[]}})),
                )
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(query_param("mode", "history"))
                .and(query_param("nzo_ids", id))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"history":{"slots":slots}})),
                )
                .expect(1)
                .mount(&server)
                .await;
            let retained: Vec<_> = Vec::from_fn(501, |index| {
                json!({
                    "nzo_id":format!("retained-{index}"),"name":"other release",
                    "status":"Completed","completed":1
                })
            });
            Mock::given(method("GET"))
                .and(query_param("mode", "history"))
                .and(query_param_is_missing("nzo_ids"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"history":{"slots":retained}})),
                )
                .expect(0)
                .mount(&server)
                .await;
            let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
            let observation = client
                .observe_download(&ClientJobLocator::new(Some("sab"), "sabnzbd", id), 0)
                .await
                .unwrap();
            match observation {
                DownloadClientObservation::Absent => assert_eq!(id, "missing-job"),
                DownloadClientObservation::Present(item) => {
                    assert_eq!(id, "old-job");
                    assert_eq!(item.download_client_item_id, id);
                    assert_eq!(item.title_name, "old release");
                    assert_eq!(item.state, scryer_domain::DownloadQueueState::Completed);
                    assert_eq!(item.size_bytes, Some(42));
                    assert_eq!(item.last_updated_at.as_deref(), Some("1"));
                }
                DownloadClientObservation::Unknown { reason, .. } => {
                    panic!("unexpected unknown: {reason}")
                }
            }
        }
    }

    #[tokio::test]
    async fn exact_observation_does_not_infer_absence_when_filter_is_ignored() {
        use scryer_application::{ClientJobLocator, DownloadClientObservation};
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", "queue"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"queue":{"slots":[]}})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(query_param("mode", "history"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "history":{"slots":[{"nzo_id":"other-job","name":"other job",
                    "status":"Completed","completed":1}]}
            })))
            .expect(5)
            .mount(&server)
            .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        assert_matches!(
            client
                .observe_download(
                    &ClientJobLocator::new(Some("sab"), "sabnzbd", "missing-job"),
                    0,
                )
                .await
                .unwrap(),
            DownloadClientObservation::Unknown {
                next_history_offset: 4,
                ..
            }
        );
    }

    #[tokio::test]
    async fn exact_observation_rejects_malformed_targeted_history() {
        use scryer_application::ClientJobLocator;
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", "queue"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"queue":{"slots":[]}})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(query_param("mode", "history"))
            .and(query_param("nzo_ids", "missing-job"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"history":{}})))
            .expect(1)
            .mount(&server)
            .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        let error = client
            .observe_download(
                &ClientJobLocator::new(Some("sab"), "sabnzbd", "missing-job"),
                0,
            )
            .await
            .expect_err("a missing slots envelope cannot establish absence");
        assert!(
            error
                .to_string()
                .contains("invalid SABnzbd history response")
        );
    }

    #[tokio::test]
    async fn exact_observation_finishes_a_resumed_scan_with_ignored_filter() {
        use scryer_application::{ClientJobLocator, DownloadClientObservation};
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", "queue"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"queue":{"slots":[]}})))
            .mount(&server)
            .await;
        for offset in 0..=5 {
            let slots = if offset == 5 {
                json!([])
            } else {
                json!([{"nzo_id":format!("other-{offset}"),"name":"other", "status":"Completed","completed":1}])
            };
            Mock::given(method("GET"))
                .and(query_param("mode", "history"))
                .and(query_param("start", offset.to_string()))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"history":{"slots":slots}})),
                )
                .mount(&server)
                .await;
        }
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        let locator = ClientJobLocator::new(Some("sab"), "sabnzbd", "missing");
        let DownloadClientObservation::Unknown {
            next_history_offset,
            ..
        } = client.observe_download(&locator, 0).await.unwrap()
        else {
            panic!("scan must be bounded");
        };
        assert_eq!(next_history_offset, 4);
        assert_matches!(
            client
                .observe_download(&locator, next_history_offset)
                .await
                .unwrap(),
            DownloadClientObservation::Absent
        );
    }

    #[tokio::test]
    async fn recent_activity_and_completed_come_from_one_history_request() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", "history"))
            .and(query_param("start", "0"))
            .and(query_param("limit", "100"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "history":{"slots":[{
                    "nzo_id":"sab-job-1","name":"Paper.Lantern.2012.1080p",
                    "nzb_name":"Paper.Lantern.2012.1080p.nzb","status":"Completed",
                    "storage":"/downloads/paper-lantern","completed":Utc::now().timestamp(),
                    "bytes":42,"category":"movies"
                }]}
            })))
            // One request for both projections; a second would fail the test.
            .expect(1)
            .mount(&server)
            .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());

        let (items, completed) = client
            .list_recent_activity_with_completed_with_feedback_scope(
                100,
                &scryer_application::DownloadClientFeedbackScope::default(),
            )
            .await
            .expect("history page should answer both projections");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].download_client_item_id, "sab-job-1");
        let completed = completed.expect("sabnzbd derives completed rows from the same page");
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0].download_client_item_id, "sab-job-1");
        assert_eq!(
            completed[0].release_name.as_deref(),
            Some("Paper.Lantern.2012.1080p")
        );
    }

    #[test]
    fn a_single_configured_category_is_the_only_one_sabnzbd_is_asked_to_filter_on() {
        use scryer_application::DownloadClientFeedbackScope;

        let sole = |categories: &[&str]| {
            super::sole_feedback_category(&DownloadClientFeedbackScope {
                categories: categories.iter().map(|c| c.to_string()).collect(),
            })
        };

        assert_eq!(sole(&[]), None);
        assert_eq!(sole(&["  "]), None);
        assert_eq!(sole(&[" tv "]), Some("tv".to_string()));
        // The same category reached by two routing scopes is still one filter.
        assert_eq!(sole(&["tv", "TV"]), Some("tv".to_string()));
        // Several categories on one client: filtering on one would hide the
        // others, so nothing is sent and the whole page is read.
        assert_eq!(sole(&["tv", "movies"]), None);
        // An empty entry is the scope's "a live download carries a category
        // this instance cannot name" marker: the filter must come off even
        // though routing names exactly one category.
        assert_eq!(sole(&["tv", ""]), None);
        assert_eq!(sole(&["", "tv"]), None);
    }

    #[tokio::test]
    async fn feedback_reads_send_the_single_configured_category() {
        use scryer_application::DownloadClientFeedbackScope;

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", "queue"))
            .and(query_param("category", "tv"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "queue":{"slots":[{
                    "nzo_id":"sab-queued-1","filename":"Tin.Whistle.2019.1080p",
                    "status":"Downloading","percentage":"10","mb":"10","category":"tv"
                }]}
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(query_param("mode", "history"))
            .and(query_param("start", "0"))
            .and(query_param("limit", "100"))
            .and(query_param("category", "tv"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "history":{"slots":[{
                    "nzo_id":"sab-job-1","name":"Tin.Whistle.2019.1080p",
                    "nzb_name":"Tin.Whistle.2019.1080p.nzb","status":"Completed",
                    "storage":"/downloads/tin-whistle","completed":Utc::now().timestamp(),
                    "bytes":42,"category":"tv"
                }]}
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        let scope = DownloadClientFeedbackScope {
            categories: vec!["tv".to_string()],
        };

        let queued = client
            .list_queue_with_feedback_scope(&scope)
            .await
            .expect("queue read should answer");
        assert_eq!(queued.len(), 1);

        let (items, completed) = client
            .list_recent_activity_with_completed_with_feedback_scope(100, &scope)
            .await
            .expect("history read should answer");
        assert_eq!(items.len(), 1);
        assert_eq!(
            completed
                .expect("sabnzbd derives completed rows from the same page")
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn feedback_reads_omit_the_category_when_the_client_is_unfiltered_or_serves_several() {
        use scryer_application::DownloadClientFeedbackScope;

        for categories in [
            Vec::new(),
            vec!["tv".to_string(), "movies".to_string()],
            // Routing names one category, but a live download on the client
            // carries an unnameable one.
            vec![String::new(), "tv".to_string()],
        ] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(query_param("mode", "queue"))
                .and(query_param_is_missing("category"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"queue":{"slots":[]}})),
                )
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(query_param("mode", "history"))
                .and(query_param_is_missing("category"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"history":{"slots":[]}})),
                )
                .expect(1)
                .mount(&server)
                .await;
            let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
            let scope = DownloadClientFeedbackScope { categories };

            client
                .list_queue_with_feedback_scope(&scope)
                .await
                .expect("queue read should answer");
            client
                .list_recent_activity_with_completed_with_feedback_scope(100, &scope)
                .await
                .expect("history read should answer");
        }
    }

    #[tokio::test]
    async fn exact_observation_searches_past_backend_capped_history_pages() {
        use scryer_application::{ClientJobLocator, DownloadClientObservation};
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", "queue"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"queue":{"slots":[]}})))
            .mount(&server)
            .await;
        for (offset, id) in [("0", "new-job"), ("1", "old-job")] {
            Mock::given(method("GET"))
                .and(query_param("mode", "history"))
                .and(query_param("start", offset))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "history":{"slots":[{"nzo_id":id,"name":id,"status":"Completed","completed":1}]}
                })))
                .mount(&server)
                .await;
        }
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        let result = client
            .observe_download(&ClientJobLocator::new(Some("sab"), "sabnzbd", "old-job"), 0)
            .await
            .unwrap();
        assert_matches!(
            result, DownloadClientObservation::Present(item) if item.download_client_item_id == "old-job"
        );
    }

    #[tokio::test]
    async fn completed_payload_lookup_follows_capped_history_pages_until_empty() {
        let server = MockServer::start().await;
        for (offset, slots) in [
            (
                "0",
                json!([{"nzo_id":"new-job","name":"new-job","status":"Completed",
                "storage":"/downloads/new-job","completed":1}]),
            ),
            (
                "1",
                json!([{"nzo_id":"old-job","name":"old-job","status":"Completed",
                "storage":"/downloads/old-job","completed":1}]),
            ),
            ("2", json!([])),
        ] {
            // Deliberately ignore nzo_ids and cap every nonempty page at one row.
            Mock::given(method("GET"))
                .and(query_param("mode", "history"))
                .and(query_param("start", offset))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "history":{"slots":slots}
                })))
                .mount(&server)
                .await;
        }
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        let download = client
            .get_completed_download_for_source("sab", "sabnzbd", "old-job")
            .await
            .expect("short pages must not hide older completed payloads")
            .expect("completed payload must be resolved");
        assert_eq!(download.download_client_item_id, "old-job");
        assert_eq!(download.dest_dir, "/downloads/old-job");
        assert!(
            client
                .get_completed_download_for_source("sab", "sabnzbd", "missing-job")
                .await
                .expect("an empty final page completes the scan")
                .is_none()
        );
    }

    #[tokio::test]
    async fn completed_payload_lookup_rejects_history_that_ignores_offsets() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", "history"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "history":{"slots":[{"nzo_id":"other-job","name":"other-job",
                    "status":"Completed","storage":"/downloads/other-job","completed":1}]}
            })))
            .expect(3)
            .mount(&server)
            .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "key".into());
        let error = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            client.get_completed_download_for_source("sab", "sabnzbd", "missing-job"),
        )
        .await
        .expect("a backend ignoring offsets must not loop indefinitely")
        .expect_err("repeated pages cannot prove the payload is absent");
        assert!(error.to_string().contains("pagination made no progress"));
    }

    #[tokio::test]
    async fn delete_history_item_only_deletes_data_when_requested() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "history"))
            .and(query_param("name", "delete"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "status": true })))
            .expect(2)
            .mount(&server)
            .await;
        // A history delete reports no `nzo_ids`, so the client probes the queue
        // to confirm the hint. An empty queue confirms it.
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "queue"))
            .and(query_param_is_missing("name"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "queue": { "slots": [] } })),
            )
            .expect(2)
            .mount(&server)
            .await;

        let client = SabnzbdDownloadClient::new(server.uri(), "api-key".to_string());
        client
            .delete_queue_item("keep-data", true, false)
            .await
            .expect("history delete without data removal should succeed");
        client
            .delete_queue_item("delete-data", true, true)
            .await
            .expect("history delete with data removal should succeed");

        let requests = server
            .received_requests()
            .await
            .expect("requests should be recorded");
        let keep_data_request = requests
            .iter()
            .find(|request| {
                request
                    .url
                    .query_pairs()
                    .any(|(key, value)| key == "value" && value == "keep-data")
            })
            .expect("history delete without data removal should be requested");
        assert!(
            !keep_data_request
                .url
                .query_pairs()
                .any(|(key, _)| key == "del_files" || key == "del_completed_files")
        );

        let delete_data_request = requests
            .iter()
            .find(|request| {
                request
                    .url
                    .query_pairs()
                    .any(|(key, value)| key == "value" && value == "delete-data")
            })
            .expect("history delete with data removal should be requested");
        assert!(
            delete_data_request
                .url
                .query_pairs()
                .any(|(key, value)| key == "del_files" && value == "1")
        );
        // nzbdav only honours its own flag; real SAB ignores it.
        assert!(
            delete_data_request
                .url
                .query_pairs()
                .any(|(key, value)| key == "del_completed_files" && value == "1")
        );
    }

    #[test]
    fn sab_delete_removed_hinted_id_reads_reported_removals() {
        assert_eq!(
            sab_delete_removed_hinted_id(
                &json!({ "status": true, "nzo_ids": ["SABnzbd_nzo_1"] }),
                "SABnzbd_nzo_1"
            ),
            Some(true)
        );
        assert_eq!(
            sab_delete_removed_hinted_id(
                &json!({ "status": true, "nzo_ids": [] }),
                "SABnzbd_nzo_1"
            ),
            Some(false)
        );
        assert_eq!(
            sab_delete_removed_hinted_id(
                &json!({ "status": true, "nzo_ids": ["SABnzbd_nzo_2"] }),
                "SABnzbd_nzo_1"
            ),
            Some(false)
        );
        // No report at all (history deletes, SAB-compatible backends): unknown.
        assert_eq!(
            sab_delete_removed_hinted_id(&json!({ "status": true }), "SABnzbd_nzo_1"),
            None
        );
        assert_eq!(
            sab_delete_removed_hinted_id(
                &json!({ "status": true, "nzo_ids": "x" }),
                "SABnzbd_nzo_1"
            ),
            None
        );
    }

    async fn mount_sab_delete(
        server: &MockServer,
        mode: &str,
        nzo_id: &str,
        body: serde_json::Value,
        expected: u64,
    ) {
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", mode))
            .and(query_param("name", "delete"))
            .and(query_param("value", nzo_id))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .expect(expected)
            .mount(server)
            .await;
    }

    async fn mount_sab_queue_listing(server: &MockServer, slots: serde_json::Value, expected: u64) {
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "queue"))
            .and(query_param_is_missing("name"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "queue": { "slots": slots } })),
            )
            .expect(expected)
            .mount(server)
            .await;
    }

    #[test]
    fn evaluate_sab_api_response_accepts_empty_removal_report() {
        // Real SAB: `_api_queue_delete` answers status=false when no id matched.
        let outcome = evaluate_sab_api_response::<Value>(
            "sabnzbd api",
            SabMode::Queue,
            StatusCode::OK,
            r#"{"status": false, "nzo_ids": []}"#,
        );
        assert!(matches!(outcome, SabApiResponseEvaluation::Success(_)));

        // A status=false that carries an error is still a failure.
        let outcome = evaluate_sab_api_response::<Value>(
            "sabnzbd api",
            SabMode::Queue,
            StatusCode::OK,
            r#"{"status": false, "nzo_ids": [], "error": "API Key Incorrect"}"#,
        );
        assert!(matches!(outcome, SabApiResponseEvaluation::Failure(_)));
    }

    // The manual-import case: the UI believes the job is queued, but SAB has
    // already moved it to history. Real SAB answers the queue delete with
    // `status: false` and an empty `nzo_ids` (see `_api_queue_delete`), so the
    // client must fall through to a history delete instead of failing or
    // reporting success and letting the next poll re-adopt the job.
    #[tokio::test]
    async fn delete_queue_hint_falls_through_to_history_when_nothing_was_removed() {
        let server = MockServer::start().await;
        mount_sab_delete(
            &server,
            "queue",
            "SABnzbd_nzo_hist",
            json!({ "status": false, "nzo_ids": [] }),
            1,
        )
        .await;
        mount_sab_delete(
            &server,
            "history",
            "SABnzbd_nzo_hist",
            json!({ "status": true }),
            1,
        )
        .await;
        // The queue delete reported its removals, so no probe is needed.
        mount_sab_queue_listing(&server, json!([]), 0).await;

        let client = SabnzbdDownloadClient::new(server.uri(), "api-key".to_string());
        client
            .delete_queue_item("SABnzbd_nzo_hist", false, true)
            .await
            .expect("history fallback should succeed");

        let requests = server
            .received_requests()
            .await
            .expect("requests should be recorded");
        let history_delete = requests
            .iter()
            .find(|request| {
                request
                    .url
                    .query_pairs()
                    .any(|(key, value)| key == "mode" && value == "history")
                    && request
                        .url
                        .query_pairs()
                        .any(|(key, value)| key == "name" && value == "delete")
            })
            .expect("history delete should be requested");
        // `remove_data` carries over to the fallback delete.
        assert!(
            history_delete
                .url
                .query_pairs()
                .any(|(key, value)| key == "del_files" && value == "1")
        );
    }

    // The reverse mistake: hinted as history while the job is still queued.
    // History deletes never report `nzo_ids`, so the client probes the queue,
    // finds the job, and issues the queue delete.
    #[tokio::test]
    async fn delete_history_hint_falls_through_to_queue_when_still_queued() {
        let server = MockServer::start().await;
        mount_sab_delete(
            &server,
            "history",
            "SABnzbd_nzo_q",
            json!({ "status": true }),
            1,
        )
        .await;
        mount_sab_queue_listing(
            &server,
            json!([{ "nzo_id": "SABnzbd_nzo_other" }, { "nzo_id": "SABnzbd_nzo_q" }]),
            1,
        )
        .await;
        mount_sab_delete(
            &server,
            "queue",
            "SABnzbd_nzo_q",
            json!({ "status": true, "nzo_ids": ["SABnzbd_nzo_q"] }),
            1,
        )
        .await;

        let client = SabnzbdDownloadClient::new(server.uri(), "api-key".to_string());
        client
            .delete_queue_item("SABnzbd_nzo_q", true, false)
            .await
            .expect("queue fallback should succeed");
    }

    // A correct queue hint on real SAB: one request, no probe, no fallback.
    #[tokio::test]
    async fn delete_with_confirmed_removal_issues_exactly_one_request() {
        let server = MockServer::start().await;
        mount_sab_delete(
            &server,
            "queue",
            "SABnzbd_nzo_q",
            json!({ "status": true, "nzo_ids": ["SABnzbd_nzo_q"] }),
            1,
        )
        .await;
        mount_sab_delete(
            &server,
            "history",
            "SABnzbd_nzo_q",
            json!({ "status": true }),
            0,
        )
        .await;
        mount_sab_queue_listing(&server, json!([]), 0).await;

        let client = SabnzbdDownloadClient::new(server.uri(), "api-key".to_string());
        client
            .delete_queue_item("SABnzbd_nzo_q", false, false)
            .await
            .expect("confirmed queue delete should succeed");
    }

    // SAB-compatible backends may not report `nzo_ids` for queue deletes. The
    // probe cannot tell "removed" from "never queued", so the client also
    // issues the history delete: harmless when the job is gone, and the only
    // way to remove it when the hint was wrong.
    #[tokio::test]
    async fn delete_queue_hint_without_removal_report_probes_and_covers_history() {
        let server = MockServer::start().await;
        mount_sab_delete(
            &server,
            "queue",
            "SABnzbd_nzo_c",
            json!({ "status": true }),
            1,
        )
        .await;
        mount_sab_queue_listing(&server, json!([]), 1).await;
        mount_sab_delete(
            &server,
            "history",
            "SABnzbd_nzo_c",
            json!({ "status": true }),
            1,
        )
        .await;

        let client = SabnzbdDownloadClient::new(server.uri(), "api-key".to_string());
        client
            .delete_queue_item("SABnzbd_nzo_c", false, false)
            .await
            .expect("compat queue delete should succeed");
    }

    // decypharr keeps one store for queue and history: any delete removes the
    // item and answers `{"status": true, "error": ""}` with no `nzo_ids`, and
    // a delete for an id it no longer knows answers HTTP 500 with
    // `status: false`. The probe then finds the item gone and the best-effort
    // history delete is rejected; that must not fail a delete that landed.
    #[tokio::test]
    async fn delete_queue_hint_tolerates_rejected_fallback_after_probe() {
        let server = MockServer::start().await;
        mount_sab_delete(
            &server,
            "queue",
            "decypharr-1",
            json!({ "status": true, "error": "" }),
            1,
        )
        .await;
        mount_sab_queue_listing(&server, json!([]), 1).await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "history"))
            .and(query_param("name", "delete"))
            .and(query_param("value", "decypharr-1"))
            .respond_with(ResponseTemplate::new(500).set_body_json(json!({
                "status": false,
                "error": "All deletions failed: Failed to delete decypharr-1: not found",
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = SabnzbdDownloadClient::new(server.uri(), "api-key".to_string());
        client
            .delete_queue_item("decypharr-1", false, false)
            .await
            .expect("a rejected best-effort fallback must not fail the landed delete");
    }

    // A probe that cannot run must not turn an already-issued delete into a
    // failure the poller would log and ignore anyway.
    #[tokio::test]
    async fn delete_keeps_hinted_result_when_probe_fails() {
        let server = MockServer::start().await;
        mount_sab_delete(
            &server,
            "history",
            "SABnzbd_nzo_p",
            json!({ "status": true }),
            1,
        )
        .await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(query_param("mode", "queue"))
            .and(query_param_is_missing("name"))
            .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
            .mount(&server)
            .await;

        let client = SabnzbdDownloadClient::new(server.uri(), "api-key".to_string());
        client
            .delete_queue_item("SABnzbd_nzo_p", true, false)
            .await
            .expect("probe failure should not fail the delete");
    }
    #[tokio::test]
    async fn category_discovery_reads_names_and_rejects_malformed_payloads() {
        for (body, expected) in [
            (
                json!({"categories":["movies","custom"]}),
                Some(vec!["movies", "custom"]),
            ),
            (json!({"categories":[]}), Some(vec![])),
            (json!({"categories":[7]}), None),
            (json!({}), None),
        ] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(query_param("mode", "get_cats"))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(&server)
                .await;
            let client = SabnzbdDownloadClient::new(server.uri(), "fixture-key".into());
            let result = client.discover_categories("client").await;
            match expected {
                Some(names) => assert_eq!(
                    result.unwrap(),
                    Some(names.into_iter().map(str::to_string).collect())
                ),
                None => assert!(result.is_err()),
            }
        }
    }

    fn failure_reason(error: &AppError) -> scryer_application::PluginFailureReason {
        error
            .plugin_failure()
            .unwrap_or_else(|| panic!("expected a typed failure, got {error:?}"))
            .reason
            .clone()
    }

    /// A client whose backend answers `mode` with `body`, on both API paths.
    async fn sab_answering(mode: &str, body: &str) -> (MockServer, SabnzbdDownloadClient) {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("mode", mode))
            .respond_with(ResponseTemplate::new(200).set_body_string(body))
            .mount(&server)
            .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "fixture-key".into());
        (server, client)
    }

    async fn sab_config(body: &str) -> Result<super::SabnzbdConfig, String> {
        let (_server, client) = sab_answering("get_config", body).await;
        client.get_config().await.map_err(|error| error.to_string())
    }

    #[tokio::test]
    async fn a_config_reply_with_missing_members_reads_with_defaults() {
        for body in [
            r#"{"config":{}}"#,
            r#"{"config":{"misc":{},"categories":[],"sorters":[]}}"#,
            r#"{"version":"4","config":{"servers":[{"port":563}],"misc":{"unread":{"a":[1]}}}}"#,
        ] {
            let config = sab_config(body).await.expect(body);
            assert_eq!(config.misc.complete_dir, "", "{body}");
            assert_eq!(config.misc.tv_categories.0, Vec::<String>::new(), "{body}");
            assert!(!config.misc.enable_tv_sorting, "{body}");
            assert_eq!(config.misc.history_retention, "", "{body}");
            assert_eq!(config.misc.history_retention_number, 0, "{body}");
            assert!(config.categories.is_empty(), "{body}");
            assert!(config.sorters.is_empty(), "{body}");
        }
    }

    #[tokio::test]
    async fn config_category_lists_read_as_an_array_or_as_text() {
        for (value, expected) in [
            (r#"["tv"," anime ",""]"#, vec!["tv", "anime"]),
            (r#""tv, anime,,""#, vec!["tv", "anime"]),
            (r#"["tv",7,null,["x"]]"#, vec!["tv"]),
            ("null", vec![]),
            ("7", vec![]),
            ("true", vec![]),
            (r#"{"a":1}"#, vec![]),
        ] {
            let body = format!(
                r#"{{"config":{{"misc":{{"tv_categories":{value},"movie_categories":{value},"date_categories":{value}}},"sorters":[{{"sort_cats":{value},"is_active":true}}]}}}}"#
            );
            let config = sab_config(&body).await.expect(value);
            assert_eq!(config.misc.tv_categories.0, expected, "{value}");
            assert_eq!(config.misc.movie_categories.0, expected, "{value}");
            assert_eq!(config.misc.date_categories.0, expected, "{value}");
            assert_eq!(config.sorters[0].sort_cats.0, expected, "{value}");
            assert!(config.sorters[0].is_active, "{value}");
        }
    }

    #[tokio::test]
    async fn a_config_category_folder_reads_under_either_spelling() {
        let config = sab_config(
            r#"{"config":{"categories":[
                {"name":"tv","dir":"shows"},
                {"Name":"movies","Dir":"films"},
                {"name":"*","order":0}
            ]}}"#,
        )
        .await
        .expect("config");
        let folders: Vec<&str> = config
            .categories
            .iter()
            .map(super::SabnzbdCategory::dir)
            .collect();
        assert_eq!(folders, ["shows", "films", ""]);
    }

    #[tokio::test]
    async fn a_repeated_config_member_keeps_its_last_value() {
        let config =
            sab_config(r#"{"config":{"misc":{"complete_dir":"/old","complete_dir":"/new"}}}"#)
                .await
                .expect("config");
        assert_eq!(config.misc.complete_dir, "/new");
    }

    #[tokio::test]
    async fn an_unreadable_config_names_the_fault_and_quotes_nothing() {
        for body in [
            r#"{"config":{"misc":{"complete_dir":{"private-folder":1}}}}"#,
            r#"{"config":{"misc":{"enable_tv_sorting":"private-folder"}}}"#,
            r#"{"config":{"misc":{"history_retention_number":"private-folder"}}}"#,
            r#"{"config":"private-folder"}"#,
        ] {
            let error = sab_config(body).await.expect_err(body);
            assert!(
                error.contains("sabnzbd config response parse failed: "),
                "{error}"
            );
            assert!(!error.contains("private-folder"), "{error}");
        }
        let error = sab_config(r#"{"config":null}"#).await.expect_err("null");
        assert!(
            error.contains("sabnzbd config response is missing its config"),
            "{error}"
        );
    }

    #[tokio::test]
    async fn a_refused_config_read_is_a_refusal_not_an_unreadable_reply() {
        for status in ["false", r#""False""#] {
            let (_server, client) = sab_answering(
                "get_config",
                &format!(r#"{{"status":{status},"error":"API Key Incorrect"}}"#),
            )
            .await;
            let error = client.get_config().await.expect_err("refused");
            assert_eq!(
                failure_reason(&error),
                scryer_application::PluginFailureReason::AuthFailed
            );
        }
    }

    #[tokio::test]
    async fn a_config_read_uses_the_path_that_answers_with_a_config() {
        let server = MockServer::start().await;
        // This backend serves its own application at `/api`.
        Mock::given(method("GET"))
            .and(path("/api"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"success":true}"#))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/sabnzbd/api"))
            .and(query_param("mode", "get_config"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string(r#"{"config":{"misc":{"complete_dir":"/complete"}}}"#),
            )
            .mount(&server)
            .await;
        let client = SabnzbdDownloadClient::new(server.uri(), "fixture-key".into());

        let config = client.get_config().await.expect("config");

        assert_eq!(config.misc.complete_dir, "/complete");
    }

    #[tokio::test]
    async fn a_full_status_reads_its_folder_and_refuses_another_shape() {
        for (body, expected) in [
            (
                r#"{"status":{"completedir":"/complete"}}"#,
                Some("/complete"),
            ),
            (r#"{"status":{"loadavg":"0.1","folders":[]}}"#, Some("")),
            (r#"{"status":true}"#, None),
            (r#"{"status":{"completedir":7}}"#, None),
        ] {
            let (_server, client) = sab_answering("fullstatus", body).await;
            let folder = client
                .get_full_status()
                .await
                .ok()
                .map(|status| status.complete_dir);
            assert_eq!(folder.as_deref(), expected, "{body}");
        }
    }

    #[tokio::test]
    async fn unreadable_categories_name_the_fault_and_quote_nothing() {
        for (body, sentence) in [
            (
                r#"{"categories":"private-name"}"#,
                "invalid SABnzbd categories: ",
            ),
            (
                r#"{"categories":[{"private-name":1}]}"#,
                "invalid SABnzbd categories: ",
            ),
            (r#"["private-name"]"#, "invalid SABnzbd categories: "),
            (
                r#"{"private-name":[]}"#,
                "SABnzbd category response is missing categories",
            ),
            (
                r#"{"categories":null}"#,
                "SABnzbd category response is missing categories",
            ),
        ] {
            let (_server, client) = sab_answering("get_cats", body).await;
            let error = client
                .discover_categories("client")
                .await
                .expect_err(body)
                .to_string();
            assert!(error.contains(sentence), "{error}");
            assert!(!error.contains("private-name"), "{error}");
        }
    }

    #[tokio::test]
    async fn an_incorrect_api_key_is_an_auth_failure() {
        for response in [
            ResponseTemplate::new(200)
                .set_body_json(json!({"status": false, "error": "API Key Incorrect"})),
            ResponseTemplate::new(403),
        ] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .respond_with(response)
                .mount(&server)
                .await;
            let client = SabnzbdDownloadClient::new(server.uri(), "synthetic-wrong-key".into());

            let error = client.test_connection().await.expect_err("refused");

            assert_eq!(
                failure_reason(&error),
                scryer_application::PluginFailureReason::AuthFailed
            );
        }
    }

    #[test]
    fn a_status_false_refusal_is_permanent_and_keeps_its_sentence() {
        let outcome = evaluate_sab_api_response::<Value>(
            "sabnzbd api",
            SabMode::Queue,
            StatusCode::OK,
            r#"{"status": false, "error": "queue is paused"}"#,
        );
        match outcome {
            SabApiResponseEvaluation::Failure(error) => {
                assert_eq!(
                    failure_reason(&error),
                    scryer_application::PluginFailureReason::Permanent
                );
                assert!(error.to_string().contains("queue is paused"), "{error}");
            }
            _ => panic!("expected a failure"),
        }
    }

    #[tokio::test]
    async fn an_unreachable_sabnzbd_is_an_unavailable_upstream() {
        let error = map_sabnzbd_outbound_error(
            "sabnzbd api call",
            crate::downloads::clients::tests::refused_transport_error("sabnzbd").await,
        );
        assert_eq!(
            failure_reason(&error),
            scryer_application::PluginFailureReason::UpstreamUnavailable
        );
    }
}
