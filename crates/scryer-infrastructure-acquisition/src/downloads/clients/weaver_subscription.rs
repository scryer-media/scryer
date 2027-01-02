//! WebSocket subscription bridge for the Weaver download client.
//!
//! Connects to Weaver's GraphQL WebSocket endpoint using the `graphql-ws`
//! protocol and receives real-time job snapshots. These are mapped to
//! scryer's `DownloadQueueItem` and fed into scryer's tracked-download
//! runtime.
//!
//! If the WebSocket connection fails repeatedly, the bridge automatically
//! falls back to GraphQL HTTP polling so the UI stays up-to-date. When the
//! WebSocket reconnects the poller is stopped and real-time push resumes.

use std::collections::{HashMap, HashSet};

use futures_util::{SinkExt, StreamExt};
use scryer_application::{
    AppResult, DownloadClient, DownloadClientRemotePathMapping,
    apply_remote_path_mappings_to_completed_download, parse_download_client_remote_path_mappings,
    tracked_downloads::{
        TrackedDownloadSnapshotIngestHandle, TrackedDownloadSnapshotScope,
        TrackedDownloadSnapshotUpdate,
    },
    weaver_link::WeaverLinks,
};
use scryer_domain::{CompletedDownload, DownloadClientConfig, DownloadQueueItem};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::{ClientRequestBuilder, Message, Utf8Bytes};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

use super::weaver::{
    WeaverCredential, WeaverDocuments, WeaverDownloadClient, WeaverErrorCode, WeaverProtocol,
    WeaverQueueItem, WeaverQueueState, WeaverTorrent, weaver_item_to_queue_item,
    weaver_torrent_to_completed_download,
};
use crate::graphql::weaver as graphql_docs;

#[path = "weaver_subscription_frame.rs"]
mod frame;
use frame::{SubscriptionId, WsFrameType};

/// `torrentRowUpdates` takes at most this many ids. Torrents past it are
/// still read by every snapshot, event and reconcile tick; only their pushed
/// seeding numbers wait for those.
const TORRENT_ROW_UPDATES_MAX_IDS: usize = 500;
const TORRENT_ROWS_SUBSCRIPTION_ID: &str = "torrents";

const QUEUE_SNAPSHOTS_QUERY: &str = r#"
    subscription {
        queueSnapshots {
            items {
                id
                name
                originalTitle
                state
                error
                progressPercent
                totalBytes
                downloadedBytes
                failedBytes
                health
                category
                outputDir
                createdAt
                clientRequestId
                attributes { key value }
                attention { code message }
            }
            latestCursor
        }
    }
"#;

const QUEUE_EVENTS_QUERY: &str = r#"
    subscription($after: String) {
        queueEvents(after: $after) {
            cursor
            kind
            itemId
            item {
                id
                name
                originalTitle
                state
                error
                progressPercent
                totalBytes
                downloadedBytes
                failedBytes
                health
                category
                outputDir
                createdAt
                clientRequestId
                attributes { key value }
                attention { code message }
            }
        }
    }
"#;

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueueSnapshotPayload {
    items: Vec<WeaverQueueItem>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueueEventPayload {
    cursor: String,
    kind: WeaverQueueEventKind,
    #[serde(default)]
    item_id: Option<u64>,
    item: Option<WeaverQueueItem>,
}

/// What one Weaver queue event reports, as Weaver's `QueueEventKind` names it.
/// A kind this build does not know reads as `Unknown` and is handled like a
/// change to the item it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum WeaverQueueEventKind {
    /// A job was added to the queue.
    ItemCreated,
    /// A job changed state.
    ItemStateChanged,
    /// A job made progress.
    ItemProgress,
    /// A job needs attention.
    ItemAttention,
    /// A job finished.
    ItemCompleted,
    /// A job left the queue; the event may carry only its id.
    ItemRemoved,
    /// The global state changed, or many jobs changed at once.
    GlobalStateChanged,
    /// A kind newer than this build.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct TorrentRowUpdatePayload {
    #[serde(default)]
    torrents: Vec<WeaverTorrent>,
    #[serde(default)]
    removed_ids: Vec<u64>,
}

/// The bounds on one subscription message. A queue snapshot carries every
/// job in Weaver's live queue at about 0.75 KiB per job as selected here, so
/// 10,000 queued jobs make a 7.5 MiB message; tungstenite's own 16 MiB frame
/// cap would refuse a queue past about 22,000 jobs. A message may be as
/// large as a listing reply and no larger: the JSON decoder's own cap, about
/// 350,000 jobs. Frames get the same cap so a server that sends a snapshot
/// as one frame is not refused below it. The buffers grow with what arrives;
/// nothing is reserved up front.
fn subscription_socket_config() -> tokio_tungstenite::tungstenite::protocol::WebSocketConfig {
    let max = scryer_codec::json::Limits::DEFAULT.max_bytes;
    tokio_tungstenite::tungstenite::protocol::WebSocketConfig::default()
        .max_message_size(Some(max))
        .max_frame_size(Some(max))
}

/// Messages longer than this are decoded off the async runtime. Every frame
/// but a snapshot of a large queue sits below it.
const OFF_RUNTIME_FRAME_BYTES: usize = 64 * 1024;

/// Number of consecutive WebSocket failures before falling back to HTTP polling.
const POLL_FALLBACK_THRESHOLD: u32 = 3;

/// Interval between HTTP polls when in fallback mode (seconds).
const POLL_FALLBACK_INTERVAL_SECS: u64 = 2;
const POLL_FALLBACK_RECENT_ACTIVITY_LIMIT: usize = 100;

/// Interval for the always-on reconciliation poll that runs alongside the
/// WebSocket subscription (seconds).
///
/// The subscription is the bridge's ONLY realtime source, and when it is
/// active the generic download queue poller excludes Weaver entirely (the
/// bridge supervisor marks it bridge-covered). A dropped
/// `ITEM_COMPLETED` — Weaver's replay evict/consume race, or any gap while the
/// socket looked healthy — therefore used to be unrecoverable: the tracked
/// download sat at Downloading forever, the import never ran, the wanted item
/// stayed unfilled, and the acquisition sweep re-grabbed the same release only
/// for Weaver to reject the re-submission as DUPLICATE_BLOCKED. The 2s HTTP
/// fallback never engaged because it only starts after consecutive CONNECT
/// failures — a lossy-but-connected socket kept it off.
///
/// This reconcile loop runs for the bridge's whole lifetime and republishes
/// queue + recent history as a DELTA snapshot (upsert-only, never prunes), so
/// it cannot fight the live event stream — it only backfills whatever the
/// stream lost. Override via `SCRYER_WEAVER_BRIDGE_RECONCILE_INTERVAL_SECS`;
/// `0` disables it.
///
/// This loop is the *only* net under a bridged Weaver. The application used to
/// run a second, tracked-runtime sweep over the same history for the same
/// reason; two nets over one source cost twice the traffic and healed nothing
/// extra, so the sweep was removed and this loop inherited the whole job the
/// 2026-08-01 completion-swallow RCA describes: a completion whose event the
/// stream dropped is healed here, on the next reconcile, and nowhere else.
/// A minute is the cadence for that: healing is measured against the import
/// that follows it, not against the socket.
const BRIDGE_RECONCILE_INTERVAL_SECS: u64 = 60;
const BRIDGE_RECONCILE_INTERVAL_ENV: &str = "SCRYER_WEAVER_BRIDGE_RECONCILE_INTERVAL_SECS";

fn bridge_reconcile_interval() -> Option<std::time::Duration> {
    parse_bridge_reconcile_interval(std::env::var(BRIDGE_RECONCILE_INTERVAL_ENV).ok().as_deref())
}

/// Absent and unparseable both keep the shipped cadence; `0` disables the loop
/// outright, which is the only way to run a bridged Weaver with no net at all.
fn parse_bridge_reconcile_interval(raw: Option<&str>) -> Option<std::time::Duration> {
    let secs = raw
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .unwrap_or(BRIDGE_RECONCILE_INTERVAL_SECS);
    if secs == 0 {
        None
    } else {
        Some(std::time::Duration::from_secs(secs))
    }
}

#[derive(Clone)]
pub struct WeaverSubscriptionBridgeClient {
    client_id: String,
    client_name: String,
    client_type: String,
    ws_url: String,
    download_client: WeaverDownloadClient,
    remote_path_mappings: Option<Vec<DownloadClientRemotePathMapping>>,
}

impl WeaverSubscriptionBridgeClient {
    pub fn from_config(config: &DownloadClientConfig) -> AppResult<Self> {
        Self::from_config_with_proxy(config, None)
    }

