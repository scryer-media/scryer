//! InfiniDysk: a Usenet streaming mount with a SABnzbd-style API.
//!
//! InfiniDysk does not download a release. It imports the NZB, serves the
//! files from its FUSE/WebDAV mount, and hands each finished job off in its
//! completed folder as symlinks into the mount, or as `.strm` files. This
//! client speaks the `/api` surface it serves: the key travels in the
//! `X-Api-Key` header, never in the URL, and every refusal is classified by
//! HTTP status alone.
//!
//! The surface differs from SABnzbd where Scryer would notice:
//!
//! * History pages are sized by `pageSize`; `limit` is ignored there. The
//!   queue honours `limit`, but `limit=0` means "everything", so it is never
//!   used as a cheap probe.
//! * Job ids are UUIDs. A history lookup by `nzo_ids` refuses anything else,
//!   and a delete whose `value` is `all` or `failed` removes every job, so an id
//!   is checked before it is sent anywhere.
//! * Deletes always answer `{"status": true}` and ignore `del_files`: a history
//!   delete forgets the row and the mount content stays.
//! * The category filter on history compares case-sensitively, so categories
//!   are never sent as a filter. The rows are filtered again upstream without
//!   regard to case.
//! * A retry queues the stored NZB again as a new job with a new id, and takes
//!   no password.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::{StatusCode, multipart};
use scryer_application::{
    AppError, AppResult, ArtifactBytes, ClientJobLocator, DownloadClient, DownloadClientAddRequest,
    DownloadClientObservation, DownloadClientRetryOutcome, DownloadClientStatus,
    DownloadGrabResult, DownloadSourceKind, PluginFailureReason, RateLimitCooldownAction,
    ResolvedDownloadArtifact,
};
use scryer_domain::{
    CompletedDownload, DownloadClientConfig, DownloadQueueItem, DownloadQueueState,
};
use scryer_outbound_http::{
    OutboundHttpClient, OutboundHttpError, RateLimitRegistry, RequestPolicy, generic_reqwest_client,
};
use serde_json::Value;
use tracing::{debug, info, warn};

use super::{
    MAX_NZB_BYTES, extract_i64_value, parse_download_client_config_json, parse_duration_seconds,
    read_config_string, resolve_download_client_base_url, size_to_bytes,
};

/// The saved client type.
pub const CLIENT_TYPE: &str = "infinidysk";

/// The header InfiniDysk reads the API key from.
const API_KEY_HEADER: &str = "X-Api-Key";

/// The multipart field InfiniDysk prefers for an uploaded NZB.
const NZB_UPLOAD_FIELD: &str = "nzbFile";

/// Rows read when this adapter reads history on its own account.
const HISTORY_PAGE_SIZE: usize = 100;

/// The largest history page InfiniDysk serves.
const HISTORY_PAGE_CAP: usize = 10_000;

/// Rows read when reconciling an add whose answer was lost.
const RECONCILE_PAGE_SIZE: usize = 20;

/// How far a recent-history read reaches back.
const RECENT_WINDOW_SECS: i64 = 7 * 24 * 60 * 60;

/// How much earlier than the add request a history row may claim to be
/// created and still be adopted as that add's job: room for clock drift
/// between the two hosts.
const RECONCILE_CLOCK_SLACK_SECS: i64 = 5 * 60;

/// Largest reply read for a call whose answer does not grow with the queue or
/// the history. Those answer in kilobytes.
const MAX_REPLY_BYTES: usize = 4 * 1024 * 1024;

/// Largest queue or history reply read. A full 10,000-row history page is a
/// few megabytes; a reply past this is not one.
const MAX_LIST_REPLY_BYTES: usize = 64 * 1024 * 1024;

const HTTP_TIMEOUT: std::time::Duration = scryer_outbound_http::DOWNLOAD_CLIENT_HTTP_TIMEOUT;

#[derive(Clone)]
pub struct InfinidyskDownloadClient {
    base_url: String,
    api_url: String,
    api_key: String,
    outbound_http: OutboundHttpClient,
}

impl InfinidyskDownloadClient {
    pub fn new(base_url: String, api_key: String) -> Self {
        let base_url = base_url.trim_end_matches('/').to_string();
        Self {
            api_url: api_url_for(&base_url),
            base_url,
            api_key: api_key.trim().to_string(),
            outbound_http: OutboundHttpClient::new(
                generic_reqwest_client(),
                RateLimitRegistry::new(),
            ),
        }
    }

    /// Replace the egress client, so an operator-assigned proxy carries this
    /// client's traffic.
    pub fn with_http_client(mut self, http_client: reqwest::Client) -> Self {
        self.outbound_http = OutboundHttpClient::new(http_client, RateLimitRegistry::new());
        self
    }

