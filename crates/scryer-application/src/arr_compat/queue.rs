//! The download queue of the Sonarr/Radarr compatibility API.
//!
//! Records come from the in-memory download queue, never from a table: the
//! downloads still in a client's queue whose title lies in a library the
//! endpoint reads. As in Sonarr's v3 queue, a series download is one record
//! per episode it carries, every one with the same `downloadId`; a pack is
//! found through any of its episodes. A movie download is one record.
//!
//! A record's id is allocated the first time the record is served, keyed by
//! the download client, the client's own id for the job and, for a series,
//! the episode. Housekeeping drops the ids of downloads that have left the
//! queue ([`AppUseCase::prune_arr_compat_queue_ids`]).

use std::collections::{HashMap, HashSet};

use scryer_domain::{
    ClientJobProtocol, DownloadQueueItem, DownloadQueueState, TrackedDownloadState,
    TrackedDownloadStatus,
};
use tracing::info;

use super::{ArrCompatScope, ArrIdKind, arr_id_of, parse_number};
use crate::integration::workflow::arr_compat_queue_key;
use crate::{AppResult, AppUseCase, ClientJobLocator, DownloadSourceKind, User};

/// Records per page when the request names no page size, as in Sonarr.
pub const ARR_QUEUE_DEFAULT_PAGE_SIZE: i64 = 10;
/// The largest page served; a larger page size is cut to it. Well above any
/// real queue, so a client that reads one large page sees every record.
pub const ARR_QUEUE_MAX_PAGE_SIZE: i64 = 5_000;
/// The most episodes one `queue/details` read may name.
pub const ARR_QUEUE_MAX_EPISODE_IDS: usize = 1_000;

/// Queue record ids the prune reads per statement.
const PRUNE_PAGE: usize = 1_000;
/// Ends the download part of a queue record key; the episode follows.
const RECORD_KEY_SEPARATOR: char = '\u{1f}';

/// The key a queue record's Arr id is allocated under: the download's queue
/// key, then the episode for a series record.
pub fn queue_record_key(download_key: &str, episode_id: Option<&str>) -> String {
    format!(
        "{download_key}{RECORD_KEY_SEPARATOR}{}",
        episode_id.unwrap_or("")
    )
}

/// The download part of a key [`queue_record_key`] built.
fn download_key_of(record_key: &str) -> &str {
    record_key
        .rsplit_once(RECORD_KEY_SEPARATOR)
        .map_or(record_key, |(download, _)| download)
}

/// The protocol a client type downloads, from the inputs it accepts: one
/// family names it; both families, or none, leave it unknown.
pub(super) fn client_protocol(inputs: &[DownloadSourceKind]) -> ArrQueueProtocol {
    let usenet = inputs.iter().any(|kind| {
        matches!(
            kind,
            DownloadSourceKind::NzbFile | DownloadSourceKind::NzbUrl
        )
    });
    let torrent = inputs.iter().any(|kind| {
        matches!(
            kind,
            DownloadSourceKind::TorrentFile | DownloadSourceKind::MagnetUri
        )
    });
    match (usenet, torrent) {
        (true, false) => ArrQueueProtocol::Usenet,
        (false, true) => ArrQueueProtocol::Torrent,
        _ => ArrQueueProtocol::Unknown,
    }
}

/// A download protocol as Sonarr and Radarr name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArrQueueProtocol {
    Unknown,
    Usenet,
    Torrent,
}

impl ArrQueueProtocol {
    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Usenet => "usenet",
            Self::Torrent => "torrent",
        }
    }

    /// A `protocol` parameter: the name in any case, or the number of the
    /// Arr protocol enum.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "unknown" | "0" => Some(Self::Unknown),
            "usenet" | "1" => Some(Self::Usenet),
            "torrent" | "2" => Some(Self::Torrent),
            _ => None,
        }
    }
}