    /// Build a bridge client whose HTTP polling fallback egresses through the
    /// operator's assigned proxy.
    ///
    /// The subscription itself is a `graphql-ws` WebSocket dialled outside
    /// reqwest, so no proxy applies to it. The fallback is ordinary HTTP and
    /// does honour the assignment; a proxy that cannot produce a client (a
    /// tunnel, today) fails here, which makes the client un-bridgeable and
    /// leaves the router's own proxied polling in charge.
    pub fn from_config_with_proxy(
        config: &DownloadClientConfig,
        proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<Self> {
        let http_client = super::native_download_client_http_client(&config.name, proxy_config)?;
        let download_client =
            WeaverDownloadClient::from_config(config)?.with_http_client(http_client);
        let remote_path_mappings =
            match parse_download_client_remote_path_mappings(&config.config_json) {
                Ok(mappings) => Some(mappings),
                Err(error) => {
                    warn!(
                        client_id = %config.id,
                        client = %config.name,
                        error = %error,
                        "failed to parse remote path mappings for weaver subscription bridge"
                    );
                    None
                }
            };
        Ok(Self {
            client_id: config.id.clone(),
            client_name: config.name.clone(),
            client_type: config.client_type.clone(),
            ws_url: download_client.ws_url(),
            download_client,
            remote_path_mappings,
        })
    }

    /// Use the link this client has among `links`, if any.
    pub fn linked_through(
        mut self,
        links: &WeaverLinks,
        proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<Self> {
        self.download_client =
            self.download_client
                .linked_through(links, &self.client_id, proxy_config)?;
        Ok(self)
    }

    fn stamp_queue_item(&self, item: &mut DownloadQueueItem) {
        item.client_id.clone_from(&self.client_id);
        item.client_name.clone_from(&self.client_name);
        item.client_type.clone_from(&self.client_type);
    }

    fn map_queue_item(&self, job: &WeaverQueueItem) -> DownloadQueueItem {
        let mut item = weaver_item_to_queue_item(job);
        self.stamp_queue_item(&mut item);
        item
    }

    fn stamp_completed_download(&self, item: &mut CompletedDownload) {
        item.client_id.clone_from(&self.client_id);
        item.client_type.clone_from(&self.client_type);
        if let Some(mappings) = self.remote_path_mappings.as_deref() {
            apply_remote_path_mappings_to_completed_download(item, mappings);
        }
    }
}

/// Start a WebSocket subscription bridge to Weaver.
///
/// This replaces generic HTTP queue polling when Weaver is the active download
/// client. It connects to Weaver's queue subscriptions and:
///
/// 1. Maps incoming job snapshots to `Vec<DownloadQueueItem>`
/// 2. Looks up exact completed-download rows when Weaver reports completion
/// 3. Feeds observations into Scryer's tracked-download runtime
///
/// Reconnects automatically on disconnect with exponential backoff.
/// After [`POLL_FALLBACK_THRESHOLD`] consecutive failures the bridge starts
/// a GraphQL HTTP polling loop so that download-queue data keeps flowing to
/// the UI. When the WebSocket reconnects the poller is stopped automatically.
pub async fn start_weaver_subscription_bridge(
    token: CancellationToken,
    bridge_client: WeaverSubscriptionBridgeClient,
    ingest: TrackedDownloadSnapshotIngestHandle,
) {
    let mut backoff_secs: u64 = 5;
    let max_backoff: u64 = 60;
    let mut consecutive_failures: u32 = 0;
    let mut stream_state = BridgeStreamState::default();
    // Token used to stop fallback polling when WS reconnects.
    let mut poll_cancel: Option<CancellationToken> = None;

    // Loss-tolerance reconcile: runs for the bridge's whole lifetime,
    // independent of WebSocket health, and dies with the bridge token.
    if let Some(interval_duration) = bridge_reconcile_interval() {
        info!(
            interval_secs = interval_duration.as_secs(),
            "starting weaver reconcile loop (subscription loss tolerance)"
        );
        tokio::spawn(run_reconcile_loop(
            bridge_client.clone(),
            ingest.clone(),
            token.child_token(),
            interval_duration,
        ));
    }

    loop {
        if token.is_cancelled() {
            info!("weaver subscription bridge shutting down");
            return;
        }

        info!(
            url = bridge_client.ws_url.as_str(),
            client_id = bridge_client.client_id.as_str(),
            "connecting to weaver WebSocket"
        );

        match run_subscription(&bridge_client, &ingest, &token, &mut stream_state).await {
            SubscriptionOutcome::Shutdown => {
                stop_fallback_poller(&mut poll_cancel);
                info!("weaver subscription bridge stopped cleanly");
                return;
            }
            SubscriptionOutcome::ConnectError(error) => {
                consecutive_failures += 1;
                warn!(
                    error = %error,
                    backoff_secs,
                    consecutive_failures,
                    "weaver WebSocket connect failed; retrying"
                );

                // Start fallback polling after repeated connect failures.
                if consecutive_failures >= POLL_FALLBACK_THRESHOLD && poll_cancel.is_none() {
                    info!("weaver WebSocket unreliable — starting GraphQL HTTP polling fallback");
                    let poll_token = token.child_token();
                    poll_cancel = Some(poll_token.clone());
                    tokio::spawn(run_fallback_poller(
                        bridge_client.clone(),
                        ingest.clone(),
                        poll_token,
                    ));
                }
            }
            SubscriptionOutcome::Disconnected(error) => {
                // The subscription *was* working. Reset failure state and stop
                // the poller (if any) on the next successful reconnect — but
                // since we know the server was reachable, reset backoff now
                // and try again quickly.
                warn!(error = %error, "weaver subscription disconnected; reconnecting");
                backoff_secs = 5;
                consecutive_failures = 0;
                stop_fallback_poller(&mut poll_cancel);
            }
            SubscriptionOutcome::TokenExpired => {
                info!("weaver closed the subscription at its token's end; reconnecting");
                backoff_secs = 5;
                consecutive_failures = 0;
                stop_fallback_poller(&mut poll_cancel);
                continue;
            }
        }

        // Exponential backoff before reconnect.
        tokio::select! {
            _ = token.cancelled() => {
                stop_fallback_poller(&mut poll_cancel);
                info!("weaver subscription bridge shutting down during backoff");
                return;
            }
            _ = tokio::time::sleep(std::time::Duration::from_secs(backoff_secs)) => {}
        }
        backoff_secs = (backoff_secs * 2).min(max_backoff);
    }
}

/// Cancel the fallback poller if one is running.
fn stop_fallback_poller(poll_cancel: &mut Option<CancellationToken>) {
    if let Some(cancel) = poll_cancel.take() {
        info!("stopping GraphQL HTTP polling fallback");
        cancel.cancel();
    }
}

/// HTTP polling loop used as fallback when the WebSocket is down.
///
/// Polls Weaver directly every [`POLL_FALLBACK_INTERVAL_SECS`] seconds and
/// broadcasts results through the same channel the subscription uses.
async fn run_fallback_poller(
    bridge_client: WeaverSubscriptionBridgeClient,
    ingest: TrackedDownloadSnapshotIngestHandle,
    token: CancellationToken,
) {
    let mut interval =
        tokio::time::interval(std::time::Duration::from_secs(POLL_FALLBACK_INTERVAL_SECS));

    loop {
        tokio::select! {
            _ = token.cancelled() => {
                info!("weaver fallback poller stopped");
                return;
            }
            _ = interval.tick() => {
                match collect_weaver_fallback_items(&bridge_client).await {
                    Ok((items, prefetched)) => {
                        publish_authoritative_weaver_snapshot(
                            &bridge_client,
                            &ingest,
                            items,
                            prefetched,
                        )
                        .await;
                    }
                    Err(error) => {
                        warn!(error = %error, "weaver fallback poll failed");
                    }
                }
            }
        }
    }
}

/// Always-on loss-tolerance loop: periodically republish Weaver's queue and
/// recent history as a Delta snapshot so completions whose subscription events
/// were dropped still reach the tracked runtime. See
/// [`BRIDGE_RECONCILE_INTERVAL_SECS`] for why this exists.
async fn run_reconcile_loop(
    bridge_client: WeaverSubscriptionBridgeClient,
    ingest: TrackedDownloadSnapshotIngestHandle,
    token: CancellationToken,
    interval_duration: std::time::Duration,
) {
    let mut interval = tokio::time::interval(interval_duration);
    // The immediate first tick is welcome here: it closes the boot window in
    // which jobs submitted before the WebSocket finished its handshake could
    // complete unobserved.
    loop {
        tokio::select! {
            _ = token.cancelled() => {
                info!("weaver reconcile loop stopped");
                return;
            }
            _ = interval.tick() => {
                match collect_weaver_reconcile_snapshot(&bridge_client).await {
                    Ok((items, completed_downloads)) => {
                        publish_weaver_reconcile_delta(
                            &bridge_client,
                            &ingest,
                            items,
                            completed_downloads,
                        )
                        .await;
                    }
                    Err(error) => {
                        warn!(error = %error, "weaver reconcile poll failed");
                    }
                }
            }
        }
    }
}

/// Publish reconcile results as a DELTA: upsert-only, so a poll racing the live
/// WebSocket stream can only add missed observations, never prune items the
/// stream just delivered. The authoritative scope stays reserved for the
/// connect-failure fallback poller, where the stream is known dead.
async fn publish_weaver_reconcile_delta(
    bridge_client: &WeaverSubscriptionBridgeClient,
    ingest: &TrackedDownloadSnapshotIngestHandle,
    items: Vec<DownloadQueueItem>,
    prefetched: Vec<CompletedDownload>,
) {
    if items.is_empty() {
        return;
    }
    let completed_downloads =
        load_completed_downloads_with_prefetch(bridge_client, &items, prefetched).await;
    let update = TrackedDownloadSnapshotUpdate {
        scope: TrackedDownloadSnapshotScope::Delta,
        items,
        completed_downloads,
        actor_id: None,
    };
    if let Err(error) = ingest.publish(update).await {
        warn!(error = %error, "weaver: failed to publish reconcile delta snapshot");
    }
}

/// The fallback poller's read: the queue, with the completed rows of its
/// content-ready torrents, plus the recent history.
async fn collect_weaver_fallback_items(
    bridge_client: &WeaverSubscriptionBridgeClient,
) -> AppResult<(Vec<DownloadQueueItem>, Vec<CompletedDownload>)> {
    let (mut items, mut completed) = bridge_client
        .download_client
        .list_queue_with_torrent_completions()
        .await?;
    let mut recent_items = bridge_client
        .download_client
        .list_recent_activity(POLL_FALLBACK_RECENT_ACTIVITY_LIMIT)
        .await?;
    items.append(&mut recent_items);
    for item in &mut items {
        bridge_client.stamp_queue_item(item);
    }
    for download in &mut completed {
        bridge_client.stamp_completed_download(download);
    }
    Ok((items, completed))
}

/// The reconcile loop's read: the queue, plus ONE history page that answers
/// both projections.
///
/// The recent-activity items and the completed rows are two views of the same
/// `historyItems` page, so asking for them separately — and then asking again,
/// once per completed row, through `get_completed_download` — spent up to a
/// hundred extra GraphQL round trips per tick to re-fetch rows Weaver had
/// already sent. The per-item lookup survives only for a completed observation
/// that is genuinely off the page.
async fn collect_weaver_reconcile_snapshot(
    bridge_client: &WeaverSubscriptionBridgeClient,
) -> AppResult<(Vec<DownloadQueueItem>, Vec<CompletedDownload>)> {
    let (mut items, mut torrent_completed) = bridge_client
        .download_client
        .list_queue_with_torrent_completions()
        .await?;
    let (mut recent_items, mut completed) = bridge_client
        .download_client
        .list_recent_history_with_completed(POLL_FALLBACK_RECENT_ACTIVITY_LIMIT)
        .await?;
    items.append(&mut recent_items);
    for item in &mut items {
        bridge_client.stamp_queue_item(item);
    }
    completed.append(&mut torrent_completed);
    for download in &mut completed {
        bridge_client.stamp_completed_download(download);
    }
    Ok((items, completed))
}

/// Outcome of a single `run_subscription` attempt. Tells the caller whether
/// the WebSocket ever became fully operational (subscribed and received at
/// least one handshake) so backoff/fallback state can be reset appropriately.
enum SubscriptionOutcome {
    /// Clean shutdown via cancellation token — no reconnect needed.
    Shutdown,
    /// Failed before the subscription was active (connect, handshake, or
    /// subscribe failed). Counts toward `consecutive_failures`.
    ConnectError(String),
    /// Was active but later disconnected. Backoff should be reset since the
    /// connection *did* work, but we still need to reconnect.
    Disconnected(String),
    /// Was active until the link's access token ended, which is when Weaver
    /// closes the socket. The next connect takes a fresh token.
    TokenExpired,
}

/// What the bridge keeps across reconnects.
#[derive(Default)]
struct BridgeStreamState {
    last_cursor: Option<String>,
    /// Set on each connect from this Weaver's version. With the NZB-only
    /// documents every row it pushes is an NZB.
    documents: WeaverDocuments,
}

/// What one connection keeps: the torrent jobs its queue stream holds, so a
/// pushed torrent row can be applied to its job, and the ids the torrent row
/// subscription is open for.
struct WsMessageState<'a> {
    stream: &'a mut BridgeStreamState,
    torrent_jobs: HashMap<u64, WeaverQueueItem>,
    subscribed_torrent_ids: Vec<u64>,
}

impl<'a> WsMessageState<'a> {
    fn new(stream: &'a mut BridgeStreamState) -> Self {
        Self {
            stream,
            torrent_jobs: HashMap::new(),
            subscribed_torrent_ids: Vec::new(),
        }
    }