    /// The client a saved configuration describes.
    pub(crate) fn for_config(
        config: &DownloadClientConfig,
        http_client: reqwest::Client,
    ) -> AppResult<Self> {
        let parsed = parse_download_client_config_json(&config.config_json)?;
        let base_url = resolve_download_client_base_url(&parsed).ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::DownloadClientReason::BaseUrlInvalid,
                format!("download client {} has no valid base URL", config.id),
            )
        })?;
        let api_key = api_key_from_config(&parsed)?;
        Ok(Self::new(base_url, api_key).with_http_client(http_client))
    }

    fn read_policy(&self, request_label: &'static str) -> RequestPolicy {
        RequestPolicy::safe_read(format!("infinidysk:{}", self.base_url), request_label)
            .with_max_retries(2)
            .with_backoff(
                std::time::Duration::from_secs(1),
                std::time::Duration::from_secs(15),
            )
    }

    fn mutation_policy(&self, request_label: &'static str) -> RequestPolicy {
        RequestPolicy::no_retry(format!("infinidysk:{}", self.base_url), request_label)
            .with_backoff(
                std::time::Duration::from_secs(1),
                std::time::Duration::from_secs(15),
            )
    }

    /// One GET against `/api`, answered as JSON.
    async fn api_get(
        &self,
        params: &[(&str, &str)],
        policy: RequestPolicy,
        reply_limit: usize,
    ) -> AppResult<Value> {
        let mut query: Vec<(&str, &str)> = vec![("output", "json")];
        query.extend_from_slice(params);
        let operation = params
            .iter()
            .find_map(|(key, value)| (*key == "mode").then_some(*value))
            .unwrap_or("api");
        let response = self
            .outbound_http
            .send(policy, || {
                self.outbound_http
                    .client()
                    .get(&self.api_url)
                    .query(&query)
                    .header(API_KEY_HEADER, &self.api_key)
                    .timeout(HTTP_TIMEOUT)
            })
            .await
            .map_err(|error| map_outbound_error(operation, error))?;
        read_api_reply(operation, response, reply_limit).await
    }

    async fn read(&self, params: &[(&str, &str)], label: &'static str) -> AppResult<Value> {
        self.api_get(params, self.read_policy(label), MAX_REPLY_BYTES)
            .await
    }

    async fn mutate(&self, params: &[(&str, &str)], label: &'static str) -> AppResult<Value> {
        self.api_get(params, self.mutation_policy(label), MAX_REPLY_BYTES)
            .await
    }

    /// The whole queue in one read.
    ///
    /// The queue holds the jobs InfiniDysk is still importing, so it stays
    /// small, and one read is the only consistent view: active jobs sort
    /// first, so pages taken one after another can skip or repeat a job that
    /// changes state between them. The reply is still bounded in bytes.
    async fn queue_items(&self) -> AppResult<Vec<DownloadQueueItem>> {
        let json = self
            .api_get(
                &[("mode", "queue")],
                self.read_policy("infinidysk_queue"),
                MAX_LIST_REPLY_BYTES,
            )
            .await?;
        let queue = json
            .get("queue")
            .ok_or_else(|| AppError::Repository("invalid InfiniDysk queue response".into()))?;
        let slots = queue
            .get("slots")
            .and_then(Value::as_array)
            .ok_or_else(|| AppError::Repository("invalid InfiniDysk queue response".into()))?;
        let truncated = extract_i64_value(queue.get("noofslots"))
            .is_some_and(|total| total > slots.len() as i64);
        if truncated || slots.iter().any(|slot| slot_job_id(slot).is_none()) {
            return Err(AppError::Repository(
                "incomplete InfiniDysk queue response".into(),
            ));
        }
        let paused = queue
            .get("paused")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Ok(slots
            .iter()
            .filter_map(|slot| queue_item_from_slot(slot, paused))
            .collect())
    }

    /// One history page, newest first, optionally narrowed to job ids.
    async fn history_slots(
        &self,
        start: usize,
        page_size: usize,
        filter: HistoryFilter<'_>,
    ) -> AppResult<Vec<Value>> {
        let start = start.to_string();
        let page_size = page_size.clamp(1, HISTORY_PAGE_CAP).to_string();
        let mut params = vec![
            ("mode", "history"),
            ("start", start.as_str()),
            ("pageSize", page_size.as_str()),
        ];
        match filter {
            HistoryFilter::None => {}
            HistoryFilter::Job(id) => params.push(("nzo_ids", id)),
            HistoryFilter::Search(text) => params.push(("search", text)),
        }
        let json = self
            .api_get(
                &params,
                self.read_policy("infinidysk_history"),
                MAX_LIST_REPLY_BYTES,
            )
            .await?;
        history_slots_from_response(&json)
    }

    /// The history row of one job, if InfiniDysk still has it.
    async fn history_slot_for_job(&self, job_id: &str) -> AppResult<Option<Value>> {
        let slots = self.history_slots(0, 1, HistoryFilter::Job(job_id)).await?;
        Ok(slots
            .into_iter()
            .find(|slot| slot_job_id(slot).is_some_and(|id| same_job_id(id, job_id))))
    }

    async fn recent_history(&self, limit: usize) -> AppResult<Vec<Value>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        self.history_slots(0, limit, HistoryFilter::None).await
    }

    pub async fn test_connection(&self) -> AppResult<String> {
        // `mode=version` answers without a key, so it proves the address and
        // nothing more.
        let json = self
            .read(&[("mode", "version")], "infinidysk_test_connection")
            .await?;
        let version = json
            .get("version")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|version| !version.is_empty())
            .ok_or_else(|| {
                AppError::native_client_failed(
                    PluginFailureReason::Permanent,
                    "the server did not report a version; it does not look like InfiniDysk",
                )
            })?
            .to_string();
        // A keyed call proves the key. `get_cats` is small and has no side
        // effect.
        self.read(&[("mode", "get_cats")], "infinidysk_test_connection")
            .await?;
        Ok(version)
    }

    /// Queue an NZB by upload.
    async fn add_file(
        &self,
        nzb: ArtifactBytes,
        job: &AddJob<'_>,
    ) -> Result<(StatusCode, Vec<u8>), AppError> {
        let upload_name = format!("{}.nzb", job.nzb_name);
        let mut query: Vec<(&str, &str)> = vec![
            ("mode", "addfile"),
            ("output", "json"),
            ("nzbname", job.nzb_name),
        ];
        if let Some(category) = job.category {
            query.push(("cat", category));
        }
        if let Some(priority) = job.priority {
            query.push(("priority", priority));
        }
        let response = self
            .outbound_http
            .send(self.mutation_policy("infinidysk_addfile"), || {
                let part = multipart::Part::stream_with_length(nzb.clone(), nzb.len() as u64)
                    .file_name(upload_name.clone())
                    .mime_str("application/x-nzb")
                    .expect("static mime type parses");
                self.outbound_http
                    .client()
                    .post(&self.api_url)
                    .query(&query)
                    .header(API_KEY_HEADER, &self.api_key)
                    .multipart(multipart::Form::new().part(NZB_UPLOAD_FIELD, part))
                    .timeout(HTTP_TIMEOUT)
            })
            .await
            .map_err(map_add_send_error)?;
        read_add_reply(response).await
    }

    /// Queue an NZB InfiniDysk fetches itself. The URL goes in the form body,
    /// so an indexer key in it stays out of request logs.
    async fn add_url(
        &self,
        url: &str,
        job: &AddJob<'_>,
    ) -> Result<(StatusCode, Vec<u8>), AppError> {
        let mut fields: Vec<(&str, &str)> = vec![
            ("mode", "addurl"),
            ("output", "json"),
            ("name", url),
            ("nzbname", job.nzb_name),
        ];
        if let Some(category) = job.category {
            fields.push(("cat", category));
        }
        if let Some(priority) = job.priority {
            fields.push(("priority", priority));
        }
        let body = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields)
            .finish();
        let response = self
            .outbound_http
            .send(self.mutation_policy("infinidysk_addurl"), || {
                self.outbound_http
                    .client()
                    .post(&self.api_url)
                    .header(API_KEY_HEADER, &self.api_key)
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .body(body.clone())
                    .timeout(HTTP_TIMEOUT)
            })
            .await
            .map_err(map_add_send_error)?;
        read_add_reply(response).await
    }

    /// After an add whose answer was lost, look once for the job it made.
    ///
    /// The queue answers with the job name and the history with the NZB file
    /// name; both are matched exactly. A history row created well before the
    /// request is an earlier job with the same name and is never adopted.
    async fn reconcile_lost_add(&self, job: &AddJob<'_>, requested_at: i64) -> Option<String> {
        let file_name = format!("{}.nzb", job.nzb_name);
        match self
            .read(
                &[("mode", "queue"), ("search", job.nzb_name)],
                "infinidysk_reconcile_add",
            )
            .await
        {
            Ok(json) => {
                let found = json
                    .get("queue")
                    .and_then(|queue| queue.get("slots"))
                    .and_then(Value::as_array)
                    .and_then(|slots| {
                        slots.iter().find_map(|slot| {
                            let name = slot.get("filename").and_then(Value::as_str)?;
                            name.eq_ignore_ascii_case(job.nzb_name)
                                .then(|| slot_job_id(slot).map(str::to_string))
                                .flatten()
                        })
                    });
                if found.is_some() {
                    return found;
                }
            }
            Err(error) => {
                warn!(error = %error, "InfiniDysk queue could not be read to reconcile an add");
            }
        }
        match self
            .history_slots(0, RECONCILE_PAGE_SIZE, HistoryFilter::Search(job.nzb_name))
            .await
        {
            Ok(slots) => slots.iter().find_map(|slot| {
                let name = slot.get("nzb_name").and_then(Value::as_str)?;
                let created = extract_i64_value(slot.get("completed"))?;
                (name.eq_ignore_ascii_case(&file_name)
                    && created >= requested_at - RECONCILE_CLOCK_SLACK_SECS)
                    .then(|| slot_job_id(slot).map(str::to_string))
                    .flatten()
            }),
            Err(error) => {
                warn!(error = %error, "InfiniDysk history could not be read to reconcile an add");
                None
            }
        }
    }

    async fn delete_in(&self, id: &str, list: &'static str) -> AppResult<()> {
        let label = if list == "queue" {
            "infinidysk_delete_queue_item"
        } else {
            "infinidysk_delete_history_item"
        };
        self.mutate(&[("mode", list), ("name", "delete"), ("value", id)], label)
            .await?;
        Ok(())
    }
}