/// A queue read as the endpoint received it.
#[derive(Clone, Debug, Default)]
pub struct ArrQueueRequest {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    /// Only downloads of this protocol.
    pub protocol: Option<ArrQueueProtocol>,
}

impl ArrQueueRequest {
    fn page(&self) -> i64 {
        self.page.filter(|page| *page > 0).unwrap_or(1)
    }

    fn page_size(&self) -> i64 {
        self.page_size
            .filter(|size| *size > 0)
            .unwrap_or(ARR_QUEUE_DEFAULT_PAGE_SIZE)
            .min(ARR_QUEUE_MAX_PAGE_SIZE)
    }
}

/// What a `queue/details` read is narrowed to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArrQueueDetailsFilter {
    /// Every record.
    All,
    /// The records of these episodes, by Arr id.
    Episodes(Vec<i64>),
    /// The records of one series or movie, by Arr id.
    Title(i64),
}

/// Sonarr's `QueueStatus`: what the download client reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArrQueueStatus {
    Queued,
    Downloading,
    Paused,
    Completed,
    Warning,
    Failed,
}

impl ArrQueueStatus {
    pub const ALL: [Self; 6] = [
        Self::Queued,
        Self::Downloading,
        Self::Paused,
        Self::Completed,
        Self::Warning,
        Self::Failed,
    ];

    /// The spelling Sonarr and Radarr clients read.
    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Downloading => "downloading",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Warning => "warning",
            Self::Failed => "failed",
        }
    }
}

/// Sonarr's `TrackedDownloadState`: where the download is in its handling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArrTrackedDownloadState {
    Downloading,
    ImportPending,
    Importing,
    Imported,
    ImportBlocked,
    FailedPending,
    Failed,
    Ignored,
}

impl ArrTrackedDownloadState {
    pub const ALL: [Self; 8] = [
        Self::Downloading,
        Self::ImportPending,
        Self::Importing,
        Self::Imported,
        Self::ImportBlocked,
        Self::FailedPending,
        Self::Failed,
        Self::Ignored,
    ];

    /// The spelling Sonarr and Radarr clients read.
    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Downloading => "downloading",
            Self::ImportPending => "importPending",
            Self::Importing => "importing",
            Self::Imported => "imported",
            Self::ImportBlocked => "importBlocked",
            Self::FailedPending => "failedPending",
            Self::Failed => "failed",
            Self::Ignored => "ignored",
        }
    }
}

/// Sonarr's `TrackedDownloadStatus`: whether the download needs attention.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArrTrackedDownloadStatus {
    Ok,
    Warning,
    Error,
}

impl ArrTrackedDownloadStatus {
    pub const ALL: [Self; 3] = [Self::Ok, Self::Warning, Self::Error];

    /// The spelling Sonarr and Radarr clients read.
    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// A queue record's three Arr state fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrQueueStates {
    /// Sonarr's `QueueStatus`: what the client reports.
    pub status: ArrQueueStatus,
    /// Sonarr's `TrackedDownloadState`: where the download is in its handling.
    pub tracked_download_state: ArrTrackedDownloadState,
    /// Sonarr's `TrackedDownloadStatus`: whether it needs attention.
    pub tracked_download_status: ArrTrackedDownloadStatus,
}

