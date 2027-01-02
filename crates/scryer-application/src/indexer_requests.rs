//! Per-request accounting for outbound indexer HTTP calls.
//!
//! Two numbers come out of one place here, and they mean different things:
//!
//! * the **dashboard** number ([`IndexerStatsTracker::record_api_request_sent_at`])
//!   counts requests Scryer *sent*. It is incremented before the response
//!   exists, so a timeout, a retry and a caps refresh all
//!   count exactly like a successful search page. It is the number an operator
//!   compares against the indexer's own quota page, so it must never depend on
//!   parsing what came back.
//! * the **metric** `scryer_indexer_api_requests_total` counts the same
//!   requests once each, labelled by what was asked (`call`) and what came back
//!   (`result`), for the breakdown a dashboard cannot carry.
//!
//! A challenge-solver POST made on an indexer's behalf counts as one request
//! to that indexer: the solver replays the request upstream and the indexer's
//! quota pays for it. The metric keeps it distinguishable under `call=solver`.

use std::sync::{Arc, Mutex};

use chrono::Utc;
use metrics::counter;

use crate::AppError;
use crate::indexer_errors::classify_indexer_http_response;
use crate::ports::{IndexerDispatchAdmission, IndexerStatsTracker};
use crate::types::{
    CapturedIndexerHttpResponse, IndexerErrorClassification, IndexerErrorOperation,
};

crate::reason_codes! {
    /// Every reason a refusal by an indexer's daily limit, counted over the UTC
    /// calendar day beside the monthly one, can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum IndexerDailyQuotaReason {
        /// The configured local daily request limit has been reached.
        RequestLimitReached => "INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED",
        /// The configured local daily grab limit has been reached.
        GrabLimitReached => "INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED",
        /// Durable daily usage could not be checked or recorded for an indexer that
        /// has only daily limits.
        AccountingUnavailable => "INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE",
        /// A configured daily request or grab limit is outside the supported range.
        ConfigurationInvalid => "INDEXER_DAILY_QUOTA_CONFIGURATION_INVALID",
    }
}

crate::reason_codes! {
    /// Every reason a refusal by an indexer's monthly limit can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum IndexerMonthlyQuotaReason {
        /// The configured local monthly request limit has been reached.
        RequestLimitReached => "INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED",
        /// The configured local monthly grab limit has been reached.
        GrabLimitReached => "INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED",
        /// Durable monthly usage could not be checked or recorded.
        AccountingUnavailable => "INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE",
        /// A configured monthly request or grab limit is outside the supported range.
        ConfigurationInvalid => "INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID",
    }
}

crate::reason_union! {
    /// The code of a refusal by an indexer's own usage limit, monthly or daily.
    pub enum IndexerUsageLimitReason {
        Monthly(IndexerMonthlyQuotaReason),
        Daily(IndexerDailyQuotaReason),
    }
}

/// Metric name for the per-request breakdown. Deliberately distinct from
/// `scryer_indexer_queries_total`, which counts *strategies* rather than HTTP
/// requests and stays as it is.
pub const INDEXER_API_REQUESTS_METRIC: &str = "scryer_indexer_api_requests_total";

/// `call` label for a request that carries no newznab `t=` function, such as a
/// Prowlarr JSON API call or a torrent-site scrape.
pub const CALL_OTHER: &str = "other";
/// `call` label for a POST to a challenge solver on an indexer's behalf. The
/// solver replays the request against the indexer, so it counts on the
/// dashboard as one indexer request; the label keeps it separable in the metric.
pub const CALL_SOLVER: &str = "solver";
/// An actual redirect hop outside the configured indexer origin.
pub const CALL_EXTERNAL_REDIRECT: &str = "external_redirect";