#[async_trait]
impl DownloadClient for InfinidyskDownloadClient {
    async fn discover_categories(&self, _client_id: &str) -> AppResult<Option<Vec<String>>> {
        let json = self
            .read(&[("mode", "get_cats")], "infinidysk_categories")
            .await?;
        let categories = json
            .get("categories")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                AppError::Repository("InfiniDysk category response is missing categories".into())
            })?;
        Ok(Some(
            categories
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty() && *name != "*")
                .map(str::to_string)
                .collect(),
        ))
    }

    /// A history delete forgets the row and nothing else, so InfiniDysk has
    /// no way to delete a payload.
    fn supports_native_data_removal(&self) -> bool {
        false
    }

    /// The queue is read whole, so a job missing from it and then from an
    /// exact history lookup is gone: a job only ever moves from the queue to
    /// the history, and the history is read second.
    async fn observe_download(
        &self,
        locator: &ClientJobLocator,
        history_offset: usize,
    ) -> AppResult<DownloadClientObservation> {
        let id = locator.item_id.trim();
        if let Some(item) = self
            .queue_items()
            .await?
            .into_iter()
            .find(|item| same_job_id(&item.download_client_item_id, id))
        {
            return Ok(DownloadClientObservation::Present(Box::new(item)));
        }
        if !is_job_id(id) {
            return Ok(DownloadClientObservation::Unknown {
                reason: "the item id is not an InfiniDysk job id".into(),
                next_history_offset: history_offset,
            });
        }
        Ok(match self.history_slot_for_job(id).await? {
            None => DownloadClientObservation::Absent,
            Some(slot) => match history_item_from_slot(&slot) {
                Some(item) => DownloadClientObservation::Present(Box::new(item)),
                None => DownloadClientObservation::Unknown {
                    reason: "InfiniDysk job is present but its state could not be read".into(),
                    next_history_offset: history_offset,
                },
            },
        })
    }

    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        let nzb_name = job_name_for_request(request);
        let category = request
            .category
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let job = AddJob {
            nzb_name: &nzb_name,
            category,
            priority: queue_priority(request.queue_priority.as_deref()),
        };
        let requested_at = Utc::now().timestamp();

        let reply = match nzb_source(request).await? {
            NzbSource::Bytes(bytes) => self.add_file(bytes, &job).await,
            NzbSource::Url(url) => self.add_url(&url, &job).await,
        };
        let outcome = match reply {
            Ok((status, body)) => evaluate_add_reply(status, &body),
            Err(error) if error.is_download_submit_ambiguous() => AddOutcome::Ambiguous(error),
            Err(error) => return Err(error),
        };
        let job_id = match outcome {
            AddOutcome::Accepted(job_id) => job_id,
            AddOutcome::Rejected(detail) => {
                debug!(
                    nzb_name = nzb_name.as_str(),
                    detail = detail.as_str(),
                    "InfiniDysk refused the NZB"
                );
                return Err(AppError::DownloadSubmitRejected(detail));
            }
            AddOutcome::Auth(detail) => return Err(AppError::download_submit_unavailable(detail)),
            AddOutcome::Ambiguous(error) => {
                match self.reconcile_lost_add(&job, requested_at).await {
                    Some(job_id) => {
                        info!(
                            nzo_id = job_id.as_str(),
                            nzb_name = nzb_name.as_str(),
                            "reconciled an InfiniDysk add whose answer was lost"
                        );
                        job_id
                    }
                    None => return Err(error),
                }
            }
        };
        Ok(DownloadGrabResult {
            download_id: None,
            job_id,
            client_id: None,
            client_type: CLIENT_TYPE.to_string(),
            info_hash: None,
            seed_goals: None,
            grabbed_file_names: Vec::new(),
        })
    }

    async fn test_connection(&self) -> AppResult<String> {
        InfinidyskDownloadClient::test_connection(self).await
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        self.queue_items().await
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        let cutoff = Utc::now().timestamp() - RECENT_WINDOW_SECS;
        Ok(self
            .recent_history(HISTORY_PAGE_SIZE)
            .await?
            .iter()
            .filter(|slot| extract_i64_value(slot.get("completed")).is_none_or(|ts| ts >= cutoff))
            .filter_map(history_item_from_slot)
            .collect())
    }

    async fn list_history_page(
        &self,
        offset: usize,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        Ok(self
            .history_slots(offset, limit, HistoryFilter::None)
            .await?
            .iter()
            .filter_map(history_item_from_slot)
            .collect())
    }

    /// One history page serving both projections.
    async fn list_recent_activity_with_completed_with_feedback_scope(
        &self,
        limit: usize,
        _scope: &scryer_application::DownloadClientFeedbackScope,
    ) -> AppResult<(Vec<DownloadQueueItem>, Option<Vec<CompletedDownload>>)> {
        let slots = self.recent_history(limit).await?;
        let items = slots.iter().filter_map(history_item_from_slot).collect();
        let completed = completed_downloads_from_slots(
            &slots,
            Some(Utc::now().timestamp() - RECENT_WINDOW_SECS),
        );
        Ok((items, Some(completed)))
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        self.list_recent_completed_downloads(HISTORY_PAGE_SIZE)
            .await
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<CompletedDownload>> {
        let slots = self.recent_history(limit).await?;
        Ok(completed_downloads_from_slots(
            &slots,
            Some(Utc::now().timestamp() - RECENT_WINDOW_SECS),
        ))
    }

    async fn get_completed_download_for_source(
        &self,
        _client_id: &str,
        _client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        let id = download_client_item_id.trim();
        if !is_job_id(id) {
            return Ok(None);
        }
        Ok(self.history_slot_for_job(id).await?.and_then(|slot| {
            completed_downloads_from_slots(&[slot], None)
                .into_iter()
                .next()
        }))
    }

    fn reads_client_status(&self) -> bool {
        true
    }

    async fn get_client_status(&self) -> AppResult<DownloadClientStatus> {
        let json = self
            .read(&[("mode", "get_config")], "infinidysk_config")
            .await?;
        let config = json
            .get("config")
            .ok_or_else(|| AppError::Repository("invalid InfiniDysk config response".into()))?;
        let misc = config.get("misc");
        let complete_dir = misc
            .and_then(|misc| misc.get("complete_dir"))
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or_default();
        let mut roots = Vec::new();
        if !complete_dir.is_empty() {
            roots.push(complete_dir.to_string());
        }
        for category in config
            .get("categories")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let dir = category
                .get("dir")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or_default();
            let root = join_root(complete_dir, dir);
            if !root.is_empty() && !roots.contains(&root) {
                roots.push(root);
            }
        }
        // InfiniDysk keeps history until it is deleted.
        let removes_completed_downloads = misc
            .and_then(|misc| misc.get("history_retention_option"))
            .and_then(Value::as_str)
            .map(|option| option != "all");
        Ok(DownloadClientStatus {
            version: None,
            is_localhost: is_localhost_base_url(&self.base_url),
            remote_output_roots: roots,
            removes_completed_downloads,
            sorting_mode: None,
            warnings: Vec::new(),
        })
    }

    async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
        let id = checked_job_id(id)?;
        self.mutate(
            &[("mode", "queue"), ("name", "pause"), ("value", id)],
            "infinidysk_pause_queue_item",
        )
        .await?;
        Ok(())
    }

    async fn resume_queue_item(&self, id: &str) -> AppResult<()> {
        let id = checked_job_id(id)?;
        self.mutate(
            &[("mode", "queue"), ("name", "resume"), ("value", id)],
            "infinidysk_resume_queue_item",
        )
        .await?;
        Ok(())
    }

    /// InfiniDysk queues the stored NZB again as a new job. It cannot apply a
    /// replacement password, so a retry that carries one is refused rather
    /// than sent without it.
    async fn retry_failed_job(
        &self,
        id: &str,
        password: &str,
    ) -> AppResult<DownloadClientRetryOutcome> {
        let id = id.trim();
        if !is_job_id(id) || !password.is_empty() {
            return Ok(DownloadClientRetryOutcome::Refused);
        }
        let body = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs([("mode", "retry"), ("output", "json"), ("value", id)])
            .finish();
        let response = match self
            .outbound_http
            .send(self.mutation_policy("infinidysk_retry"), || {
                self.outbound_http
                    .client()
                    .post(&self.api_url)
                    .header(API_KEY_HEADER, &self.api_key)
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .body(body.clone())
                    .timeout(HTTP_TIMEOUT)
            })
            .await
        {
            Ok(response) => response,
            Err(_) => return Ok(DownloadClientRetryOutcome::Uncertain),
        };
        let status = response.status();
        if PluginFailureReason::for_http_status(status) == PluginFailureReason::AuthFailed {
            // Nothing was retried; the key is the problem.
            let body = read_reply_bytes(response, MAX_REPLY_BYTES)
                .await
                .unwrap_or_default();
            return Err(response_error("retry", status, &body));
        }
        if status == StatusCode::BAD_REQUEST {
            // Not in history, not failed, or no stored NZB.
            return Ok(DownloadClientRetryOutcome::Refused);
        }
        if !status.is_success() {
            return Ok(DownloadClientRetryOutcome::Uncertain);
        }
        let Ok(body) = read_reply_bytes(response, MAX_REPLY_BYTES).await else {
            return Ok(DownloadClientRetryOutcome::Uncertain);
        };
        let new_id = scryer_codec::json::from_slice::<Value>(&body)
            .ok()
            .and_then(|json| {
                json.get("nzo_id")
                    .and_then(Value::as_str)
                    .filter(|id| is_job_id(id))
                    .map(str::to_string)
            });
        Ok(match new_id {
            Some(item_id) => DownloadClientRetryOutcome::Accepted { item_id },
            None => DownloadClientRetryOutcome::Uncertain,
        })
    }

    /// Remove a job from both lists.
    ///
    /// Both deletes answer `{"status": true}` whether or not the id was there,
    /// so the reply cannot say which list held the job. Deleting an absent id
    /// changes nothing, so the queue delete goes first and the history delete
    /// second whatever `is_history` says; a job that finishes between the two
    /// is still caught.
    ///
    /// InfiniDysk ignores `del_files` (and `archive`) on both deletes, so none
    /// is sent. A queue delete drops a job that has no data yet. A history
    /// delete only forgets the row: the files stay in the mount, and
    /// InfiniDysk itself later sweeps the job's links or `.strm` files out of
    /// its completed folder once no history row names them. So `remove_data`
    /// cannot be honoured, `supports_native_data_removal` says so, and this
    /// never claims the data went.
    async fn delete_queue_item(
        &self,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        let id = checked_job_id(id)?;
        if remove_data {
            debug!(
                nzo_id = id,
                "InfiniDysk cannot delete a job's data; removing the job entry only"
            );
        }
        let _ = is_history;
        self.delete_in(id, "queue").await?;
        self.delete_in(id, "history").await
    }
}