    /// Replace the held torrent jobs with a snapshot's.
    fn replace_torrent_jobs(&mut self, jobs: &[WeaverQueueItem]) {
        self.torrent_jobs = jobs
            .iter()
            .filter(|job| job.torrent.is_some())
            .map(|job| (job.id, job.clone()))
            .collect();
    }

    /// Apply one queue event; true when the set of held torrent jobs changed.
    fn apply_event(
        &mut self,
        kind: WeaverQueueEventKind,
        item_id: Option<u64>,
        item: Option<&WeaverQueueItem>,
    ) -> bool {
        match kind {
            WeaverQueueEventKind::ItemRemoved => {
                let id = item.map(|item| item.id).or(item_id);
                return id.is_some_and(|id| self.torrent_jobs.remove(&id).is_some());
            }
            WeaverQueueEventKind::ItemCreated
            | WeaverQueueEventKind::ItemStateChanged
            | WeaverQueueEventKind::ItemProgress
            | WeaverQueueEventKind::ItemAttention
            | WeaverQueueEventKind::ItemCompleted
            | WeaverQueueEventKind::GlobalStateChanged
            | WeaverQueueEventKind::Unknown => {}
        }
        let Some(item) = item else {
            return false;
        };
        if item.torrent.is_some() {
            self.torrent_jobs.insert(item.id, item.clone()).is_none()
        } else {
            self.torrent_jobs.remove(&item.id).is_some()
        }
    }