/// The Arr state fields of a queue item, from the client's state and
/// Scryer's tracking of the download.
///
/// `status` follows Sonarr's download-client mapping, where a client's
/// verify, repair and unpack steps all report downloading. The tracked state
/// takes the nearest Sonarr state: a download missing from the client's
/// listing is still downloading as far as Sonarr knows, imported-and-seeding
/// is imported, and a dismissed import is ignored. With no tracking yet, it
/// follows the client: a finished download awaits import, a failed one
/// awaits failure handling. The tracked status is Scryer's when known;
/// otherwise a failure is an error, and a client warning, a missing
/// download, a blocked import or failure handling still to run is a warning.
pub fn arr_queue_states(
    state: DownloadQueueState,
    tracked_state: Option<TrackedDownloadState>,
    tracked_status: Option<TrackedDownloadStatus>,
) -> ArrQueueStates {
    let status = match state {
        DownloadQueueState::Queued => ArrQueueStatus::Queued,
        DownloadQueueState::Downloading
        | DownloadQueueState::Verifying
        | DownloadQueueState::Repairing
        | DownloadQueueState::Extracting => ArrQueueStatus::Downloading,
        DownloadQueueState::Paused => ArrQueueStatus::Paused,
        DownloadQueueState::Completed | DownloadQueueState::ImportPending => {
            ArrQueueStatus::Completed
        }
        DownloadQueueState::Warning => ArrQueueStatus::Warning,
        DownloadQueueState::Failed => ArrQueueStatus::Failed,
    };
    let tracked_download_state = match tracked_state {
        Some(TrackedDownloadState::Downloading | TrackedDownloadState::Missing) => {
            ArrTrackedDownloadState::Downloading
        }
        Some(TrackedDownloadState::ImportPending) => ArrTrackedDownloadState::ImportPending,
        Some(TrackedDownloadState::Importing) => ArrTrackedDownloadState::Importing,
        Some(TrackedDownloadState::Imported | TrackedDownloadState::ImportedSeeding) => {
            ArrTrackedDownloadState::Imported
        }
        Some(TrackedDownloadState::ImportBlocked) => ArrTrackedDownloadState::ImportBlocked,
        Some(TrackedDownloadState::FailedPending) => ArrTrackedDownloadState::FailedPending,
        Some(TrackedDownloadState::Failed) => ArrTrackedDownloadState::Failed,
        Some(TrackedDownloadState::ImportDismissed | TrackedDownloadState::Ignored) => {
            ArrTrackedDownloadState::Ignored
        }
        None => match state {
            DownloadQueueState::Completed | DownloadQueueState::ImportPending => {
                ArrTrackedDownloadState::ImportPending
            }
            DownloadQueueState::Failed => ArrTrackedDownloadState::FailedPending,
            DownloadQueueState::Queued
            | DownloadQueueState::Downloading
            | DownloadQueueState::Verifying
            | DownloadQueueState::Repairing
            | DownloadQueueState::Extracting
            | DownloadQueueState::Paused
            | DownloadQueueState::Warning => ArrTrackedDownloadState::Downloading,
        },
    };
    let tracked_download_status = match tracked_status {
        Some(TrackedDownloadStatus::Ok) => ArrTrackedDownloadStatus::Ok,
        Some(TrackedDownloadStatus::Warning) => ArrTrackedDownloadStatus::Warning,
        Some(TrackedDownloadStatus::Error) => ArrTrackedDownloadStatus::Error,
        None if state == DownloadQueueState::Failed
            || tracked_state == Some(TrackedDownloadState::Failed) =>
        {
            ArrTrackedDownloadStatus::Error
        }
        None if state == DownloadQueueState::Warning
            || matches!(
                tracked_state,
                Some(
                    TrackedDownloadState::Missing
                        | TrackedDownloadState::ImportBlocked
                        | TrackedDownloadState::FailedPending
                )
            ) =>
        {
            ArrTrackedDownloadStatus::Warning
        }
        None => ArrTrackedDownloadStatus::Ok,
    };
    ArrQueueStates {
        status,
        tracked_download_state,
        tracked_download_status,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrQueueView {
    pub arr_id: i64,
    /// The release name the client holds.
    pub title: String,
    /// The download client's own id for the job, as history reports it.
    pub download_id: String,
    pub download_client: String,
    pub protocol: ArrQueueProtocol,
    pub states: ArrQueueStates,
    /// Scryer's tracking notes; reported under the release name.
    pub status_messages: Vec<String>,
    pub error_message: Option<String>,
    pub title_arr_id: i64,
    pub episode_arr_id: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrQueuePage {
    pub page: i64,
    pub page_size: i64,
    /// Every record across all pages.
    pub total: i64,
    pub records: Vec<ArrQueueView>,
}

/// One record before its ids are allocated: an item, and for a series one
/// of its episodes.
struct QueueRow {
    item: usize,
    episode_id: Option<String>,
    protocol: ArrQueueProtocol,
}

/// The queue `scope` may read: the items, and their records in order.
struct QueueRows {
    items: Vec<DownloadQueueItem>,
    rows: Vec<QueueRow>,
}

impl AppUseCase {
    /// One page of the queue `scope` may read, soonest to finish first.
    /// `total` counts every record. A page past the end is empty.
    pub async fn arr_compat_queue(
        &self,
        actor: &User,
        request: &ArrQueueRequest,
        scope: &ArrCompatScope,
    ) -> AppResult<ArrQueuePage> {
        let page = request.page();
        let page_size = request.page_size();
        let mut queue = self.arr_compat_queue_rows(actor, scope).await?;
        if let Some(protocol) = request.protocol {
            queue.rows.retain(|row| row.protocol == protocol);
        }
        let total = queue.rows.len() as i64;
        let offset = usize::try_from((page - 1).saturating_mul(page_size)).unwrap_or(usize::MAX);
        let served: Vec<QueueRow> = queue
            .rows
            .drain(..)
            .skip(offset)
            .take(page_size as usize)
            .collect();
        let records = self.arr_compat_queue_views(&queue.items, served).await?;
        Ok(ArrQueuePage {
            page,
            page_size,
            total,
            records,
        })
    }

    /// The queue records `filter` names that `scope` may read, in queue
    /// order. Ids that name nothing read as no records.
    pub async fn arr_compat_queue_details(
        &self,
        actor: &User,
        filter: &ArrQueueDetailsFilter,
        scope: &ArrCompatScope,
    ) -> AppResult<Vec<ArrQueueView>> {
        let mut queue = self.arr_compat_queue_rows(actor, scope).await?;
        match filter {
            ArrQueueDetailsFilter::All => {}
            ArrQueueDetailsFilter::Episodes(arr_ids) => {
                let episodes: HashSet<String> = self
                    .arr_compat()
                    .scryer_ids(ArrIdKind::Episode, arr_ids)
                    .await?
                    .into_values()
                    .collect();
                queue.rows.retain(|row| {
                    row.episode_id
                        .as_ref()
                        .is_some_and(|id| episodes.contains(id))
                });
            }
            ArrQueueDetailsFilter::Title(arr_id) => {
                let title_id = self
                    .arr_compat()
                    .scryer_id(ArrIdKind::Title, *arr_id)
                    .await?;
                let items = &queue.items;
                queue.rows.retain(|row| {
                    title_id.is_some() && items[row.item].title_id.as_deref() == title_id.as_deref()
                });
            }
        }
        self.arr_compat_queue_views(&queue.items, queue.rows).await
    }

    /// Every record of the queue `scope` may read, soonest to finish first:
    /// downloads by the time left (unknown last), then queue order, and a
    /// series download's records by season and episode. Costs one read of
    /// the in-memory queue, one read of the grabs of downloads that name no
    /// single episode, and one episode read.
    async fn arr_compat_queue_rows(
        &self,
        actor: &User,
        scope: &ArrCompatScope,
    ) -> AppResult<QueueRows> {
        let mut items = self
            .arr_compat_queued_items(actor, &scope.library_ids)
            .await?;
        items.sort_by_key(|item| (item.remaining_seconds.is_none(), item.remaining_seconds));
        let episodic = scope
            .facets
            .iter()
            .any(|facet| crate::facet_definition(facet).has_episodes);
        let episodes = if episodic {
            self.arr_compat_queue_episodes(&items).await?
        } else {
            HashMap::new()
        };
        let mut protocols: HashMap<String, ArrQueueProtocol> = HashMap::new();
        let mut rows = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let protocol = self.arr_compat_queue_protocol(item, &mut protocols);
            match episodes.get(&index).filter(|episodes| !episodes.is_empty()) {
                Some(episodes) => rows.extend(episodes.iter().map(|episode_id| QueueRow {
                    item: index,
                    episode_id: Some(episode_id.clone()),
                    protocol,
                })),
                None => rows.push(QueueRow {
                    item: index,
                    episode_id: None,
                    protocol,
                }),
            }
        }
        Ok(QueueRows { items, rows })
    }

    /// The episodes of each series download, by item index, in season and
    /// episode order: the item's own episode, or else every episode its grab
    /// was for. Episodes that no longer exist or belong to another series are
    /// left out.
    async fn arr_compat_queue_episodes(
        &self,
        items: &[DownloadQueueItem],
    ) -> AppResult<HashMap<usize, Vec<String>>> {
        let locator = |item: &DownloadQueueItem| {
            ClientJobLocator::new(
                Some(item.client_id.as_str()),
                &item.client_type,
                &item.download_client_item_id,
            )
        };
        let packs: Vec<ClientJobLocator> = items
            .iter()
            .filter(|item| item.episode_id.is_none())
            .map(locator)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let mut grabbed: HashMap<ClientJobLocator, (String, Vec<String>)> = HashMap::new();
        if !packs.is_empty() {
            for submission in self
                .services
                .workflow
                .download_submissions
                .list_for_client_items(&packs)
                .await?
            {
                if let Some(episode_ids) = submission.scope.episode_ids() {
                    grabbed.insert(
                        ClientJobLocator::from_submission(&submission),
                        (submission.title_id.clone(), episode_ids.to_vec()),
                    );
                }
            }
        }
        let mut wanted: HashMap<usize, Vec<String>> = HashMap::new();
        for (index, item) in items.iter().enumerate() {
            let ids = match &item.episode_id {
                Some(episode_id) => vec![episode_id.clone()],
                None => grabbed
                    .get(&locator(item))
                    .filter(|(title_id, _)| item.title_id.as_deref() == Some(title_id.as_str()))
                    .map(|(_, ids)| ids.clone())
                    .unwrap_or_default(),
            };
            if !ids.is_empty() {
                wanted.insert(index, ids);
            }
        }
        let distinct: Vec<String> = wanted
            .values()
            .flatten()
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        if distinct.is_empty() {
            return Ok(HashMap::new());
        }
        let found: HashMap<String, super::ArrCompatEpisodeRow> = self
            .arr_compat()
            .episodes_by_ids(&distinct)
            .await?
            .into_iter()
            .map(|episode| (episode.id.clone(), episode))
            .collect();
        Ok(wanted
            .into_iter()
            .map(|(index, ids)| {
                let title_id = items[index].title_id.as_deref();
                let mut episodes: Vec<&super::ArrCompatEpisodeRow> = ids
                    .iter()
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .filter_map(|id| found.get(id))
                    .filter(|episode| Some(episode.title_id.as_str()) == title_id)
                    .collect();
                episodes.sort_by_key(|episode| {
                    (
                        parse_number(episode.season_number.as_deref()),
                        parse_number(episode.episode_number.as_deref()),
                        episode.id.clone(),
                    )
                });
                (
                    index,
                    episodes
                        .into_iter()
                        .map(|episode| episode.id.clone())
                        .collect(),
                )
            })
            .collect())
    }

    /// A download's protocol: the only one its client takes, or for a client
    /// that takes both, what the client reports for the job.
    fn arr_compat_queue_protocol(
        &self,
        item: &DownloadQueueItem,
        by_client_type: &mut HashMap<String, ArrQueueProtocol>,
    ) -> ArrQueueProtocol {
        let client = *by_client_type
            .entry(item.client_type.clone())
            .or_insert_with(|| {
                let inputs = crate::accepted_inputs_for_client(
                    &item.client_type,
                    self.services
                        .integrations
                        .download_client_plugin_provider
                        .available(),
                );
                client_protocol(&inputs)
            });
        match (client, item.client_job_protocol) {
            (ArrQueueProtocol::Unknown, Some(ClientJobProtocol::Usenet)) => {
                ArrQueueProtocol::Usenet
            }
            (ArrQueueProtocol::Unknown, Some(ClientJobProtocol::Torrent)) => {
                ArrQueueProtocol::Torrent
            }
            (client, _) => client,
        }
    }

    /// Gives the served records their Arr ids: one batched id read each for
    /// records, titles and episodes.
    async fn arr_compat_queue_views(
        &self,
        items: &[DownloadQueueItem],
        rows: Vec<QueueRow>,
    ) -> AppResult<Vec<ArrQueueView>> {
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let keys: Vec<String> = rows
            .iter()
            .map(|row| {
                queue_record_key(
                    &arr_compat_queue_key(&items[row.item]),
                    row.episode_id.as_deref(),
                )
            })
            .collect();
        let record_ids = self.arr_compat().arr_ids(ArrIdKind::Queue, &keys).await?;
        let distinct = |ids: Vec<&String>| -> Vec<String> {
            let mut seen = HashSet::new();
            ids.into_iter()
                .filter(|id| seen.insert(id.as_str()))
                .cloned()
                .collect()
        };
        let title_ids = self
            .arr_compat()
            .arr_ids(
                ArrIdKind::Title,
                &distinct(
                    rows.iter()
                        .filter_map(|row| items[row.item].title_id.as_ref())
                        .collect(),
                ),
            )
            .await?;
        let episode_ids = self
            .arr_compat()
            .arr_ids(
                ArrIdKind::Episode,
                &distinct(
                    rows.iter()
                        .filter_map(|row| row.episode_id.as_ref())
                        .collect(),
                ),
            )
            .await?;
        rows.into_iter()
            .zip(keys)
            .map(|(row, key)| {
                let item = &items[row.item];
                let title_id = item.title_id.as_deref().unwrap_or_default();
                let client = item.client_name.trim();
                Ok(ArrQueueView {
                    arr_id: arr_id_of(&record_ids, &key)?,
                    title: item.title_name.clone(),
                    download_id: item.download_client_item_id.clone(),
                    download_client: if client.is_empty() {
                        item.client_type.trim().to_owned()
                    } else {
                        client.to_owned()
                    },
                    protocol: row.protocol,
                    states: arr_queue_states(item.state, item.tracked_state, item.tracked_status),
                    status_messages: item.tracked_status_messages.clone(),
                    error_message: item
                        .attention_reason
                        .clone()
                        .filter(|message| !message.trim().is_empty()),
                    title_arr_id: arr_id_of(&title_ids, title_id)?,
                    episode_arr_id: row
                        .episode_id
                        .as_deref()
                        .map(|id| arr_id_of(&episode_ids, id))
                        .transpose()?,
                })
            })
            .collect()
    }

    /// Drops the Arr ids of queue records whose download has left the queue.
    /// Runs only while the queue is known to be complete, so a client that
    /// cannot be read keeps its records' ids. The ids are walked in pages
    /// through the `(kind, scryer_id)` key and the gone ones dropped in one
    /// transaction; with none gone, nothing is written.
    pub async fn prune_arr_compat_queue_ids(&self) -> AppResult<u64> {
        let Some(live) = self.arr_compat_live_queue_keys().await? else {
            return Ok(0);
        };
        let mut gone = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let keys = self
                .arr_compat()
                .arr_id_records_after(ArrIdKind::Queue, after.as_deref(), PRUNE_PAGE)
                .await?;
            let last_page = keys.len() < PRUNE_PAGE;
            after = keys.last().cloned();
            gone.extend(
                keys.into_iter()
                    .filter(|key| !live.contains(download_key_of(key))),
            );
            if last_page {
                break;
            }
        }
        if gone.is_empty() {
            return Ok(0);
        }
        let deleted = self
            .arr_compat()
            .delete_arr_ids(ArrIdKind::Queue, &gone)
            .await?;
        info!(
            deleted,
            "dropped compatibility ids of downloads gone from the queue"
        );
        Ok(deleted)
    }
}

#[cfg(all(test, unit_test_group = "1"))]
mod tests {
    use super::*;

    const QUEUE_STATES: [DownloadQueueState; 10] = [
        DownloadQueueState::Queued,
        DownloadQueueState::Downloading,
        DownloadQueueState::Verifying,
        DownloadQueueState::Repairing,
        DownloadQueueState::Extracting,
        DownloadQueueState::Paused,
        DownloadQueueState::Completed,
        DownloadQueueState::ImportPending,
        DownloadQueueState::Warning,
        DownloadQueueState::Failed,
    ];

    const TRACKED_STATES: [TrackedDownloadState; 11] = [
        TrackedDownloadState::Downloading,
        TrackedDownloadState::Missing,
        TrackedDownloadState::ImportPending,
        TrackedDownloadState::Importing,
        TrackedDownloadState::Imported,
        TrackedDownloadState::ImportedSeeding,
        TrackedDownloadState::ImportBlocked,
        TrackedDownloadState::FailedPending,
        TrackedDownloadState::Failed,
        TrackedDownloadState::ImportDismissed,
        TrackedDownloadState::Ignored,
    ];

    /// Fails to compile when a state is added, so the tables above and the
    /// mapping are revisited with it.
    fn listed(state: DownloadQueueState, tracked: TrackedDownloadState) {
        match state {
            DownloadQueueState::Queued
            | DownloadQueueState::Downloading
            | DownloadQueueState::Verifying
            | DownloadQueueState::Repairing
            | DownloadQueueState::Extracting
            | DownloadQueueState::Paused
            | DownloadQueueState::Completed
            | DownloadQueueState::ImportPending
            | DownloadQueueState::Warning
            | DownloadQueueState::Failed => {}
        }
        match tracked {
            TrackedDownloadState::Downloading
            | TrackedDownloadState::Missing
            | TrackedDownloadState::ImportPending
            | TrackedDownloadState::Importing
            | TrackedDownloadState::Imported
            | TrackedDownloadState::ImportedSeeding
            | TrackedDownloadState::ImportBlocked
            | TrackedDownloadState::FailedPending
            | TrackedDownloadState::Failed
            | TrackedDownloadState::ImportDismissed
            | TrackedDownloadState::Ignored => {}
        }
    }

    #[test]
    fn every_queue_state_field_has_distinct_wire_names() {
        fn distinct(names: Vec<&'static str>) {
            let unique: std::collections::HashSet<_> = names.iter().collect();
            assert_eq!(unique.len(), names.len(), "{names:?}");
        }
        distinct(ArrQueueStatus::ALL.map(ArrQueueStatus::wire_name).to_vec());
        distinct(
            ArrTrackedDownloadState::ALL
                .map(ArrTrackedDownloadState::wire_name)
                .to_vec(),
        );
        distinct(
            ArrTrackedDownloadStatus::ALL
                .map(ArrTrackedDownloadStatus::wire_name)
                .to_vec(),
        );
    }

    #[test]
    fn every_client_state_maps_to_a_sonarr_queue_status() {
        let expected = [
            "queued",
            "downloading",
            "downloading",
            "downloading",
            "downloading",
            "paused",
            "completed",
            "completed",
            "warning",
            "failed",
        ];
        for (state, status) in QUEUE_STATES.into_iter().zip(expected) {
            listed(state, TrackedDownloadState::Downloading);
            assert_eq!(
                arr_queue_states(state, None, None).status.wire_name(),
                status,
                "{state:?}"
            );
        }
    }

    #[test]
    fn every_tracked_state_maps_to_a_sonarr_tracked_state() {
        let expected = [
            "downloading",
            "downloading",
            "importPending",
            "importing",
            "imported",
            "imported",
            "importBlocked",
            "failedPending",
            "failed",
            "ignored",
            "ignored",
        ];
        for (tracked, name) in TRACKED_STATES.into_iter().zip(expected) {
            listed(DownloadQueueState::Downloading, tracked);
            for state in QUEUE_STATES {
                assert_eq!(
                    arr_queue_states(state, Some(tracked), None)
                        .tracked_download_state
                        .wire_name(),
                    name,
                    "{state:?} {tracked:?}"
                );
            }
        }
        // Untracked, the client's state decides.
        let untracked = |state| {
            arr_queue_states(state, None, None)
                .tracked_download_state
                .wire_name()
        };
        for state in QUEUE_STATES {
            let expected = match state {
                DownloadQueueState::Completed | DownloadQueueState::ImportPending => {
                    "importPending"
                }
                DownloadQueueState::Failed => "failedPending",
                _ => "downloading",
            };
            assert_eq!(untracked(state), expected, "{state:?}");
        }
    }

    #[test]
    fn tracked_status_is_scryers_or_follows_the_state() {
        for state in QUEUE_STATES {
            for tracked in TRACKED_STATES.map(Some).into_iter().chain([None]) {
                for (status, name) in [
                    (TrackedDownloadStatus::Ok, "ok"),
                    (TrackedDownloadStatus::Warning, "warning"),
                    (TrackedDownloadStatus::Error, "error"),
                ] {
                    assert_eq!(
                        arr_queue_states(state, tracked, Some(status))
                            .tracked_download_status
                            .wire_name(),
                        name
                    );
                }
                let derived = arr_queue_states(state, tracked, None)
                    .tracked_download_status
                    .wire_name();
                let expected = if state == DownloadQueueState::Failed
                    || tracked == Some(TrackedDownloadState::Failed)
                {
                    "error"
                } else if state == DownloadQueueState::Warning
                    || matches!(
                        tracked,
                        Some(
                            TrackedDownloadState::Missing
                                | TrackedDownloadState::ImportBlocked
                                | TrackedDownloadState::FailedPending
                        )
                    )
                {
                    "warning"
                } else {
                    "ok"
                };
                assert_eq!(derived, expected, "{state:?} {tracked:?}");
            }
        }
    }

    #[test]
    fn paging_defaults_to_ten_and_is_cut_to_the_maximum() {
        let request = |page, page_size| ArrQueueRequest {
            page,
            page_size,
            ..Default::default()
        };
        assert_eq!(request(None, None).page(), 1);
        assert_eq!(request(None, None).page_size(), 10);
        assert_eq!(request(Some(0), Some(0)).page(), 1);
        assert_eq!(request(Some(-2), Some(-1)).page_size(), 10);
        assert_eq!(request(None, Some(5_000)).page_size(), 5_000);
        assert_eq!(request(None, Some(50_000)).page_size(), 5_000);
        assert_eq!(request(Some(4), Some(25)).page(), 4);
    }

    #[test]
    fn protocol_parameters_take_names_and_numbers() {
        assert_eq!(
            ArrQueueProtocol::parse("Usenet"),
            Some(ArrQueueProtocol::Usenet)
        );
        assert_eq!(
            ArrQueueProtocol::parse("2"),
            Some(ArrQueueProtocol::Torrent)
        );
        assert_eq!(
            ArrQueueProtocol::parse("unknown"),
            Some(ArrQueueProtocol::Unknown)
        );
        assert_eq!(ArrQueueProtocol::parse("carrier-pigeon"), None);
    }

    #[test]
    fn a_record_key_gives_back_its_download() {
        let download = "client-1:job:7";
        assert_eq!(download_key_of(&queue_record_key(download, None)), download);
        assert_eq!(
            download_key_of(&queue_record_key(download, Some("episode-1"))),
            download
        );
        assert_ne!(
            queue_record_key(download, None),
            queue_record_key(download, Some("episode-1"))
        );
    }
}