enum HistoryFilter<'a> {
    None,
    Job(&'a str),
    Search(&'a str),
}

struct AddJob<'a> {
    nzb_name: &'a str,
    category: Option<&'a str>,
    priority: Option<&'static str>,
}

enum NzbSource {
    Bytes(ArtifactBytes),
    Url(String),
}

/// What InfiniDysk is given for a submission: the NZB Scryer staged or
/// resolved, uploaded; or, only when no NZB came with the request, its NZB
/// URL for InfiniDysk to fetch.
async fn nzb_source(request: &DownloadClientAddRequest) -> AppResult<NzbSource> {
    if let Some(staged) = request.staged_nzb.as_ref() {
        let bytes = super::router::read_staged_nzb_bytes(staged).await?;
        check_nzb_size(&bytes)?;
        return Ok(NzbSource::Bytes(bytes.into()));
    }
    if let Some(ResolvedDownloadArtifact::Nzb { bytes, .. }) =
        request.resolved_download_artifact.as_ref()
    {
        check_nzb_size(bytes)?;
        let facet = request
            .search_facet
            .clone()
            .unwrap_or_else(|| request.title.facet.clone());
        let head = &bytes[..bytes.len().min(scryer_application::NZB_HEAD_PROBE_BYTES)];
        scryer_application::enforce_nzb_category_gate(head, &facet)?;
        return Ok(NzbSource::Bytes(bytes.clone()));
    }
    let kind = request
        .source_kind
        .or_else(|| DownloadSourceKind::infer_from_hint(request.source_hint.as_deref()));
    let url = request
        .source_hint
        .as_deref()
        .map(str::trim)
        .filter(|hint| {
            url::Url::parse(hint).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
        });
    match (kind, url) {
        (Some(DownloadSourceKind::NzbUrl | DownloadSourceKind::NzbFile) | None, Some(url)) => {
            Ok(NzbSource::Url(url.to_string()))
        }
        _ => Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::SourceRequired,
            "InfiniDysk needs an NZB or an NZB URL to queue a download",
        )),
    }
}