    /// The ids the torrent row subscription should be open for.
    fn wanted_torrent_ids(&self) -> Vec<u64> {
        let mut ids = self.torrent_jobs.keys().copied().collect::<Vec<_>>();
        ids.sort_unstable();
        ids.truncate(TORRENT_ROW_UPDATES_MAX_IDS);
        ids
    }
}

fn snapshot_subscribe_message(documents: WeaverDocuments) -> Value {
    json!({
        "id": SubscriptionId::SNAPSHOT,
        "type": "subscribe",
        "payload": {
            "query": match documents {
                WeaverDocuments::NzbOnly => QUEUE_SNAPSHOTS_QUERY,
                WeaverDocuments::Torrents => {
                    graphql_docs::QUEUE_SNAPSHOTS_WITH_TORRENTS_SUBSCRIPTION
                }
                WeaverDocuments::TorrentsAndOutputShare => {
                    graphql_docs::QUEUE_SNAPSHOTS_WITH_OUTPUT_SHARE_SUBSCRIPTION
                }
            },
        }
    })
}

fn events_subscribe_message(documents: WeaverDocuments, after: Option<&str>) -> Value {
    json!({
        "id": SubscriptionId::EVENTS,
        "type": "subscribe",
        "payload": {
            "query": match documents {
                WeaverDocuments::NzbOnly => QUEUE_EVENTS_QUERY,
                WeaverDocuments::Torrents => {
                    graphql_docs::QUEUE_EVENTS_WITH_TORRENTS_SUBSCRIPTION
                }
                WeaverDocuments::TorrentsAndOutputShare => {
                    graphql_docs::QUEUE_EVENTS_WITH_OUTPUT_SHARE_SUBSCRIPTION
                }
            },
            "variables": {
                "after": after,
            }
        }
    })
}

/// Open, move or close the torrent row subscription so it covers the torrent
/// jobs the queue stream holds.
async fn sync_torrent_row_subscription<S>(
    write: &mut futures_util::stream::SplitSink<S, Message>,
    state: &mut WsMessageState<'_>,
) -> Result<(), String>
where
    S: futures_util::Sink<Message> + Unpin,
    <S as futures_util::Sink<Message>>::Error: std::fmt::Display,
{
    let wanted = state.wanted_torrent_ids();
    if wanted == state.subscribed_torrent_ids {
        return Ok(());
    }
    if !state.subscribed_torrent_ids.is_empty() {
        write
            .send(Message::Text(
                json!({"id": TORRENT_ROWS_SUBSCRIPTION_ID, "type": "complete"})
                    .to_string()
                    .into(),
            ))
            .await
            .map_err(|e| format!("failed to close torrentRowUpdates: {e}"))?;
    }
    if !wanted.is_empty() {
        write
            .send(Message::Text(
                json!({
                    "id": TORRENT_ROWS_SUBSCRIPTION_ID,
                    "type": "subscribe",
                    "payload": {
                        "query": graphql_docs::TORRENT_ROW_UPDATES_SUBSCRIPTION,
                        "variables": { "ids": &wanted },
                    }
                })
                .to_string()
                .into(),
            ))
            .await
            .map_err(|e| format!("failed to subscribe to torrentRowUpdates: {e}"))?;
    }
    state.subscribed_torrent_ids = wanted;
    Ok(())
}

/// The documents follow this Weaver's version, read again on every connect:
/// one older than torrents need, or whose schema has no version, is
/// subscribed with the NZB-only documents and never sent a torrent one, and
/// one that does not report a job's network share is never asked for it. A
/// read that fails is a failed connect, retried with the usual backoff.
async fn subscription_documents(
    bridge_client: &WeaverSubscriptionBridgeClient,
) -> AppResult<WeaverDocuments> {
    bridge_client.download_client.refresh_documents().await
}

async fn run_subscription(
    bridge_client: &WeaverSubscriptionBridgeClient,
    ingest: &TrackedDownloadSnapshotIngestHandle,
    token: &CancellationToken,
    stream_state: &mut BridgeStreamState,
) -> SubscriptionOutcome {
    stream_state.documents = match subscription_documents(bridge_client).await {
        Ok(documents) => documents,
        Err(error) => {
            return SubscriptionOutcome::ConnectError(format!(
                "weaver version read failed: {error}"
            ));
        }
    };
    let credential = match bridge_client.download_client.credential().await {
        Ok(credential) => credential,
        Err(error) => return SubscriptionOutcome::ConnectError(error.to_string()),
    };
    // A token that was spent from the start would reconnect without a pause.
    let spent_before = bridge_client.download_client.is_spent(&credential);
    match run_authenticated_subscription(bridge_client, ingest, token, stream_state, &credential)
        .await
    {
        SubscriptionOutcome::Disconnected(_)
            if !spent_before && bridge_client.download_client.is_spent(&credential) =>
        {
            SubscriptionOutcome::TokenExpired
        }
        outcome => outcome,
    }
}

async fn run_authenticated_subscription(
    bridge_client: &WeaverSubscriptionBridgeClient,
    ingest: &TrackedDownloadSnapshotIngestHandle,
    token: &CancellationToken,
    stream_state: &mut BridgeStreamState,
    credential: &WeaverCredential,
) -> SubscriptionOutcome {
    let uri: tokio_tungstenite::tungstenite::http::Uri = match bridge_client.ws_url.parse() {
        Ok(uri) => uri,
        Err(e) => return SubscriptionOutcome::ConnectError(format!("invalid WebSocket URL: {e}")),
    };
    let mut request = ClientRequestBuilder::new(uri).with_sub_protocol("graphql-transport-ws");
    if let Some(bearer) = credential.bearer() {
        request = request.with_header("Authorization", format!("Bearer {bearer}"));
    }

    let (ws_stream, _response) = match tokio_tungstenite::connect_async_with_config(
        request,
        Some(subscription_socket_config()),
        false,
    )
    .await
    {
        Ok(pair) => pair,
        Err(e) => {
            return SubscriptionOutcome::ConnectError(format!("WebSocket connect failed: {e}"));
        }
    };

    let (mut write, mut read) = ws_stream.split();

    // --- graphql-ws handshake: connection_init ---
    if let Err(e) = write
        .send(Message::Text(
            match credential.bearer() {
                Some(bearer) => json!({
                    "type": "connection_init",
                    "payload": {
                        "authorization": format!("Bearer {bearer}"),
                    }
                }),
                None => json!({
                    "type": "connection_init",
                    "payload": {},
                }),
            }
            .to_string()
            .into(),
        ))
        .await
    {
        return SubscriptionOutcome::ConnectError(format!("failed to send connection_init: {e}"));
    }

    // Wait for connection_ack.
    let ack = match tokio::time::timeout(std::time::Duration::from_secs(10), read.next()).await {
        Ok(Some(Ok(msg))) => msg,
        Ok(Some(Err(e))) => {
            return SubscriptionOutcome::ConnectError(format!(
                "WebSocket error waiting for ack: {e}"
            ));
        }
        Ok(None) => {
            return SubscriptionOutcome::ConnectError(
                "WebSocket closed before connection_ack".into(),
            );
        }
        Err(_) => {
            return SubscriptionOutcome::ConnectError("timeout waiting for connection_ack".into());
        }
    };

    let ack_text = match &ack {
        Message::Text(t) => t.as_ref(),
        _ => {
            return SubscriptionOutcome::ConnectError(
                "expected text message for connection_ack".into(),
            );
        }
    };
    let ack = match frame::decode_frame(ack_text) {
        Ok(frame) => frame,
        Err(e) => return SubscriptionOutcome::ConnectError(format!("invalid ack json: {e}")),
    };
    if ack.kind != WsFrameType::ConnectionAck {
        return SubscriptionOutcome::ConnectError(format!(
            "expected connection_ack, got {:?}",
            ack.kind
        ));
    }

    debug!("weaver WebSocket connection_ack received");

    // --- Subscribe to queueSnapshots ---
    let snapshot_subscribe_msg = snapshot_subscribe_message(stream_state.documents);
    if let Err(e) = write
        .send(Message::Text(snapshot_subscribe_msg.to_string().into()))
        .await
    {
        return SubscriptionOutcome::ConnectError(format!(
            "failed to subscribe to queueSnapshots: {e}"
        ));
    }

    let events_subscribe_msg =
        events_subscribe_message(stream_state.documents, stream_state.last_cursor.as_deref());
    if let Err(e) = write
        .send(Message::Text(events_subscribe_msg.to_string().into()))
        .await
    {
        return SubscriptionOutcome::ConnectError(format!(
            "failed to subscribe to queueEvents: {e}"
        ));
    }

    info!("weaver subscription active");

    // ── From here on the subscription is live; any failure is a Disconnected. ──

    let mut message_state = WsMessageState::new(stream_state);
    loop {
        let msg = tokio::select! {
            _ = token.cancelled() => return SubscriptionOutcome::Shutdown,
            msg = read.next() => {
                match msg {
                    Some(Ok(msg)) => msg,
                    Some(Err(e)) => return SubscriptionOutcome::Disconnected(format!("WebSocket read error: {e}")),
                    None => return SubscriptionOutcome::Disconnected("WebSocket stream ended".into()),
                }
            }
        };

        match msg {
            Message::Text(text) => {
                if let Err(e) =
                    handle_ws_message(text, &mut write, bridge_client, ingest, &mut message_state)
                        .await
                {
                    return SubscriptionOutcome::Disconnected(e);
                }
            }
            Message::Ping(data) => {
                let _ = write.send(Message::Pong(data)).await;
            }
            Message::Close(_) => {
                return SubscriptionOutcome::Disconnected("WebSocket closed by server".into());
            }
            _ => {}
        }
    }
}

/// Decodes one subscription message, off the async runtime when it is
/// large enough to hold a worker thread up.
async fn decode_ws_message(text: Utf8Bytes) -> Result<frame::WsFrame, String> {
    let decoded = if text.len() > OFF_RUNTIME_FRAME_BYTES {
        tokio::task::spawn_blocking(move || frame::decode_frame(text.as_str()))
            .await
            .map_err(|e| format!("ws message decode did not finish: {e}"))?
    } else {
        frame::decode_frame(text.as_str())
    };
    decoded.map_err(|e| format!("invalid ws message json: {e}"))
}

async fn handle_ws_message<S>(
    text: Utf8Bytes,
    write: &mut futures_util::stream::SplitSink<S, Message>,
    bridge_client: &WeaverSubscriptionBridgeClient,
    ingest: &TrackedDownloadSnapshotIngestHandle,
    state: &mut WsMessageState<'_>,
) -> Result<(), String>
where
    S: futures_util::Sink<Message> + Unpin,
    <S as futures_util::Sink<Message>>::Error: std::fmt::Display,
{
    let frame = decode_ws_message(text).await?;

    // Weaver no longer holds the events after this position. It says so in an
    // `error` frame or in a `next` frame, and may or may not end the stream
    // after it. Every form ends this connection with the position dropped, so
    // the reconnect reads the whole queue again and follows events from there.
    if frame.id == SubscriptionId::Events && frame.payload.has_error(WeaverErrorCode::CursorExpired)
    {
        state.stream.last_cursor = None;
        warn!(
            client_id = bridge_client.client_id.as_str(),
            "weaver queueEvents position expired; dropping it and rereading the queue"
        );
        return Err("queueEvents position expired".into());
    }

    match frame.kind {
        WsFrameType::Next => {
            let subscription_id = frame.id;
            // `data: null` carries nothing to apply.
            if let Some(data) = frame.payload.into_data() {
                match subscription_id {
                    SubscriptionId::Snapshot => {
                        let mut snapshot = data.queue_snapshots.ok_or_else(|| {
                            format!(
                                "invalid queueSnapshots payload: {}",
                                frame::missing_root("queueSnapshots")
                            )
                        })?;
                        if state.stream.documents == WeaverDocuments::NzbOnly {
                            snapshot.items.iter_mut().for_each(mark_nzb_only);
                        }
                        let jobs = &snapshot.items;
                        let items = map_weaver_items(bridge_client, jobs);
                        let prefetched = torrent_completed_downloads(bridge_client, jobs);
                        publish_authoritative_weaver_snapshot(
                            bridge_client,
                            ingest,
                            items,
                            prefetched,
                        )
                        .await;
                        state.replace_torrent_jobs(jobs);
                        sync_torrent_row_subscription(write, state).await?;
                    }
                    SubscriptionId::Events => {
                        let mut event = data.queue_events.ok_or_else(|| {
                            format!(
                                "invalid queueEvents payload: {}",
                                frame::missing_root("queueEvents")
                            )
                        })?;
                        if state.stream.documents == WeaverDocuments::NzbOnly
                            && let Some(item) = event.item.as_mut()
                        {
                            mark_nzb_only(item);
                        }
                        state.stream.last_cursor = Some(event.cursor.clone());
                        let kind = event.kind;
                        let item = event.item.as_ref();
                        if let Some(item) = item
                            && should_publish_weaver_terminal_delta(kind, item)
                        {
                            publish_weaver_terminal_delta(bridge_client, ingest, item).await;
                        }
                        if state.apply_event(kind, event.item_id, item) {
                            sync_torrent_row_subscription(write, state).await?;
                        }
                    }
                    SubscriptionId::TorrentRows => {
                        let update = data.torrent_row_updates.ok_or_else(|| {
                            format!(
                                "invalid torrentRowUpdates payload: {}",
                                frame::missing_root("torrentRowUpdates")
                            )
                        })?;
                        let changed = update
                            .torrents
                            .into_iter()
                            .filter_map(|torrent| {
                                let job = state.torrent_jobs.get_mut(&torrent.id)?;
                                job.torrent = Some(torrent);
                                Some(job.clone())
                            })
                            .collect::<Vec<_>>();
                        publish_weaver_torrent_rows(bridge_client, ingest, &changed).await;
                        let mut removed_any = false;
                        for id in update.removed_ids {
                            removed_any |= state.torrent_jobs.remove(&id).is_some();
                        }
                        if removed_any {
                            sync_torrent_row_subscription(write, state).await?;
                        }
                    }
                    SubscriptionId::Other => {
                        debug!("ignoring unknown subscription id");
                    }
                }
            }
        }
        WsFrameType::Ping => {
            let _ = write
                .send(Message::Text(json!({"type": "pong"}).to_string().into()))
                .await;
        }
        WsFrameType::Error => {
            let payload = &frame.payload;
            if frame.id == SubscriptionId::TorrentRows {
                // The queue stream still carries every torrent row; the next
                // change to the held torrent jobs opens this one again.
                warn!(?payload, "weaver torrentRowUpdates subscription refused");
                state.subscribed_torrent_ids.clear();
                return Ok(());
            }
            warn!(?payload, "weaver subscription error");
            return Err("subscription error from server".into());
        }
        WsFrameType::Complete => {
            if frame.id == SubscriptionId::TorrentRows {
                state.subscribed_torrent_ids.clear();
                return Ok(());
            }
            return Err("subscription completed by server".into());
        }
        WsFrameType::ConnectionAck | WsFrameType::Other => {
            debug!(kind = ?frame.kind, "ignoring unknown graphql-ws message type");
        }
    }

    Ok(())
}

/// A row pushed by a Weaver without torrents: every job it holds is an NZB.
fn mark_nzb_only(item: &mut WeaverQueueItem) {
    item.protocol = Some(WeaverProtocol::Nzb);
}

/// A torrent whose content is ready is complete for import while it seeds,
/// so its state changes publish like a completion.
fn should_publish_weaver_terminal_delta(
    kind: WeaverQueueEventKind,
    item: &WeaverQueueItem,
) -> bool {
    match kind {
        WeaverQueueEventKind::ItemCompleted => true,
        WeaverQueueEventKind::ItemStateChanged => {
            item.state == WeaverQueueState::Failed
                || item
                    .torrent
                    .as_ref()
                    .is_some_and(|torrent| torrent.content_ready)
        }
        WeaverQueueEventKind::ItemCreated
        | WeaverQueueEventKind::ItemProgress
        | WeaverQueueEventKind::ItemAttention
        | WeaverQueueEventKind::ItemRemoved
        | WeaverQueueEventKind::GlobalStateChanged
        | WeaverQueueEventKind::Unknown => false,
    }
}

/// The stamped completed rows of the content-ready torrents among `jobs`.
fn torrent_completed_downloads(
    bridge_client: &WeaverSubscriptionBridgeClient,
    jobs: &[WeaverQueueItem],
) -> Vec<CompletedDownload> {
    jobs.iter()
        .filter_map(weaver_torrent_to_completed_download)
        .map(|mut download| {
            bridge_client.stamp_completed_download(&mut download);
            download
        })
        .collect()
}

/// Publish torrent jobs whose pushed torrent rows changed, as a delta. A
/// content-ready torrent carries its completed row from the queue.
async fn publish_weaver_torrent_rows(
    bridge_client: &WeaverSubscriptionBridgeClient,
    ingest: &TrackedDownloadSnapshotIngestHandle,
    jobs: &[WeaverQueueItem],
) {
    if jobs.is_empty() {
        return;
    }
    let items = map_weaver_items(bridge_client, jobs);
    let prefetched = torrent_completed_downloads(bridge_client, jobs);
    let completed_downloads =
        load_completed_downloads_with_prefetch(bridge_client, &items, prefetched).await;
    let update = TrackedDownloadSnapshotUpdate {
        scope: TrackedDownloadSnapshotScope::Delta,
        items,
        completed_downloads,
        actor_id: None,
    };
    if let Err(error) = ingest.publish(update).await {
        warn!(error = %error, "weaver: failed to publish torrent row delta");
    }
}

fn map_weaver_items(
    bridge_client: &WeaverSubscriptionBridgeClient,
    jobs: &[WeaverQueueItem],
) -> Vec<DownloadQueueItem> {
    jobs.iter()
        .map(|job| bridge_client.map_queue_item(job))
        .collect()
}

async fn publish_authoritative_weaver_snapshot(
    bridge_client: &WeaverSubscriptionBridgeClient,
    ingest: &TrackedDownloadSnapshotIngestHandle,
    items: Vec<DownloadQueueItem>,
    prefetched: Vec<CompletedDownload>,
) {
    let completed_downloads =
        load_completed_downloads_with_prefetch(bridge_client, &items, prefetched).await;
    let update = TrackedDownloadSnapshotUpdate {
        scope: TrackedDownloadSnapshotScope::AuthoritativeForClient {
            client_id: Some(bridge_client.client_id.clone()),
            client_type: bridge_client.client_type.clone(),
        },
        items,
        completed_downloads,
        actor_id: None,
    };
    if let Err(error) = ingest.publish(update).await {
        warn!(error = %error, "weaver: failed to publish authoritative snapshot");
    }
}

async fn publish_weaver_terminal_delta(
    bridge_client: &WeaverSubscriptionBridgeClient,
    ingest: &TrackedDownloadSnapshotIngestHandle,
    job: &WeaverQueueItem,
) {
    let item = bridge_client.map_queue_item(job);
    let prefetched = torrent_completed_downloads(bridge_client, std::slice::from_ref(job));
    let completed_downloads = load_completed_downloads_with_prefetch(
        bridge_client,
        std::slice::from_ref(&item),
        prefetched,
    )
    .await;
    let update = TrackedDownloadSnapshotUpdate {
        scope: TrackedDownloadSnapshotScope::Delta,
        items: vec![item],
        completed_downloads,
        actor_id: None,
    };
    if let Err(error) = ingest.publish(update).await {
        warn!(error = %error, "weaver: failed to publish terminal delta");
    }
}

/// Completed rows for the completed observations in `completed_items`.
///
/// `prefetched` holds rows already stamped from a history page the caller has
/// in hand; anything it covers costs no further round trip. Only an
/// observation the page does not carry falls through to the per-item lookup.
async fn load_completed_downloads_with_prefetch(
    bridge_client: &WeaverSubscriptionBridgeClient,
    completed_items: &[DownloadQueueItem],
    prefetched: Vec<CompletedDownload>,
) -> Vec<CompletedDownload> {
    let mut prefetched = prefetched
        .into_iter()
        .map(|download| {
            (
                download.download_client_item_id.trim().to_string(),
                download,
            )
        })
        .collect::<HashMap<_, _>>();
    // The direct lookup is the norm for the stream's own terminal deltas, which
    // carry no page; only a reconcile tick expects the page to answer.
    let page_was_read = !prefetched.is_empty();
    let mut seen = HashSet::new();
    let mut downloads = Vec::new();

    for item in completed_items {
        if item.state != scryer_domain::DownloadQueueState::Completed {
            continue;
        }
        let source_ref = item.download_client_item_id.trim();
        if source_ref.is_empty() || !seen.insert(source_ref.to_string()) {
            continue;
        }

        if let Some(completed) = prefetched.remove(source_ref) {
            downloads.push(completed);
            continue;
        }

        if page_was_read {
            debug!(
                source_ref,
                "weaver: completed observation is not on the reconcile history page; \
                 falling back to a direct lookup"
            );
        }
        match bridge_client
            .download_client
            .get_completed_download(source_ref)
            .await
        {
            Ok(Some(mut completed)) => {
                bridge_client.stamp_completed_download(&mut completed);
                downloads.push(completed);
            }
            Ok(None) => {
                debug!(
                    source_ref,
                    "weaver: completed history item not available yet; import will retry"
                );
            }
            Err(error) => {
                warn!(
                    source_ref,
                    error = %error,
                    "weaver: failed direct completed history lookup; import will retry"
                );
            }
        }
    }

    downloads
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use scryer_domain::{DownloadClientConfig, DownloadClientStatus, DownloadQueueState};
    use serde_json::json;
    use wiremock::matchers::{body_string_contains, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::super::weaver::{WeaverQueueItem, WeaverQueueState};
    use super::*;

    fn test_config() -> DownloadClientConfig {
        test_config_with_host("weaver.local", "9090")
    }

    fn test_config_with_host(host: &str, port: &str) -> DownloadClientConfig {
        DownloadClientConfig {
            id: "weaver-client".to_string(),
            name: "Weaver".to_string(),
            client_type: "weaver".to_string(),
            config_json: format!(r#"{{"api_key":"wvr_test","host":"{host}","port":"{port}"}}"#),
            client_priority: 1,
            is_enabled: true,
            status: DownloadClientStatus::Healthy,
            last_error: None,
            last_seen_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            proxy_config_id: None,
        }
    }

    fn test_config_for_server(server: &MockServer) -> DownloadClientConfig {
        let uri = server.uri();
        let endpoint = uri
            .strip_prefix("http://")
            .expect("wiremock server should use http");
        let (host, port) = endpoint
            .rsplit_once(':')
            .expect("wiremock server uri should include a port");
        test_config_with_host(host, port)
    }

    fn queue_item(id: u64, state: WeaverQueueState) -> WeaverQueueItem {
        WeaverQueueItem {
            id,
            name: format!("Weaver Job {id}"),
            original_title: None,
            state,
            error: None,
            progress_percent: 0.0,
            total_bytes: 100,
            category: Some("movie".to_string()),
            attributes: Vec::new(),
            client_request_id: None,
            output_dir: None,
            output_share: None,
            created_at: Utc::now(),
            completed_at: None,
            attention: None,
            posted_file_names: Vec::new(),
            protocol: None,
            torrent: None,
        }
    }

    #[tokio::test]
    async fn authoritative_snapshot_publishes_ingest_update() {
        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config())
            .expect("bridge client should parse");
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);

        publish_authoritative_weaver_snapshot(
            &bridge,
            &ingest,
            vec![bridge.map_queue_item(&queue_item(42, WeaverQueueState::Queued))],
            Vec::new(),
        )
        .await;

        let update = rx.recv().await.expect("snapshot update should be sent");
        assert!(matches!(
            update.scope,
            TrackedDownloadSnapshotScope::AuthoritativeForClient {
                ref client_id,
                ref client_type,
            } if client_id.as_deref() == Some("weaver-client") && client_type == "weaver"
        ));
        assert_eq!(update.items.len(), 1);
        assert_eq!(update.items[0].client_id, "weaver-client");
        assert_eq!(update.items[0].client_type, "weaver");
        assert_eq!(update.items[0].state, DownloadQueueState::Queued);
        assert!(update.completed_downloads.is_empty());
    }

    #[test]
    fn failed_item_state_change_is_a_terminal_delta() {
        assert!(should_publish_weaver_terminal_delta(
            WeaverQueueEventKind::ItemStateChanged,
            &queue_item(42, WeaverQueueState::Failed),
        ));
        assert!(!should_publish_weaver_terminal_delta(
            WeaverQueueEventKind::ItemStateChanged,
            &queue_item(42, WeaverQueueState::Downloading),
        ));
        assert!(should_publish_weaver_terminal_delta(
            WeaverQueueEventKind::ItemCompleted,
            &queue_item(42, WeaverQueueState::Completed),
        ));
    }

    #[test]
    fn subscription_messages_are_capped_at_the_listing_bound() {
        let config = subscription_socket_config();
        assert_eq!(config.max_message_size, Some(256 * 1024 * 1024));
        assert_eq!(config.max_frame_size, Some(256 * 1024 * 1024));
    }

    #[tokio::test]
    async fn large_and_small_messages_decode_alike() {
        let item = |id: u64| {
            json!({
                "id": id,
                "name": "Synthetic Show Case3",
                "originalTitle": "Synthetic.Show.Case3.1080p.WEB-DL.AV1-GRP",
                "state": "DOWNLOADING",
                "progressPercent": 1.0,
                "totalBytes": 100_u64,
                "attributes": [],
                "createdAt": "2024-01-01T00:00:00Z"
            })
        };
        for count in [1_u64, 400] {
            let items = (1..=count).map(item).collect::<Vec<_>>();
            let text = json!({
                "type": "next",
                "id": "snapshot",
                "payload": { "data": { "queueSnapshots": { "items": items } } }
            })
            .to_string();
            assert_eq!(text.len() > OFF_RUNTIME_FRAME_BYTES, count > 1, "{count}");
            let snapshot = decode_ws_message(text.into())
                .await
                .expect("frame")
                .payload
                .into_data()
                .and_then(|data| data.queue_snapshots)
                .expect("queueSnapshots");
            assert_eq!(snapshot.items.len() as u64, count);
            assert_eq!(snapshot.items.last().map(|item| item.id), Some(count));
            for (index, decoded) in snapshot.items.iter().enumerate() {
                assert_eq!(decoded.id, index as u64 + 1);
                assert_eq!(decoded.name, "Synthetic Show Case3");
                assert_eq!(
                    decoded.original_title.as_deref(),
                    Some("Synthetic.Show.Case3.1080p.WEB-DL.AV1-GRP")
                );
                assert_eq!(decoded.state, WeaverQueueState::Downloading);
                assert_eq!(decoded.progress_percent, 1.0);
                assert_eq!(decoded.total_bytes, 100);
                assert!(decoded.attributes.is_empty());
                assert_eq!(decoded.created_at.to_rfc3339(), "2024-01-01T00:00:00+00:00");
            }
        }
        let malformed = format!(
            r#"{{"type":"next","id":"snapshot","payload":{{"data":5}},"pad":"{}"}}"#,
            "x".repeat(OFF_RUNTIME_FRAME_BYTES)
        );
        assert!(decode_ws_message(malformed.into()).await.is_err());
    }

    /// Weaver's `name` is its parsed title, with the group, resolution and
    /// source dropped. The subscription is the bridge's only live source, so it
    /// must carry the release name or every queue row shows the parsed title.
    #[test]
    fn subscription_items_carry_the_release_name() {
        assert!(QUEUE_SNAPSHOTS_QUERY.contains("originalTitle"));
        assert!(QUEUE_EVENTS_QUERY.contains("originalTitle"));

        let data: frame::FrameData = scryer_codec::json::from_str(
            &json!({
                "queueSnapshots": {
                    "items": [{
                        "id": 7,
                        "name": "Synthetic Show Case2",
                        "originalTitle": "Synthetic.Show.Case2.720p.WEB-DL.AV1-GRP",
                        "state": "DOWNLOADING",
                        "error": null,
                        "progressPercent": 10.0,
                        "totalBytes": 100_u64,
                        "category": "anime",
                        "attributes": [],
                        "clientRequestId": null,
                        "outputDir": null,
                        "createdAt": "2024-01-01T00:00:00Z",
                        "completedAt": null,
                        "attention": null
                    }],
                    "latestCursor": "1"
                }
            })
            .to_string(),
        )
        .expect("snapshot payload should parse");
        let snapshot = data.queue_snapshots.expect("queueSnapshots");
        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config())
            .expect("bridge client should parse");
        let item = bridge.map_queue_item(&snapshot.items[0]);
        assert_eq!(item.title_name, "Synthetic.Show.Case2.720p.WEB-DL.AV1-GRP");
    }