/// What came back for one sent request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexerRequestResult {
    /// 2xx with no newznab error document in the body.
    Success,
    /// A newznab `<error code=...>` document, or a non-2xx status; carries the
    /// snake_case classification so `result` reads the same way the indexer
    /// error history does.
    Classified(&'static str),
    /// A status the shared classifier does not name, e.g. `http_451`. The
    /// statuses it does name (401, 403, 404, 408, 429, 5xx…) arrive as
    /// [`Self::Classified`] so `result` reads the same way the indexer error
    /// history does.
    HttpStatus(u16),
    /// The request was sent but no response arrived: timeout, DNS failure,
    /// connection reset, response too large to accept.
    NoResponse,
    /// The operation was cancelled before the outcome was known.
    Cancelled,
    /// The tally was dropped with the outcome still pending. A non-zero count
    /// here means a code path returns without resolving its send.
    Unknown,
}

impl IndexerRequestResult {
    pub fn label(&self) -> String {
        match self {
            Self::Success => "success".to_string(),
            Self::Classified(label) => (*label).to_string(),
            Self::HttpStatus(status) => format!("http_{status}"),
            Self::NoResponse => "no_response".to_string(),
            Self::Cancelled => "cancelled".to_string(),
            Self::Unknown => "unknown".to_string(),
        }
    }

    /// Classify a response the way the indexer error history does, so a
    /// 200-with-`<error code=500>` reads as `newznab_request_limit_reached`
    /// rather than `success`.
    pub fn from_response(response: &CapturedIndexerHttpResponse) -> Self {
        match classify_indexer_http_response(response) {
            // The classifier answers `Unknown` for any status outside its
            // table. Carrying the status instead keeps that case readable and
            // leaves `unknown` to mean only "no outcome was ever recorded".
            Some(classified)
                if classified.classification == IndexerErrorClassification::Unknown
                    && !(200..300).contains(&response.status) =>
            {
                Self::HttpStatus(response.status)
            }
            Some(classified) => Self::Classified(classified.classification.as_str()),
            None if (200..300).contains(&response.status) => Self::Success,
            None => Self::HttpStatus(response.status),
        }
    }
}

/// The `call` label for a request URL: its newznab `t=` function when it has
/// one, else [`CALL_OTHER`]. Kept to a short allowlist so a malformed or
/// hostile `t=` cannot inflate metric cardinality.
pub fn newznab_call_label(url: &str) -> &'static str {
    let Some(query) = url.split_once('?').map(|(_, query)| query) else {
        return CALL_OTHER;
    };
    for pair in query.split('&') {
        let Some((name, value)) = pair.split_once('=') else {
            continue;
        };
        if !name.eq_ignore_ascii_case("t") {
            continue;
        }
        return match value.to_ascii_lowercase().as_str() {
            "caps" => "caps",
            "search" => "search",
            "tvsearch" => "tvsearch",
            "movie" => "movie",
            "music" => "music",
            "book" => "book",
            "get" => "get",
            "details" => "details",
            "getnfo" => "getnfo",
            "cart" => "cart",
            "register" => "register",
            _ => CALL_OTHER,
        };
    }
    CALL_OTHER
}

/// Counts outbound requests for one indexer operation.
///
/// Create one per logical transport call, then pair every send with its
/// outcome:
///
/// ```ignore
/// let tally = IndexerRequestTally::new(id, name, operation, stats);
/// if tally.try_note_sent_async(&url).await { // dashboard += 1, outcome pending
///     let response = client.send().await;    // ...
///     tally.note_response(&captured);        // metric += 1, pending resolved
/// }
/// ```
///
/// A send that is refused returns false and must not leave the process; the
/// refusal is available from [`Self::take_dispatch_error`]. Async code uses the
/// `_async` methods. The `_blocking` methods are for dedicated OS threads only,
/// because admitting against a monthly limit may wait on the database.
///
/// Sends may outnumber resolutions when a transport retries internally. The
/// terminal result applies only to the last send; earlier attempts are emitted
/// as `unknown` unless their individual outcome was captured at the boundary.
pub struct IndexerRequestTally {
    indexer_id: String,
    indexer_name: String,
    operation: IndexerErrorOperation,
    stats: Arc<dyn IndexerStatsTracker>,
    indexer_origin: Option<String>,
    pending: Mutex<Vec<&'static str>>,
    dispatch_error: Mutex<Option<AppError>>,
}