fn check_nzb_size(bytes: &[u8]) -> AppResult<()> {
    if bytes.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::NzbReason::ResolvedInvalid,
            "the NZB is empty",
        ));
    }
    if bytes.len() as u64 > MAX_NZB_BYTES {
        return Err(AppError::validation_refused(
            crate::error_reasons::NzbReason::ArtifactTooLarge,
            format!("the NZB is larger than {MAX_NZB_BYTES} bytes"),
        ));
    }
    Ok(())
}

/// The name InfiniDysk files the job under: the release name without its
/// password, as one path segment. InfiniDysk refuses a name with a path
/// separator, and the `.nzb` it appends is stripped again when the release
/// name is read back from history.
fn job_name_for_request(request: &DownloadClientAddRequest) -> String {
    let source_title = request.source_title_without_password();
    let name = source_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(request.title.name.as_str());
    let name: String = name
        .chars()
        .map(|ch| {
            if matches!(ch, '/' | '\\') || ch.is_control() {
                '_'
            } else {
                ch
            }
        })
        .collect();
    let name = name.trim();
    let name = strip_nzb_extension(name).trim();
    if name.is_empty() || name == "." || name == ".." {
        "download".to_string()
    } else {
        name.to_string()
    }
}

/// InfiniDysk's priorities are SABnzbd's numbers. Nothing is sent for an
/// unset or unknown priority, which InfiniDysk takes as normal.
fn queue_priority(raw: Option<&str>) -> Option<&'static str> {
    match raw.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("force") => Some("2"),
        Some("very high" | "high") => Some("1"),
        Some("normal") => Some("0"),
        Some("low" | "very low") => Some("-1"),
        _ => None,
    }
}