    #[tokio::test]
    async fn failed_delta_publishes_without_completed_history_lookup() {
        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config())
            .expect("bridge client should parse");
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);
        let mut failed = queue_item(42, WeaverQueueState::Failed);
        failed.error = Some("verification failed".to_string());

        publish_weaver_terminal_delta(&bridge, &ingest, &failed).await;

        let update = rx.recv().await.expect("failed delta should be sent");
        assert!(matches!(update.scope, TrackedDownloadSnapshotScope::Delta));
        assert_eq!(update.items.len(), 1);
        assert_eq!(update.items[0].state, DownloadQueueState::Failed);
        assert_eq!(
            update.items[0].attention_reason.as_deref(),
            Some("verification failed")
        );
        assert!(update.completed_downloads.is_empty());
    }

    #[tokio::test]
    async fn completed_delta_publishes_empty_completed_rows_when_history_is_not_ready() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("historyItem(id"))
            .and(body_string_contains("\"id\":42"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItem": null
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config_for_server(&server))
            .expect("bridge client should parse");
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);

        publish_weaver_terminal_delta(
            &bridge,
            &ingest,
            &queue_item(42, WeaverQueueState::Completed),
        )
        .await;

        let update = rx.recv().await.expect("delta update should be sent");
        assert!(matches!(update.scope, TrackedDownloadSnapshotScope::Delta));
        assert_eq!(update.items.len(), 1);
        assert_eq!(update.items[0].state, DownloadQueueState::Completed);
        assert!(update.completed_downloads.is_empty());
    }

    #[tokio::test]
    async fn completed_delta_publishes_stamped_completed_row_when_history_is_ready() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("historyItem(id"))
            .and(body_string_contains("\"id\":42"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItem": {
                        "id": 42,
                        "name": "Weaver Job 42",
                        "state": "COMPLETE",
                        "error": null,
                        "progressPercent": 100.0,
                        "totalBytes": 123_u64,
                        "category": "movie",
                        "attributes": [],
                        "clientRequestId": null,
                        "outputDir": "/downloads/Weaver Job 42",
                        "createdAt": "2024-01-01T00:00:00Z",
                        "completedAt": "2024-01-01T00:10:00Z",
                        "attention": null
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config_for_server(&server))
            .expect("bridge client should parse");
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);

        publish_weaver_terminal_delta(
            &bridge,
            &ingest,
            &queue_item(42, WeaverQueueState::Completed),
        )
        .await;

        let update = rx.recv().await.expect("delta update should be sent");
        assert!(matches!(update.scope, TrackedDownloadSnapshotScope::Delta));
        assert_eq!(update.completed_downloads.len(), 1);
        assert_eq!(update.completed_downloads[0].download_client_item_id, "42");
        assert_eq!(update.completed_downloads[0].client_id, "weaver-client");
        assert_eq!(update.completed_downloads[0].client_type, "weaver");
    }

    #[test]
    fn the_reconcile_cadence_is_a_minute_and_stays_operator_tunable() {
        assert_eq!(
            parse_bridge_reconcile_interval(None),
            Some(std::time::Duration::from_secs(60)),
            "the bridge loop is the only net under a bridged Weaver"
        );
        assert_eq!(
            parse_bridge_reconcile_interval(Some(" 15 ")),
            Some(std::time::Duration::from_secs(15))
        );
        assert_eq!(
            parse_bridge_reconcile_interval(Some("not-a-number")),
            Some(std::time::Duration::from_secs(60))
        );
        assert_eq!(
            parse_bridge_reconcile_interval(Some("0")),
            None,
            "0 still disables the loop outright"
        );
    }

    fn history_page_response() -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "historyItems": [
                    {
                        "id": 42,
                        "name": "Weaver Job 42",
                        "state": "COMPLETE",
                        "error": null,
                        "progressPercent": 100.0,
                        "totalBytes": 123_u64,
                        "category": "movie",
                        "attributes": [],
                        "clientRequestId": null,
                        "outputDir": "/downloads/Weaver Job 42",
                        "createdAt": "2024-01-01T00:00:00Z",
                        "completedAt": "2024-01-01T00:10:00Z",
                        "attention": null
                    }
                ]
            }
        }))
    }

    async fn mount_empty_queue(server: &MockServer) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("queueItems"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data": {"queueItems": []}})),
            )
            .expect(1)
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn a_reconcile_tick_reads_the_queue_once_and_history_once() {
        let server = MockServer::start().await;
        mount_empty_queue(&server).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("historyItems"))
            .respond_with(history_page_response())
            // One history page answers both projections; a second would fail.
            .expect(1)
            .mount(&server)
            .await;
        // Any per-item history lookup is the regression this test guards against.
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("historyItem(id"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {"historyItem": null}
            })))
            .expect(0)
            .mount(&server)
            .await;

        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config_for_server(&server))
            .expect("bridge client should parse");
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);

        let (items, completed) = collect_weaver_reconcile_snapshot(&bridge)
            .await
            .expect("reconcile snapshot should load");
        publish_weaver_reconcile_delta(&bridge, &ingest, items, completed).await;

        let update = rx.recv().await.expect("reconcile delta should be sent");
        assert!(matches!(update.scope, TrackedDownloadSnapshotScope::Delta));
        assert_eq!(update.items.len(), 1);
        assert_eq!(update.items[0].state, DownloadQueueState::Completed);
        assert_eq!(update.completed_downloads.len(), 1);
        assert_eq!(update.completed_downloads[0].download_client_item_id, "42");
        assert_eq!(update.completed_downloads[0].client_id, "weaver-client");
        assert_eq!(update.completed_downloads[0].client_type, "weaver");
    }

    #[tokio::test]
    async fn an_off_page_completion_still_falls_back_to_a_direct_lookup() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("historyItem(id"))
            .and(body_string_contains("\"id\":99"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItem": {
                        "id": 99,
                        "name": "Weaver Job 99",
                        "state": "COMPLETE",
                        "error": null,
                        "progressPercent": 100.0,
                        "totalBytes": 99_u64,
                        "category": "movie",
                        "attributes": [],
                        "clientRequestId": null,
                        "outputDir": "/downloads/Weaver Job 99",
                        "createdAt": "2024-01-01T00:00:00Z",
                        "completedAt": "2024-01-01T00:10:00Z",
                        "attention": null
                    }
                }
            })))
            // Exactly one: the on-page completion must not trigger a lookup.
            .expect(1)
            .mount(&server)
            .await;

        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config_for_server(&server))
            .expect("bridge client should parse");
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);

        let on_page = bridge.map_queue_item(&queue_item(42, WeaverQueueState::Completed));
        let off_page = bridge.map_queue_item(&queue_item(99, WeaverQueueState::Completed));
        let mut prefetched = CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: String::new(),
            client_id: String::new(),
            download_client_item_id: "42".to_string(),
            download_id: None,
            name: "Weaver Job 42".to_string(),
            release_name: None,
            dest_dir: "/downloads/Weaver Job 42".to_string(),
            category: Some("movie".to_string()),
            size_bytes: Some(123),
            completed_at: Some(Utc::now()),
            parameters: Vec::new(),
            posted_file_names: Vec::new(),
        };
        bridge.stamp_completed_download(&mut prefetched);

        publish_weaver_reconcile_delta(&bridge, &ingest, vec![on_page, off_page], vec![prefetched])
            .await;

        let update = rx.recv().await.expect("reconcile delta should be sent");
        let mut ids = update
            .completed_downloads
            .iter()
            .map(|download| download.download_client_item_id.clone())
            .collect::<Vec<_>>();
        ids.sort();
        assert_eq!(ids, vec!["42".to_string(), "99".to_string()]);
    }

    // ── Torrents ────────────────────────────────────────────────────────

    /// A socket that records what the bridge sends and never yields a frame.
    #[derive(Clone, Default)]
    struct RecordingSocket {
        sent: std::sync::Arc<std::sync::Mutex<Vec<Value>>>,
    }

    impl RecordingSocket {
        fn sent(&self) -> Vec<Value> {
            self.sent.lock().expect("sent frames").clone()
        }
    }

    impl futures_util::Sink<Message> for RecordingSocket {
        type Error = std::convert::Infallible;
        fn poll_ready(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Result<(), Self::Error>> {
            std::task::Poll::Ready(Ok(()))
        }
        fn start_send(self: std::pin::Pin<&mut Self>, item: Message) -> Result<(), Self::Error> {
            if let Message::Text(text) = item {
                let frame = serde_json::from_str(text.as_ref()).expect("a JSON frame");
                self.sent.lock().expect("sent frames").push(frame);
            }
            Ok(())
        }
        fn poll_flush(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Result<(), Self::Error>> {
            std::task::Poll::Ready(Ok(()))
        }
        fn poll_close(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Result<(), Self::Error>> {
            std::task::Poll::Ready(Ok(()))
        }
    }

    impl futures_util::Stream for RecordingSocket {
        type Item = ();
        fn poll_next(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Option<()>> {
            std::task::Poll::Ready(None)
        }
    }

    fn torrent_row(id: u64, goal_met: bool, content_ready: bool) -> Value {
        json!({
            "id": id,
            "infohashV1": "0123456789abcdef0123456789abcdef01234567",
            "private": true,
            "ratio": 0.5,
            "uploadedBytes": 10,
            "seedingSeconds": 60,
            "completedAt": "2026-01-01T01:00:00Z",
            "storageDir": format!("/downloads/torrents/job-{id}"),
            "seedingGoalMet": goal_met,
            "contentReady": content_ready
        })
    }

    fn torrent_queue_json(id: u64, goal_met: bool, content_ready: bool) -> Value {
        json!({
            "id": id,
            "name": format!("Synthetic Torrent {id}"),
            "state": if content_ready { "SEEDING" } else { "DOWNLOADING" },
            "error": null,
            "progressPercent": 100.0,
            "totalBytes": 100_u64,
            "category": "movie",
            "attributes": [],
            "clientRequestId": null,
            "outputDir": null,
            "createdAt": "2026-01-01T00:00:00Z",
            "completedAt": null,
            "attention": null,
            "protocol": "TORRENT",
            "torrent": torrent_row(id, goal_met, content_ready)
        })
    }

    fn torrent_queue_item(id: u64, content_ready: bool) -> WeaverQueueItem {
        serde_json::from_value(torrent_queue_json(id, false, content_ready)).expect("torrent row")
    }

    #[test]
    fn the_torrent_row_set_follows_queue_events_and_is_capped() {
        let mut stream = BridgeStreamState::default();
        let mut state = WsMessageState::new(&mut stream);
        assert!(state.apply_event(
            WeaverQueueEventKind::ItemCreated,
            None,
            Some(&torrent_queue_item(9, false))
        ));
        // The same torrent again does not change the set.
        assert!(!state.apply_event(
            WeaverQueueEventKind::ItemStateChanged,
            None,
            Some(&torrent_queue_item(9, true))
        ));
        // NZB jobs never enter it.
        assert!(!state.apply_event(
            WeaverQueueEventKind::Unknown,
            None,
            Some(&queue_item(10, WeaverQueueState::Queued))
        ));
        // A removal carries the id alone.
        assert!(state.apply_event(WeaverQueueEventKind::ItemRemoved, Some(9), None));
        assert!(state.wanted_torrent_ids().is_empty());

        let jobs = (1..=600)
            .rev()
            .map(|id| torrent_queue_item(id, false))
            .collect::<Vec<_>>();
        state.replace_torrent_jobs(&jobs);
        let wanted = state.wanted_torrent_ids();
        assert_eq!(wanted.len(), TORRENT_ROW_UPDATES_MAX_IDS);
        assert_eq!(wanted.first(), Some(&1));
        assert_eq!(wanted.last(), Some(&500));
    }

    #[test]
    fn a_content_ready_torrent_state_change_publishes_like_a_completion() {
        assert!(should_publish_weaver_terminal_delta(
            WeaverQueueEventKind::ItemStateChanged,
            &torrent_queue_item(9, true)
        ));
        assert!(!should_publish_weaver_terminal_delta(
            WeaverQueueEventKind::ItemStateChanged,
            &torrent_queue_item(9, false)
        ));
    }

    // A snapshot holding a seeding torrent publishes its completed row from
    // the queue, with no history lookup, and opens the torrent row
    // subscription for it. A pushed row then updates that torrent's seeding
    // observation.
    #[tokio::test]
    async fn a_seeding_torrent_is_imported_from_the_queue_and_followed_by_row_updates() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config_for_server(&server))
            .expect("bridge client should parse");
        let (tx, mut rx) = tokio::sync::mpsc::channel(4);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);
        let socket = RecordingSocket::default();
        let (mut write, _read) = socket.clone().split();
        let mut stream = BridgeStreamState::default();
        let mut state = WsMessageState::new(&mut stream);

        let snapshot = json!({
            "id": "snapshot",
            "type": "next",
            "payload": { "data": { "queueSnapshots": {
                "items": [torrent_queue_json(91, false, true)],
                "latestCursor": "5"
            }}}
        });
        handle_ws_message(
            snapshot.to_string().into(),
            &mut write,
            &bridge,
            &ingest,
            &mut state,
        )
        .await
        .expect("snapshot handled");

        let update = rx.recv().await.expect("authoritative snapshot");
        assert_eq!(update.items.len(), 1);
        assert_eq!(update.items[0].state, DownloadQueueState::Completed);
        let seeding = update.items[0]
            .seeding
            .clone()
            .expect("seeding observation");
        assert_eq!(seeding.can_remove, Some(false));
        assert_eq!(seeding.can_move_files, Some(false));
        assert_eq!(seeding.is_private, Some(true));
        assert_eq!(update.completed_downloads.len(), 1);
        assert_eq!(
            update.completed_downloads[0].dest_dir,
            "/downloads/torrents/job-91"
        );
        assert_eq!(update.completed_downloads[0].client_id, "weaver-client");
        let sent = socket.sent();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0]["id"], TORRENT_ROWS_SUBSCRIPTION_ID);
        assert_eq!(sent[0]["type"], "subscribe");
        assert_eq!(sent[0]["payload"]["variables"]["ids"], json!([91]));
        assert!(
            sent[0]["payload"]["query"]
                .as_str()
                .is_some_and(|query| query.contains("subscription TorrentRowUpdates"))
        );

        let row = json!({
            "id": TORRENT_ROWS_SUBSCRIPTION_ID,
            "type": "next",
            "payload": { "data": { "torrentRowUpdates": {
                "removedIds": [],
                "torrents": [torrent_row(91, true, true)]
            }}}
        });
        handle_ws_message(
            row.to_string().into(),
            &mut write,
            &bridge,
            &ingest,
            &mut state,
        )
        .await
        .expect("row handled");
        let update = rx.recv().await.expect("torrent row delta");
        assert!(matches!(update.scope, TrackedDownloadSnapshotScope::Delta));
        assert_eq!(
            update.items[0].seeding.as_ref().and_then(|s| s.can_remove),
            Some(true)
        );

        // The torrent leaves: the row subscription closes.
        let removed = json!({
            "id": TORRENT_ROWS_SUBSCRIPTION_ID,
            "type": "next",
            "payload": { "data": { "torrentRowUpdates": {
                "removedIds": [91],
                "torrents": []
            }}}
        });
        handle_ws_message(
            removed.to_string().into(),
            &mut write,
            &bridge,
            &ingest,
            &mut state,
        )
        .await
        .expect("removal handled");
        let sent = socket.sent();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[1]["id"], TORRENT_ROWS_SUBSCRIPTION_ID);
        assert_eq!(sent[1]["type"], "complete");
    }

    // ── An event position Weaver no longer holds ────────────────────────

    /// Handles `frame` on a connection holding position "41"; returns what
    /// the handler answered and the position kept for the next connect.
    async fn handle_at_position(frame: Value) -> (Result<(), String>, Option<String>) {
        let bridge = WeaverSubscriptionBridgeClient::from_config(&test_config())
            .expect("bridge client should parse");
        let (tx, _rx) = tokio::sync::mpsc::channel(1);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);
        let (mut write, _read) = RecordingSocket::default().split();
        let mut stream = BridgeStreamState {
            last_cursor: Some("41".to_string()),
            documents: WeaverDocuments::Torrents,
        };
        let mut state = WsMessageState::new(&mut stream);
        let handled = handle_ws_message(
            frame.to_string().into(),
            &mut write,
            &bridge,
            &ingest,
            &mut state,
        )
        .await;
        (handled, stream.last_cursor)
    }

    fn weaver_errors(code: &str) -> Value {
        json!([{
            "message": "synthetic refusal",
            "path": ["queueEvents"],
            "extensions": { "code": code }
        }])
    }

    #[tokio::test]
    async fn an_error_frame_for_an_expired_cursor_drops_the_position_and_reconnects() {
        let (handled, position) = handle_at_position(json!({
            "id": "events", "type": "error", "payload": weaver_errors("CURSOR_EXPIRED")
        }))
        .await;
        assert!(handled.is_err(), "the connection ends");
        assert_eq!(position, None);
        let resubscribe = events_subscribe_message(WeaverDocuments::NzbOnly, position.as_deref());
        assert_eq!(resubscribe["payload"]["variables"]["after"], Value::Null);
    }

    // A newer Weaver follows this frame with `complete`. The position is gone
    // before that arrives, and a `complete` alone would have kept it.
    #[tokio::test]
    async fn an_expired_cursor_ahead_of_complete_drops_the_position_and_reconnects() {
        let (handled, position) = handle_at_position(json!({
            "id": "events", "type": "next",
            "payload": { "data": null, "errors": weaver_errors("CURSOR_EXPIRED") }
        }))
        .await;
        assert!(handled.is_err(), "the connection ends");
        assert_eq!(position, None);

        let (handled, position) =
            handle_at_position(json!({ "id": "events", "type": "complete" })).await;
        assert!(handled.is_err(), "the connection ends");
        assert_eq!(position.as_deref(), Some("41"));
    }

    // An older Weaver keeps the stream open after the error, so this frame is
    // the only sign. The code is read before the data, whatever shape that has.
    #[tokio::test]
    async fn an_expired_cursor_on_a_stream_left_open_drops_the_position_and_reconnects() {
        for payload in [
            json!({ "errors": weaver_errors("CURSOR_EXPIRED") }),
            json!({ "data": {}, "errors": weaver_errors("CURSOR_EXPIRED") }),
            json!({ "data": { "queueEvents": null }, "errors": weaver_errors("CURSOR_EXPIRED") }),
        ] {
            let (handled, position) = handle_at_position(json!({
                "id": "events", "type": "next", "payload": payload.clone()
            }))
            .await;
            assert!(handled.is_err(), "the connection ends: {payload}");
            assert_eq!(position, None, "{payload}");
        }
    }

    #[tokio::test]
    async fn another_error_code_keeps_the_position() {
        let (handled, position) = handle_at_position(json!({
            "id": "events", "type": "error", "payload": weaver_errors("CURSOR_INVALID")
        }))
        .await;
        assert!(handled.is_err(), "the connection ends");
        assert_eq!(position.as_deref(), Some("41"));

        // In a `next` frame without data it is passed over, as before.
        let (handled, position) = handle_at_position(json!({
            "id": "events", "type": "next",
            "payload": { "data": null, "errors": weaver_errors("STORAGE_NOT_ANSWERING") }
        }))
        .await;
        assert!(handled.is_ok(), "the connection stays");
        assert_eq!(position.as_deref(), Some("41"));
    }

    async fn bridge_reporting(
        server: &MockServer,
        version: Option<&str>,
    ) -> WeaverSubscriptionBridgeClient {
        let response = match version {
            Some(version) => json!({ "data": { "version": version } }),
            None => json!({
                "errors": [{ "message": "Cannot query field \"version\" on type \"QueryRoot\"." }]
            }),
        };
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query VersionCompat"))
            .respond_with(ResponseTemplate::new(200).set_body_json(response))
            .mount(server)
            .await;
        WeaverSubscriptionBridgeClient::from_config(&test_config_for_server(server))
            .expect("bridge client should parse")
    }

    // The bridge picks its documents by the Weaver's version on each connect:
    // an older Weaver, or one whose version cannot be read, gets the NZB-only
    // subscriptions, 0.17.6 the torrent ones, and only 0.18.2 and newer is
    // asked for a job's network share.
    #[tokio::test]
    async fn the_subscription_documents_follow_the_weaver_version() {
        use WeaverDocuments::{NzbOnly, Torrents, TorrentsAndOutputShare};
        for (version, documents) in [
            (Some("0.17.5"), NzbOnly),
            (None, NzbOnly),
            (Some("0.17.6-rc.1"), NzbOnly),
            (Some("0.17.6"), Torrents),
            (Some("0.18.1"), Torrents),
            (Some("0.18.2-rc.1"), Torrents),
            (Some("0.18.2"), TorrentsAndOutputShare),
        ] {
            let server = MockServer::start().await;
            let bridge = bridge_reporting(&server, version).await;

            assert_eq!(
                subscription_documents(&bridge).await.expect("version read"),
                documents,
                "{version:?}"
            );
            let snapshot = snapshot_subscribe_message(documents);
            let events = events_subscribe_message(documents, Some("7"));
            let (snapshot_query, events_query) = match documents {
                NzbOnly => (QUEUE_SNAPSHOTS_QUERY, QUEUE_EVENTS_QUERY),
                Torrents => (
                    graphql_docs::QUEUE_SNAPSHOTS_WITH_TORRENTS_SUBSCRIPTION,
                    graphql_docs::QUEUE_EVENTS_WITH_TORRENTS_SUBSCRIPTION,
                ),
                TorrentsAndOutputShare => (
                    graphql_docs::QUEUE_SNAPSHOTS_WITH_OUTPUT_SHARE_SUBSCRIPTION,
                    graphql_docs::QUEUE_EVENTS_WITH_OUTPUT_SHARE_SUBSCRIPTION,
                ),
            };
            assert_eq!(snapshot["payload"]["query"], snapshot_query);
            assert_eq!(events["payload"]["query"], events_query);
            for query in [snapshot_query, events_query] {
                assert_eq!(
                    query.contains("outputShare"),
                    documents == TorrentsAndOutputShare
                );
            }
            assert_eq!(events["payload"]["variables"]["after"], "7");
        }
    }

    // A version read that fails at connect is a failed connect, retried with
    // the usual backoff, and never commits the bridge to NZB-only. Nothing
    // is remembered, so the next connect reads the version again.
    #[tokio::test]
    async fn a_failed_version_read_at_connect_is_a_connect_failure() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query VersionCompat"))
            // An answer that is not GraphQL fails the read without a retry.
            .respond_with(ResponseTemplate::new(200).set_body_string("<html>proxy error</html>"))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        let bridge = bridge_reporting(&server, Some("0.17.6")).await;
        let (tx, _rx) = tokio::sync::mpsc::channel(4);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);
        let token = CancellationToken::new();
        let mut stream = BridgeStreamState {
            last_cursor: None,
            documents: WeaverDocuments::Torrents,
        };

        let outcome = run_subscription(&bridge, &ingest, &token, &mut stream).await;
        assert!(
            matches!(outcome, SubscriptionOutcome::ConnectError(_)),
            "a failed version read is a connect failure"
        );
        assert_eq!(
            stream.documents,
            WeaverDocuments::Torrents,
            "the failure does not choose NZB-only"
        );

        assert_eq!(
            subscription_documents(&bridge).await.expect("read again"),
            WeaverDocuments::Torrents,
            "the next connect reads the version again and takes torrents"
        );
    }

    // On an older Weaver the NZB-only stream keeps working: jobs are Usenet,
    // no torrent row subscription is opened, and a `data: null` frame is
    // ignored rather than ending the connection.
    #[tokio::test]
    async fn an_older_weaver_streams_nzb_jobs() {
        let server = MockServer::start().await;
        let bridge = bridge_reporting(&server, Some("0.17.5")).await;
        let (tx, mut rx) = tokio::sync::mpsc::channel(4);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);
        let socket = RecordingSocket::default();
        let (mut write, _read) = socket.clone().split();
        let mut stream = BridgeStreamState {
            last_cursor: None,
            documents: subscription_documents(&bridge).await.expect("version read"),
        };
        let mut state = WsMessageState::new(&mut stream);

        let empty = json!({ "id": "snapshot", "type": "next", "payload": { "data": null } });
        handle_ws_message(
            empty.to_string().into(),
            &mut write,
            &bridge,
            &ingest,
            &mut state,
        )
        .await
        .expect("a frame without data keeps the connection");

        let snapshot = json!({
            "id": "snapshot",
            "type": "next",
            "payload": { "data": { "queueSnapshots": {
                "items": [{
                    "id": 42,
                    "name": "Synthetic.Nzb.Job",
                    "state": "DOWNLOADING",
                    "error": null,
                    "progressPercent": 10.0,
                    "totalBytes": 100_u64,
                    "category": "movies",
                    "attributes": [],
                    "clientRequestId": null,
                    "outputDir": null,
                    "createdAt": "2024-01-01T00:00:00Z",
                    "completedAt": null,
                    "attention": null
                }],
                "latestCursor": "1"
            }}}
        });
        handle_ws_message(
            snapshot.to_string().into(),
            &mut write,
            &bridge,
            &ingest,
            &mut state,
        )
        .await
        .expect("an NZB snapshot is applied");

        let update = rx.recv().await.expect("the snapshot is published");
        assert_eq!(update.items.len(), 1);
        assert_eq!(
            update.items[0].client_job_protocol,
            Some(scryer_domain::ClientJobProtocol::Usenet)
        );
        assert!(socket.sent().is_empty(), "no torrent row subscription");
    }

    /// One Weaver socket: acknowledges the client, and returns the
    /// credentials it was opened with once both subscriptions are asked for.
    async fn accept_socket(
        listener: &tokio::net::TcpListener,
    ) -> (
        String,
        tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>,
    ) {
        use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};

        let (stream, _) = listener.accept().await.unwrap();
        let mut authorization = String::new();
        #[allow(clippy::result_large_err)]
        let mut socket = tokio_tungstenite::accept_hdr_async(
            stream,
            |request: &Request, mut response: Response| {
                authorization = request.headers()["authorization"].to_str().unwrap().into();
                response.headers_mut().insert(
                    "sec-websocket-protocol",
                    "graphql-transport-ws".parse().unwrap(),
                );
                Ok(response)
            },
        )
        .await
        .unwrap();
        let init = socket.next().await.unwrap().unwrap().into_text().unwrap();
        assert!(init.contains(&authorization));
        socket
            .send(Message::Text(r#"{"type":"connection_ack"}"#.into()))
            .await
            .unwrap();
        for _ in 0..2 {
            socket.next().await.unwrap().unwrap();
        }
        (authorization, socket)
    }

    #[tokio::test]
    async fn a_socket_closed_at_its_tokens_end_is_opened_again_with_a_fresh_one() {
        use super::super::weaver_link_tests::{CLIENT, LinkedWeaver};

        let weaver = LinkedWeaver::start().await;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut bridge =
            WeaverSubscriptionBridgeClient::from_config(&test_config_for_server(&weaver.server))
                .unwrap();
        assert_eq!(bridge.client_id, CLIENT);
        bridge = bridge.linked_through(&weaver.links, None).unwrap();
        bridge.ws_url = format!("ws://{}/graphql/ws", listener.local_addr().unwrap());
        let (tx, _rx) = tokio::sync::mpsc::channel(1);
        let ingest = TrackedDownloadSnapshotIngestHandle::new(tx);
        let token = CancellationToken::new();
        let mut stream = BridgeStreamState::default();

        // Weaver ends the socket together with the token.
        let (outcome, sent) = tokio::join!(
            run_subscription(&bridge, &ingest, &token, &mut stream),
            async {
                let (sent, mut socket) = accept_socket(&listener).await;
                weaver.pass(900);
                socket.close(None).await.unwrap();
                sent
            }
        );
        assert!(matches!(outcome, SubscriptionOutcome::TokenExpired));
        assert_eq!(sent, "Bearer access-1");

        // Closed earlier than that, it is a lost connection like any other.
        let (outcome, sent) = tokio::join!(
            run_subscription(&bridge, &ingest, &token, &mut stream),
            async {
                let (sent, mut socket) = accept_socket(&listener).await;
                socket.close(None).await.unwrap();
                sent
            }
        );
        assert!(matches!(outcome, SubscriptionOutcome::Disconnected(_)));
        assert_eq!(sent, "Bearer access-2");
    }
}