impl IndexerRequestTally {
    pub fn new(
        indexer_id: String,
        indexer_name: String,
        operation: IndexerErrorOperation,
        stats: Arc<dyn IndexerStatsTracker>,
    ) -> Self {
        Self {
            indexer_id,
            indexer_name,
            operation,
            stats,
            indexer_origin: None,
            pending: Mutex::new(Vec::new()),
            dispatch_error: Mutex::new(None),
        }
    }

    /// Restricts dashboard quota counting to dispatches that stay on this
    /// indexer's origin. Other actual hops remain auxiliary metric samples.
    pub fn with_indexer_origin(mut self, origin: &str) -> Self {
        self.indexer_origin = url::Url::parse(origin)
            .ok()
            .map(|url| url.origin().ascii_serialization())
            .filter(|origin| origin != "null");
        self
    }

    /// One request is about to leave for `url`. Admits it and counts it on the
    /// dashboard immediately: whatever happens next, the indexer has been
    /// asked. Local quota failures are retained for the transport boundary to return
    /// as typed application errors rather than provider failures.
    pub async fn try_note_sent_async(&self, url: &str) -> bool {
        if self.is_off_indexer_origin(url) {
            return self.try_note_auxiliary_sent_call(CALL_EXTERNAL_REDIRECT);
        }
        self.try_note_sent_call_async(newznab_call_label(url)).await
    }

    /// Blocking counterpart for dedicated plugin HTTP worker threads only.
    pub fn try_note_sent_blocking(&self, url: &str) -> bool {
        if self.is_off_indexer_origin(url) {
            return self.try_note_auxiliary_sent_call(CALL_EXTERNAL_REDIRECT);
        }
        self.try_note_sent_call_blocking(newznab_call_label(url))
    }

    /// As [`Self::try_note_sent_async`], for a request whose `call` label is
    /// not derived from a newznab URL.
    pub async fn try_note_sent_call_async(&self, call: &'static str) -> bool {
        let _admission = match self.try_admit_dispatch() {
            Ok(admission) => admission,
            Err(()) => return false,
        };
        if crate::indexer_error_history_is_persistable(&self.indexer_id) {
            let dispatched_at = Utc::now();
            if let Err(error) = self
                .stats
                .admit_monthly_request(&self.indexer_id, dispatched_at)
                .await
            {
                self.store_dispatch_error(error);
                return false;
            }
            self.stats.record_api_request_sent_at(
                &self.indexer_id,
                &self.indexer_name,
                dispatched_at,
            );
        }
        self.note_pending(call);
        true
    }

    /// Whether `url` is off this tally's indexer origin, so a hop to it is an
    /// auxiliary sample rather than a request against the indexer.
    fn is_off_indexer_origin(&self, url: &str) -> bool {
        self.indexer_origin.as_ref().is_some_and(|origin| {
            url::Url::parse(url).map_or_default(|url| url.origin().ascii_serialization() != *origin)
        })
    }

    /// Admit a probe: an attempt on an address the indexer did not advertise,
    /// which may reach nothing at all. `indexer_url` is the probed address when
    /// the probe is against the indexer itself. Such a probe takes its monthly
    /// request slot here, before it leaves, so an indexer at its limit is never
    /// probed; a refusal is available from [`Self::take_dispatch_error`]. The
    /// dashboard does not count it here. The caller reports it with
    /// [`Self::note_probe_reached`] or [`Self::note_auxiliary_probe_reached`]
    /// unless no connection was made.
    pub async fn try_admit_probe_async(&self, indexer_url: Option<&str>) -> bool {
        let _admission = match self.try_admit_dispatch() {
            Ok(admission) => admission,
            Err(()) => return false,
        };
        if indexer_url.is_some_and(|url| !self.is_off_indexer_origin(url))
            && crate::indexer_error_history_is_persistable(&self.indexer_id)
            && let Err(error) = self
                .stats
                .admit_monthly_request(&self.indexer_id, Utc::now())
                .await
        {
            self.store_dispatch_error(error);
            return false;
        }
        true
    }