#[derive(Debug)]
enum AddOutcome {
    /// The job is queued under this id.
    Accepted(String),
    /// InfiniDysk refused this NZB (HTTP 400). Sending it again gets the same
    /// answer.
    Rejected(String),
    /// The key was refused; nothing was queued.
    Auth(String),
    /// The request went out but its outcome is unknown.
    Ambiguous(AppError),
}

fn evaluate_add_reply(status: StatusCode, body: &[u8]) -> AddOutcome {
    if !status.is_success() {
        let detail = error_detail(body);
        return match PluginFailureReason::for_http_status(status) {
            PluginFailureReason::AuthFailed => {
                AddOutcome::Auth(format!("InfiniDysk refused the API key: {detail}"))
            }
            _ if status == StatusCode::BAD_REQUEST => {
                AddOutcome::Rejected(format!("InfiniDysk refused the NZB: {detail}"))
            }
            _ => AddOutcome::Ambiguous(AppError::DownloadSubmitAmbiguous(format!(
                "InfiniDysk answered HTTP {status} after the NZB was sent: {detail}"
            ))),
        };
    }
    let job_id = scryer_codec::json::from_slice::<Value>(body)
        .ok()
        .and_then(|json| {
            json.get("nzo_ids")
                .and_then(Value::as_array)
                .and_then(|ids| ids.first())
                .and_then(Value::as_str)
                .map(str::trim)
                // An id that is not a job id would fail every later lookup and
                // leave the download unobservable, so it counts as no answer.
                .filter(|id| is_job_id(id))
                .map(str::to_string)
        });
    match job_id {
        Some(job_id) => AddOutcome::Accepted(job_id),
        None => AddOutcome::Ambiguous(AppError::DownloadSubmitAmbiguous(
            "InfiniDysk accepted the NZB but its answer named no job id".to_string(),
        )),
    }
}

async fn read_add_reply(response: reqwest::Response) -> AppResult<(StatusCode, Vec<u8>)> {
    let status = response.status();
    let body = read_reply_bytes(response, MAX_REPLY_BYTES)
        .await
        .map_err(|error| {
            AppError::DownloadSubmitAmbiguous(format!(
                "InfiniDysk's answer to the add was lost: {error}"
            ))
        })?;
    Ok((status, body))
}

/// An add that failed in transport. A failure before the request left
/// queued nothing; anything later may have queued the job.
fn map_add_send_error(error: OutboundHttpError) -> AppError {
    match error {
        OutboundHttpError::Transport { source, .. } if source.is_connect() => {
            AppError::download_submit_unavailable(format!(
                "could not connect to InfiniDysk: {source}"
            ))
        }
        OutboundHttpError::Transport { source, .. } => AppError::DownloadSubmitAmbiguous(format!(
            "InfiniDysk's answer to the add was lost: {source}"
        )),
        other => map_outbound_error("add", other),
    }
}

fn map_outbound_error(operation: &str, error: OutboundHttpError) -> AppError {
    match error {
        OutboundHttpError::RateLimited(rate_limited) => {
            let retry_after = rate_limited.retry_after.filter(|delay| !delay.is_zero());
            AppError::rate_limited_temporary_unavailable(
                format!("InfiniDysk {operation} was rate limited"),
                retry_after,
                RateLimitCooldownAction::AlreadyRecorded,
            )
        }
        OutboundHttpError::DispatchRejected => AppError::canceled("outbound dispatch is closed"),
        OutboundHttpError::Transport { source, .. } => AppError::native_client_failed(
            PluginFailureReason::UpstreamUnavailable,
            format!("InfiniDysk {operation} failed: {source}"),
        ),
    }
}

async fn read_reply_bytes(response: reqwest::Response, limit: usize) -> Result<Vec<u8>, String> {
    match scryer_outbound_http::read_body_bounded(response, limit).await {
        Ok(bytes) => Ok(bytes),
        Err(scryer_outbound_http::BoundedBodyError::TooLarge { limit }) => {
            Err(format!("reply exceeded {limit} bytes"))
        }
        Err(scryer_outbound_http::BoundedBodyError::Read(error)) => Err(error.to_string()),
    }
}

/// A reply as JSON. A failing HTTP status is classified by the status alone;
/// InfiniDysk's error text only goes into the sentence.
async fn read_api_reply(
    operation: &str,
    response: reqwest::Response,
    limit: usize,
) -> AppResult<Value> {
    let status = response.status();
    let body = read_reply_bytes(response, limit).await.map_err(|error| {
        AppError::native_client_failed(
            PluginFailureReason::UpstreamUnavailable,
            format!("InfiniDysk {operation} reply could not be read: {error}"),
        )
    })?;
    if !status.is_success() {
        return Err(response_error(operation, status, &body));
    }
    let json: Value = scryer_codec::json::from_slice(&body).map_err(|error| {
        AppError::native_client_failed(
            PluginFailureReason::Permanent,
            format!("InfiniDysk {operation} did not answer with JSON: {error}"),
        )
    })?;
    if json.get("status") == Some(&Value::Bool(false)) {
        return Err(AppError::native_client_failed(
            PluginFailureReason::Permanent,
            format!("InfiniDysk {operation} failed: {}", error_detail(&body)),
        ));
    }
    Ok(json)
}