    /// An admitted probe of `url` got as far as a connection, so the indexer
    /// was asked. Counts it on the dashboard the way
    /// [`Self::try_note_sent_async`] counts a send; its monthly slot was taken
    /// when it was admitted.
    pub fn note_probe_reached(&self, url: &str) {
        if self.is_off_indexer_origin(url) {
            return self.note_pending(CALL_EXTERNAL_REDIRECT);
        }
        if crate::indexer_error_history_is_persistable(&self.indexer_id) {
            self.stats
                .record_api_request_sent_at(&self.indexer_id, &self.indexer_name, Utc::now());
        }
        self.note_pending(newznab_call_label(url));
    }

    /// As [`Self::note_probe_reached`], for a probe that is not against the
    /// indexer's own quota.
    pub fn note_auxiliary_probe_reached(&self, call: &'static str) {
        self.note_pending(call);
    }

    /// Explicit blocking path for dedicated plugin HTTP worker threads.
    pub fn try_note_sent_call_blocking(&self, call: &'static str) -> bool {
        let _admission = match self.try_admit_dispatch() {
            Ok(admission) => admission,
            Err(()) => return false,
        };
        if crate::indexer_error_history_is_persistable(&self.indexer_id) {
            let dispatched_at = Utc::now();
            if let Err(error) = self
                .stats
                .admit_monthly_request_blocking(&self.indexer_id, dispatched_at)
            {
                self.store_dispatch_error(error);
                return false;
            }
            self.stats.record_api_request_sent_at(
                &self.indexer_id,
                &self.indexer_name,
                dispatched_at,
            );
        }
        self.note_pending(call);
        true
    }

    pub fn take_dispatch_error(&self) -> Option<AppError> {
        self.dispatch_error
            .lock()
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "recovering poisoned indexer dispatch error capture");
                error.into_inner()
            })
            .take()
    }

    fn store_dispatch_error(&self, error: AppError) {
        *self.dispatch_error.lock().unwrap_or_else(|error| {
            tracing::warn!(%error, "recovering poisoned indexer dispatch error capture");
            error.into_inner()
        }) = Some(error);
    }

    /// Admit and record an actual outbound transport hop that is associated
    /// with this operation but not the indexer's own quota, such as an external
    /// redirect destination. It participates in shutdown admission and metric
    /// accounting without incrementing the dashboard's indexer request total.
    pub fn try_note_auxiliary_sent_call(&self, call: &'static str) -> bool {
        let _admission = match self.try_admit_dispatch() {
            Ok(admission) => admission,
            Err(()) => return false,
        };
        self.note_pending(call);
        true
    }

    fn try_admit_dispatch(&self) -> Result<Option<IndexerDispatchAdmission>, ()> {
        // The concrete durable tracker closes this gate before its final drain.
        // Keep the admission through the synchronous accounting callback; the
        // surrounding transport owns the immediate send handoff.
        match self.stats.dispatch_gate() {
            Some(gate) => gate.admit().map(Some).ok_or(()),
            None => Ok(None),
        }
    }

    fn note_pending(&self, call: &'static str) {
        if let Ok(mut pending) = self.pending.lock() {
            pending.push(call);
        }
    }

    /// Resolve the most recent pending send with `result`. Earlier unresolved
    /// attempts are emitted as `unknown`, avoiding a false claim that every
    /// retry received the terminal response.
    pub fn note_result(&self, result: IndexerRequestResult) {
        let pending = match self.pending.lock() {
            Ok(mut pending) => std::mem::take(&mut *pending),
            Err(_) => return,
        };
        let Some((last_call, earlier_calls)) = pending.split_last() else {
            return;
        };
        for call in earlier_calls {
            counter!(
                INDEXER_API_REQUESTS_METRIC,
                "indexer" => self.indexer_name.clone(),
                "operation" => self.operation.as_str(),
                "call" => *call,
                "result" => IndexerRequestResult::Unknown.label(),
            )
            .increment(1);
        }
        counter!(
            INDEXER_API_REQUESTS_METRIC,
            "indexer" => self.indexer_name.clone(),
            "operation" => self.operation.as_str(),
            "call" => *last_call,
            "result" => result.label(),
        )
        .increment(1);
    }

    /// Resolve every pending send with the outcome carried by `response`.
    pub fn note_response(&self, response: &CapturedIndexerHttpResponse) {
        self.note_result(IndexerRequestResult::from_response(response));
    }

    #[cfg(test)]
    fn pending_len(&self) -> usize {
        self.pending.lock().map_or_default(|pending| pending.len())
    }
}

impl Drop for IndexerRequestTally {
    fn drop(&mut self) {
        // A send that returned through `?` without an explicit outcome is still
        // a request the indexer served. Emitting it as `unknown` keeps the
        // metric total equal to the dashboard total and makes the gap findable.
        self.note_result(IndexerRequestResult::Unknown);
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;
    use crate::AppResult;
    use crate::ports::IndexerDispatchGate;
    use crate::types::IndexerQueryStats;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[derive(Default)]
    struct CountingTracker {
        sent: AtomicU32,
        dispatch_gate: Option<IndexerDispatchGate>,
        monthly_limit_reached: bool,
    }

    impl CountingTracker {
        fn admit(&self) -> AppResult<()> {
            if self.monthly_limit_reached {
                return Err(AppError::validation_refused(
                    IndexerMonthlyQuotaReason::RequestLimitReached,
                    "monthly request limit reached",
                ));
            }
            Ok(())
        }
    }

    impl IndexerStatsTracker for CountingTracker {
        fn dispatch_gate(&self) -> Option<IndexerDispatchGate> {
            self.dispatch_gate.clone()
        }
        fn admit_monthly_request<'a>(
            &'a self,
            _indexer_id: &'a str,
            _at: chrono::DateTime<Utc>,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = AppResult<()>> + Send + 'a>>
        {
            Box::pin(std::future::ready(self.admit()))
        }
        fn admit_monthly_request_blocking(
            &self,
            _indexer_id: &str,
            _at: chrono::DateTime<Utc>,
        ) -> AppResult<()> {
            self.admit()
        }
        fn record_query(&self, _indexer_id: &str, _indexer_name: &str, _success: bool) {}
        fn record_grab(&self, _indexer_id: &str, _indexer_name: &str) {}
        fn record_api_limits(
            &self,
            _indexer_id: &str,
            _api_current: Option<u32>,
            _api_max: Option<u32>,
            _grab_current: Option<u32>,
            _grab_max: Option<u32>,
        ) {
        }
        fn record_api_request_sent(&self, _indexer_id: &str, _indexer_name: &str) {
            self.sent.fetch_add(1, Ordering::Relaxed);
        }
        fn all_stats(&self) -> Vec<IndexerQueryStats> {
            Vec::new()
        }
    }

    fn tally(stats: Arc<CountingTracker>) -> IndexerRequestTally {
        IndexerRequestTally::new(
            "idx-1".to_string(),
            "Indexer One".to_string(),
            IndexerErrorOperation::AutomaticSearch,
            stats,
        )
    }

    fn response(status: u16, body: &str) -> CapturedIndexerHttpResponse {
        CapturedIndexerHttpResponse {
            status,
            headers: Vec::new(),
            body: body.as_bytes().to_vec().into(),
        }
    }

    #[tokio::test]
    async fn a_probe_counts_only_once_it_is_reported_as_reached() {
        const PROBED: &str = "https://indexer.test/api?t=get&id=1";
        let stats = Arc::new(CountingTracker::default());
        let tally = tally(Arc::clone(&stats));
        assert!(tally.try_admit_probe_async(Some(PROBED)).await);
        assert_eq!(stats.sent.load(Ordering::Relaxed), 0);
        assert_eq!(tally.pending_len(), 0);
        // With nothing pending, an outcome has nothing to resolve.
        tally.note_result(IndexerRequestResult::NoResponse);
        assert_eq!(stats.sent.load(Ordering::Relaxed), 0);

        assert!(tally.try_admit_probe_async(Some(PROBED)).await);
        tally.note_probe_reached(PROBED);
        assert_eq!(stats.sent.load(Ordering::Relaxed), 1);
        assert_eq!(tally.pending_len(), 1);
    }

    #[tokio::test]
    async fn a_probe_of_an_indexer_at_its_monthly_limit_is_refused_before_it_leaves() {
        let stats = Arc::new(CountingTracker {
            monthly_limit_reached: true,
            ..Default::default()
        });
        let tally = tally(Arc::clone(&stats));

        assert!(
            !tally
                .try_admit_probe_async(Some("https://indexer.test/api?t=get&id=1"))
                .await
        );
        let refusal = tally.take_dispatch_error().expect("refusal is retained");
        assert_eq!(
            refusal
                .validation_reason()
                .and_then(IndexerMonthlyQuotaReason::parse),
            Some(IndexerMonthlyQuotaReason::RequestLimitReached)
        );
        // A probe that is not against the indexer takes no monthly slot.
        assert!(tally.try_admit_probe_async(None).await);
        assert_eq!(stats.sent.load(Ordering::Relaxed), 0);
        assert_eq!(tally.pending_len(), 0);
    }

    #[test]
    fn every_send_counts_on_the_dashboard_even_without_a_response() {
        let stats = Arc::new(CountingTracker::default());
        let tally = tally(Arc::clone(&stats));
        assert!(tally.try_note_sent_blocking("https://indexer.test/api?t=tvsearch&q=x"));
        assert!(tally.try_note_sent_blocking("https://indexer.test/api?t=tvsearch&q=x"));
        assert_eq!(stats.sent.load(Ordering::Relaxed), 2);
        assert_eq!(tally.pending_len(), 2);

        // A retried timeout resolves both attempts at once.
        tally.note_result(IndexerRequestResult::NoResponse);
        assert_eq!(tally.pending_len(), 0);
    }

    #[test]
    fn closed_dispatch_gate_rejects_without_counting() {
        let gate = IndexerDispatchGate::default();
        gate.close();
        let stats = Arc::new(CountingTracker {
            dispatch_gate: Some(gate),
            ..Default::default()
        });
        let tally = tally(Arc::clone(&stats));

        assert!(!tally.try_note_sent_blocking("https://indexer.test/api?t=tvsearch&q=x"));
        assert_eq!(stats.sent.load(Ordering::Relaxed), 0);
        assert_eq!(tally.pending_len(), 0);
    }

    #[tokio::test]
    async fn a_monthly_limit_refusal_stops_the_send_and_keeps_its_reason() {
        let stats = Arc::new(CountingTracker {
            monthly_limit_reached: true,
            ..Default::default()
        });
        let tally = tally(Arc::clone(&stats));

        assert!(
            !tally
                .try_note_sent_async("https://indexer.test/api?t=tvsearch&q=x")
                .await
        );
        assert!(!tally.try_note_sent_call_blocking(CALL_SOLVER));

        // A refused send is not a request the indexer served.
        assert_eq!(stats.sent.load(Ordering::Relaxed), 0);
        assert_eq!(tally.pending_len(), 0);
        let refusal = tally.take_dispatch_error().expect("refusal is retained");
        assert_eq!(
            refusal
                .validation_reason()
                .and_then(IndexerMonthlyQuotaReason::parse),
            Some(IndexerMonthlyQuotaReason::RequestLimitReached)
        );
    }

    #[test]
    fn closed_dispatch_gate_rejects_auxiliary_transport_hops() {
        let gate = IndexerDispatchGate::default();
        gate.close();
        let stats = Arc::new(CountingTracker {
            dispatch_gate: Some(gate),
            ..Default::default()
        });
        let tally = tally(Arc::clone(&stats));

        assert!(!tally.try_note_auxiliary_sent_call("external_redirect"));
        assert_eq!(stats.sent.load(Ordering::Relaxed), 0);
        assert_eq!(tally.pending_len(), 0);
    }

    #[test]
    fn solver_dispatch_counts_as_one_indexer_request() {
        let stats = Arc::new(CountingTracker::default());
        let tally = tally(Arc::clone(&stats)).with_indexer_origin("https://indexer.test/api");
        // The POST leaves for the solver's origin, not the indexer's, but the
        // solver replays it upstream, so the indexer's quota pays for it.
        assert!(tally.try_note_sent_call_blocking(CALL_SOLVER));
        assert_eq!(stats.sent.load(Ordering::Relaxed), 1);
        assert_eq!(tally.pending_len(), 1);
    }

    #[test]
    fn external_redirect_is_gated_but_not_counted_as_indexer_quota() {
        let stats = Arc::new(CountingTracker::default());
        let tally = tally(Arc::clone(&stats)).with_indexer_origin("https://indexer.test/api");

        assert!(tally.try_note_sent_blocking("https://cdn.example.test/download"));
        assert_eq!(stats.sent.load(Ordering::Relaxed), 0);
        assert_eq!(tally.pending_len(), 1);
    }

    #[test]
    fn a_newznab_error_document_on_http_200_is_not_a_success() {
        let limit_reached = response(
            200,
            r#"<?xml version="1.0"?><error code="500" description="Request limit reached"/>"#,
        );
        assert_eq!(
            IndexerRequestResult::from_response(&limit_reached),
            IndexerRequestResult::Classified("newznab_request_limit_reached")
        );
        assert_eq!(
            IndexerRequestResult::from_response(&limit_reached).label(),
            "newznab_request_limit_reached"
        );
    }

    #[test]
    fn plain_statuses_and_transport_failures_get_their_own_labels() {
        assert_eq!(
            IndexerRequestResult::from_response(&response(200, "<rss/>")),
            IndexerRequestResult::Success
        );
        // Statuses the shared classifier names keep that name, so a Grafana
        // panel and the indexer error history agree on what happened.
        assert_eq!(
            IndexerRequestResult::from_response(&response(503, "")).label(),
            "http_server_error"
        );
        assert_eq!(
            IndexerRequestResult::from_response(&response(429, "")).label(),
            "http_rate_limited"
        );
        // Anything it does not name falls back to the bare status.
        assert_eq!(
            IndexerRequestResult::from_response(&response(451, "")).label(),
            "http_451"
        );
        assert_eq!(IndexerRequestResult::NoResponse.label(), "no_response");
    }

    #[test]
    fn call_labels_come_from_the_newznab_function_and_stay_bounded() {
        assert_eq!(
            newznab_call_label("https://indexer.test/api?t=caps&apikey=x"),
            "caps"
        );
        assert_eq!(
            newznab_call_label("https://indexer.test/api?apikey=x&t=TVSEARCH&q=y"),
            "tvsearch"
        );
        assert_eq!(newznab_call_label("https://indexer.test/rss"), CALL_OTHER);
        assert_eq!(
            newznab_call_label("https://indexer.test/api?t=../../etc/passwd"),
            CALL_OTHER,
            "an unrecognised t= must not become a metric label"
        );
    }

    #[test]
    fn dropping_with_an_unresolved_send_still_accounts_for_it() {
        let stats = Arc::new(CountingTracker::default());
        {
            let tally = tally(Arc::clone(&stats));
            assert!(tally.try_note_sent_call_blocking(CALL_SOLVER));
            // Dropped without an outcome, as an early `?` return would.
        }
        assert_eq!(stats.sent.load(Ordering::Relaxed), 1);
    }
}