fn response_error(operation: &str, status: StatusCode, body: &[u8]) -> AppError {
    let reason = PluginFailureReason::for_http_status(status);
    let detail = error_detail(body);
    let message = if reason == PluginFailureReason::AuthFailed {
        format!("InfiniDysk refused the API key: {detail}")
    } else {
        format!("InfiniDysk {operation} answered HTTP {status}: {detail}")
    };
    AppError::native_client_failed(reason, message)
}

/// InfiniDysk's own words for a failure, for the sentence only.
fn error_detail(body: &[u8]) -> String {
    scryer_codec::json::from_slice::<Value>(body)
        .ok()
        .and_then(|json| {
            json.get("error")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .filter(|detail| !detail.trim().is_empty())
        .unwrap_or_else(|| String::from_utf8_lossy(body).chars().take(300).collect())
}

fn history_slots_from_response(json: &Value) -> AppResult<Vec<Value>> {
    let slots = json
        .get("history")
        .and_then(|history| history.get("slots"))
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| AppError::Repository("invalid InfiniDysk history response".into()))?;
    let mut seen = std::collections::HashSet::new();
    for slot in &slots {
        let Some(id) = slot_job_id(slot) else {
            return Err(AppError::Repository(
                "InfiniDysk history contains a row without a job id".into(),
            ));
        };
        if !seen.insert(id.to_ascii_lowercase()) {
            return Err(AppError::Repository(
                "InfiniDysk history names one job twice".into(),
            ));
        }
    }
    Ok(slots)
}

fn slot_job_id(slot: &Value) -> Option<&str> {
    slot.get("nzo_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
}

/// InfiniDysk job ids are UUIDs.
fn is_job_id(id: &str) -> bool {
    uuid::Uuid::try_parse(id.trim()).is_ok()
}

fn same_job_id(left: &str, right: &str) -> bool {
    match (
        uuid::Uuid::try_parse(left.trim()),
        uuid::Uuid::try_parse(right.trim()),
    ) {
        (Ok(left), Ok(right)) => left == right,
        _ => left.trim() == right.trim(),
    }
}

/// An id checked before it is sent in a mutation. InfiniDysk drops an id it
/// cannot parse, but reads `all` and `failed` as every job.
fn checked_job_id(id: &str) -> AppResult<&str> {
    let id = id.trim();
    if is_job_id(id) {
        Ok(id)
    } else {
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::ItemNotFound,
            format!("'{id}' is not an InfiniDysk job id"),
        ))
    }
}

fn slot_category(slot: &serde_json::Map<String, Value>) -> Option<String> {
    slot.get("cat")
        .or_else(|| slot.get("category"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "*")
        .map(str::to_string)
}

fn strip_nzb_extension(value: &str) -> &str {
    let cut = value.len().saturating_sub(4);
    match value.get(cut..) {
        Some(ext) if cut > 0 && ext.eq_ignore_ascii_case(".nzb") => &value[..cut],
        _ => value,
    }
}

/// The release name a job was queued under: the history's NZB file name
/// without the `.nzb` InfiniDysk appends. The job name beside it is cleaned
/// up for the file system and is not the release name.
fn release_name_from_slot(slot: &serde_json::Map<String, Value>) -> Option<String> {
    slot.get("nzb_name")
        .and_then(Value::as_str)
        .map(|value| strip_nzb_extension(value.trim()).trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// `H:MM:SS`, or `D:HH:MM:SS` from a day on.
fn time_left_seconds(raw: &str) -> Option<i64> {
    let parts: Vec<&str> = raw.trim().split(':').collect();
    if let [days, hours, minutes, seconds] = parts.as_slice() {
        let days = days.parse::<i64>().ok()?;
        let rest = parse_duration_seconds(&format!("{hours}:{minutes}:{seconds}"))?;
        return days.checked_mul(86_400)?.checked_add(rest);
    }
    parse_duration_seconds(raw)
}

fn queue_item_from_slot(slot: &Value, globally_paused: bool) -> Option<DownloadQueueItem> {
    let slot = slot.as_object()?;
    let id = slot
        .get("nzo_id")
        .and_then(Value::as_str)?
        .trim()
        .to_string();
    let status = slot.get("status").and_then(Value::as_str).unwrap_or("");
    let mut state = if status.eq_ignore_ascii_case("Downloading") {
        DownloadQueueState::Downloading
    } else if status.eq_ignore_ascii_case("Paused") {
        DownloadQueueState::Paused
    } else {
        DownloadQueueState::Queued
    };
    // A global pause holds jobs that have not started; one already importing
    // finishes.
    if globally_paused && state == DownloadQueueState::Queued {
        state = DownloadQueueState::Paused;
    }
    let progress_percent = slot
        .get("percentage")
        .and_then(|value| {
            value.as_u64().or_else(|| {
                value
                    .as_str()
                    .and_then(|raw| raw.trim().parse::<u64>().ok())
            })
        })
        .map(|percent| percent.min(100) as u8)
        .unwrap_or(0);
    let size_bytes = super::extract_f64_value(slot.get("mb")).and_then(size_to_bytes);
    let remaining_seconds = slot
        .get("timeleft")
        .and_then(Value::as_str)
        .and_then(time_left_seconds);
    Some(DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        attention_reason_code: None,
        id: id.clone(),
        title_id: None,
        episode_id: None,
        title_name: slot
            .get("filename")
            .and_then(Value::as_str)
            .unwrap_or("Unnamed download")
            .to_string(),
        facet: None,
        category: slot_category(slot),
        client_id: String::new(),
        client_name: String::new(),
        client_type: CLIENT_TYPE.to_string(),
        state,
        progress_percent,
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
        attention_required: false,
        attention_reason: None,
        download_client_item_id: id.clone(),
        download_id: Some(id),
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
        attention_declared_extent: None,
        attention_source_fault: None,
        seeding: None,
    })
}

/// InfiniDysk reports only `Completed` and `Failed` in history. A completed
/// job whose folder has gone from the mount is reported as failed, with the
/// reason in `fail_message`.
fn history_state(status: &str, fail_message: Option<&str>) -> (DownloadQueueState, Option<String>) {
    let fail_message = fail_message
        .map(str::trim)
        .filter(|message| !message.is_empty())
        .map(str::to_string);
    if status.eq_ignore_ascii_case("Completed") {
        (DownloadQueueState::Completed, None)
    } else if status.eq_ignore_ascii_case("Failed") {
        (DownloadQueueState::Failed, fail_message)
    } else if status.trim().is_empty() {
        (
            DownloadQueueState::Warning,
            Some("InfiniDysk history entry has no status".to_string()),
        )
    } else {
        (
            DownloadQueueState::Warning,
            Some(format!("Unrecognized InfiniDysk history status: {status}")),
        )
    }
}

fn history_item_from_slot(slot: &Value) -> Option<DownloadQueueItem> {
    let slot = slot.as_object()?;
    let id = slot
        .get("nzo_id")
        .and_then(Value::as_str)?
        .trim()
        .to_string();
    let status = slot.get("status").and_then(Value::as_str).unwrap_or("");
    let (state, attention_reason) =
        history_state(status, slot.get("fail_message").and_then(Value::as_str));
    // InfiniDysk's `completed` is the job's creation time.
    let created = extract_i64_value(slot.get("completed"));
    Some(DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: false,
        supports_resume: false,
        client_job_protocol: None,
        attention_reason_code: None,
        id: id.clone(),
        title_id: None,
        episode_id: None,
        title_name: slot
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Unnamed download")
            .to_string(),
        facet: None,
        category: slot_category(slot),
        client_id: String::new(),
        client_name: String::new(),
        client_type: CLIENT_TYPE.to_string(),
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
        size_bytes: extract_i64_value(slot.get("bytes")),
        downloaded_bytes: None,
        remaining_seconds: None,
        queued_at: created.map(|value| value.to_string()),
        last_updated_at: created.map(|value| value.to_string()),
        attention_required: state == DownloadQueueState::Failed,
        attention_reason,
        download_client_item_id: id.clone(),
        download_id: Some(id),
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
        attention_declared_extent: None,
        attention_source_fault: None,
        seeding: None,
    })
}

/// Completed jobs with their handoff folder: `storage` is the folder in
/// InfiniDysk's completed folder that holds the job's links or `.strm` files.
fn completed_downloads_from_slots(slots: &[Value], cutoff: Option<i64>) -> Vec<CompletedDownload> {
    slots
        .iter()
        .filter_map(|slot| {
            let slot = slot.as_object()?;
            let status = slot.get("status").and_then(Value::as_str).unwrap_or("");
            if !status.eq_ignore_ascii_case("Completed") {
                return None;
            }
            let id = slot
                .get("nzo_id")
                .and_then(Value::as_str)?
                .trim()
                .to_string();
            let created = extract_i64_value(slot.get("completed"));
            if let (Some(cutoff), Some(created)) = (cutoff, created)
                && created < cutoff
            {
                return None;
            }
            let dest_dir = slot
                .get("storage")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|dir| !dir.is_empty())?
                .to_string();
            Some(CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: CLIENT_TYPE.to_string(),
                client_id: String::new(),
                download_client_item_id: id.clone(),
                download_id: Some(id),
                name: slot
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("Unnamed download")
                    .to_string(),
                release_name: release_name_from_slot(slot),
                dest_dir,
                category: slot_category(slot),
                size_bytes: extract_i64_value(slot.get("bytes")),
                completed_at: created.and_then(|ts| DateTime::from_timestamp(ts, 0)),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            })
        })
        .collect()
}

fn api_url_for(base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    if base.ends_with("/api") {
        base.to_string()
    } else {
        format!("{base}/api")
    }
}

fn api_key_from_config(config: &Value) -> AppResult<String> {
    read_config_string(config, &["api_key", "apiKey", "apikey"]).ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::InfinidyskApiKeyRequired,
            "InfiniDysk requires an API key",
        )
    })
}

/// The API key from an unsaved configuration, for the connection test.
pub(crate) fn api_key_for_test(config: &Value) -> AppResult<String> {
    api_key_from_config(config)
}

fn join_root(base: &str, dir: &str) -> String {
    let dir = dir.trim().trim_end_matches('*');
    if dir.is_empty() {
        return String::new();
    }
    if std::path::Path::new(dir).is_absolute() || base.is_empty() {
        return dir.to_string();
    }
    format!(
        "{}/{}",
        base.trim_end_matches(['/', '\\']),
        dir.trim_start_matches(['/', '\\'])
    )
}

fn is_localhost_base_url(base_url: &str) -> Option<bool> {
    let parsed = reqwest::Url::parse(base_url).ok()?;
    let host = parsed.host_str()?;
    Some(matches!(
        host,
        "localhost" | "127.0.0.1" | "::1" | "[::1]" | "0.0.0.0" | "host.docker.internal"
    ))
}

#[cfg(test)]
#[path = "infinidysk_tests.rs"]
mod tests;
