//! History of the Sonarr/Radarr compatibility API: grabs, failed downloads
//! and imported files, newest first, a page at a time.
//!
//! A grab is a download Scryer submitted to a client; a failed download is
//! such a grab whose tracking ended failed; an import is one file imported
//! from a download. Downloads Scryer did not submit are never grabs, and
//! their imports are not found by `downloadId`. Imports pruned by the import
//! history retention no longer appear. A record's id is allocated the first
//! time the record is served and pruned with the record it names.

use std::collections::{HashMap, HashSet};

use super::{ARR_COMPAT_TITLE_PROJECTION, ArrCompatScope, ArrIdKind, arr_id_of};
use crate::stored_paths::{
    path_to_stored_string, stored_path_to_display_string, stored_path_to_path_buf,
};
use crate::{AppResult, AppUseCase};

/// Records per page when the request names no page size, as in Sonarr.
pub const ARR_HISTORY_DEFAULT_PAGE_SIZE: i64 = 10;
/// The largest page served; a larger page size is cut to it.
pub const ARR_HISTORY_MAX_PAGE_SIZE: i64 = 1_000;
/// The most movies one `movieIds` read may name.
pub const ARR_HISTORY_MAX_MOVIE_IDS: usize = 1_000;

/// The Arr history event types Scryer serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArrHistoryEvent {
    Grabbed,
    DownloadFolderImported,
    DownloadFailed,
}

impl ArrHistoryEvent {
    pub const ALL: [Self; 3] = [
        Self::Grabbed,
        Self::DownloadFolderImported,
        Self::DownloadFailed,
    ];

    /// The event type's number in Sonarr's and Radarr's history enums.
    pub fn wire_code(self) -> i64 {
        match self {
            Self::Grabbed => 1,
            Self::DownloadFolderImported => 3,
            Self::DownloadFailed => 4,
        }
    }

    pub fn from_wire_code(code: i64) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|event| event.wire_code() == code)
    }

    /// The event type as the Arr history serializes it.
    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Grabbed => "grabbed",
            Self::DownloadFolderImported => "downloadFolderImported",
            Self::DownloadFailed => "downloadFailed",
        }
    }

    fn id_kind(self) -> ArrIdKind {
        match self {
            Self::Grabbed => ArrIdKind::HistoryGrab,
            Self::DownloadFolderImported => ArrIdKind::HistoryImport,
            Self::DownloadFailed => ArrIdKind::HistoryFailed,
        }
    }
}

/// One episode and its series.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrHistoryEpisode {
    pub episode_id: String,
    pub title_id: String,
}

/// What a history read is narrowed to. Every filter given applies.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArrHistoryFilter {
    /// The id the download client reports for the job.
    pub download_id: Option<String>,
    pub episode: Option<ArrHistoryEpisode>,
    /// Movies; never empty when given.
    pub title_ids: Option<Vec<String>>,
}

impl ArrHistoryFilter {
    /// No download, episode or movie narrows the read.
    pub fn is_unfiltered(&self) -> bool {
        self.download_id.is_none() && self.episode.is_none() && self.title_ids.is_none()
    }
}

/// One page of history for the store to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrHistoryQuery {
    /// The event types to read, each once; never empty.
    pub events: Vec<ArrHistoryEvent>,
    pub filter: ArrHistoryFilter,
    /// The libraries and facets the endpoint may read; never empty.
    pub library_ids: Vec<String>,
    pub facets: Vec<String>,
    pub offset: i64,
    pub limit: i64,
}

/// One history row as stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrHistoryRow {
    pub event: ArrHistoryEvent,
    /// The download submission of a grab or failure, the import artifact of
    /// an import.
    pub source_id: String,
    pub download_id: Option<String>,
    pub episode_id: Option<String>,
    pub title_id: String,
    pub source_title: Option<String>,
    pub date: String,
    pub file_id: Option<String>,
    /// The folder the download client reported for an import's download.
    pub download_folder: Option<String>,
    /// An import's file path inside `download_folder`.
    pub dropped_path: Option<String>,
    pub imported_path: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArrHistoryRows {
    /// A filtered read counts its rows exactly. An unfiltered read is not
    /// counted: its total is the offset plus the rows returned, plus one when
    /// a further row exists, so it is exact on the last page and otherwise one
    /// past what has been reached. An unfiltered page past the end reports 0.
    pub total: i64,
    pub rows: Vec<ArrHistoryRow>,
}

/// A history read as the endpoint received it.
#[derive(Clone, Debug, Default)]
pub struct ArrHistoryRequest {
    /// Arr event type numbers; `None` reads every served type.
    pub event_codes: Option<Vec<i64>>,
    pub download_id: Option<String>,
    pub episode_arr_id: Option<i64>,
    pub movie_arr_ids: Option<Vec<i64>>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrHistoryView {
    pub arr_id: i64,
    pub event: ArrHistoryEvent,
    pub download_id: Option<String>,
    pub episode_arr_id: Option<i64>,
    pub title_arr_id: i64,
    pub source_title: Option<String>,
    pub date: String,
    pub file_arr_id: Option<i64>,
    pub dropped_path: Option<String>,
    pub imported_path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrHistoryPage {
    pub page: i64,
    pub page_size: i64,
    pub total: i64,
    pub records: Vec<ArrHistoryView>,
}

impl ArrHistoryRequest {
    fn page(&self) -> i64 {
        self.page.filter(|page| *page > 0).unwrap_or(1)
    }

    fn page_size(&self) -> i64 {
        self.page_size
            .filter(|size| *size > 0)
            .unwrap_or(ARR_HISTORY_DEFAULT_PAGE_SIZE)
            .min(ARR_HISTORY_MAX_PAGE_SIZE)
    }

    /// The served event types asked for, in a fixed order.
    fn events(&self) -> Vec<ArrHistoryEvent> {
        match &self.event_codes {
            None => ArrHistoryEvent::ALL.to_vec(),
            Some(codes) => ArrHistoryEvent::ALL
                .into_iter()
                .filter(|event| codes.contains(&event.wire_code()))
                .collect(),
        }
    }
}

impl AppUseCase {
    /// One page of history `scope` may read, newest first. Event types Scryer
    /// does not record, an episode or movie id that names nothing readable,
    /// and a scope without libraries read as an empty page.
    pub async fn arr_compat_history(
        &self,
        request: &ArrHistoryRequest,
        scope: &ArrCompatScope,
    ) -> AppResult<ArrHistoryPage> {
        let page = request.page();
        let page_size = request.page_size();
        let empty = ArrHistoryPage {
            page,
            page_size,
            total: 0,
            records: Vec::new(),
        };
        let events = request.events();
        if events.is_empty() || scope.library_ids.is_empty() || scope.facets.is_empty() {
            return Ok(empty);
        }
        let mut filter = ArrHistoryFilter {
            download_id: request.download_id.clone(),
            ..ArrHistoryFilter::default()
        };
        if let Some(arr_id) = request.episode_arr_id {
            match self.arr_compat_history_episode(arr_id, scope).await? {
                Some(episode) => filter.episode = Some(episode),
                None => return Ok(empty),
            }
        }
        if let Some(arr_ids) = &request.movie_arr_ids {
            let titles = self.arr_compat_titles_by_arr_ids(arr_ids, scope).await?;
            if titles.is_empty() {
                return Ok(empty);
            }
            filter.title_ids = Some(titles.into_iter().map(|(_, title)| title.id).collect());
        }
        let mut library_ids: Vec<String> = scope.library_ids.iter().cloned().collect();
        library_ids.sort();
        let query = ArrHistoryQuery {
            events,
            filter,
            library_ids,
            facets: scope
                .facets
                .iter()
                .map(|facet| facet.as_str().to_owned())
                .collect(),
            offset: (page - 1).saturating_mul(page_size),
            limit: page_size,
        };
        let stored = self.arr_compat().history_page(&query).await?;
        let records = self.arr_compat_history_views(stored.rows, &query).await?;
        Ok(ArrHistoryPage {
            page,
            page_size,
            total: stored.total,
            records,
        })
    }

    /// The episode an Arr id names, when `scope` may read its series.
    async fn arr_compat_history_episode(
        &self,
        arr_id: i64,
        scope: &ArrCompatScope,
    ) -> AppResult<Option<ArrHistoryEpisode>> {
        let Some(episode_id) = self
            .arr_compat()
            .scryer_id(ArrIdKind::Episode, arr_id)
            .await?
        else {
            return Ok(None);
        };
        let Some(episode) = self
            .arr_compat()
            .episodes_by_ids(std::slice::from_ref(&episode_id))
            .await?
            .into_iter()
            .next()
        else {
            return Ok(None);
        };
        let readable = self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(
                std::slice::from_ref(&episode.title_id),
                ARR_COMPAT_TITLE_PROJECTION,
            )
            .await?
            .iter()
            .any(|title| title.id == episode.title_id && scope.allows(title));
        Ok(readable.then_some(ArrHistoryEpisode {
            episode_id: episode.id,
            title_id: episode.title_id,
        }))
    }

    /// Gives one page of rows their Arr ids: one batched id read per event
    /// type, plus one each for episodes, titles and files.
    async fn arr_compat_history_views(
        &self,
        mut rows: Vec<ArrHistoryRow>,
        query: &ArrHistoryQuery,
    ) -> AppResult<Vec<ArrHistoryView>> {
        // A grab of several episodes is found through the episode asked for,
        // and reports that episode, as the Arr records one row per episode.
        if let Some(episode) = &query.filter.episode {
            for row in &mut rows {
                if row.event != ArrHistoryEvent::DownloadFolderImported {
                    row.episode_id = Some(episode.episode_id.clone());
                }
            }
        }
        let mut history_ids = HashMap::new();
        for event in ArrHistoryEvent::ALL {
            let sources: Vec<String> = rows
                .iter()
                .filter(|row| row.event == event)
                .map(|row| row.source_id.clone())
                .collect();
            if !sources.is_empty() {
                history_ids.insert(
                    event,
                    self.arr_compat().arr_ids(event.id_kind(), &sources).await?,
                );
            }
        }
        let distinct = |pick: fn(&ArrHistoryRow) -> Option<&String>| -> Vec<String> {
            let mut seen = HashSet::new();
            rows.iter()
                .filter_map(pick)
                .filter(|id| seen.insert(id.as_str()))
                .cloned()
                .collect()
        };
        let episode_ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::Episode, &distinct(|row| row.episode_id.as_ref()))
            .await?;
        let title_ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::Title, &distinct(|row| Some(&row.title_id)))
            .await?;
        let file_ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::MediaFile, &distinct(|row| row.file_id.as_ref()))
            .await?;
        let no_ids = HashMap::new();
        rows.into_iter()
            .map(|row| {
                let ids = history_ids.get(&row.event).unwrap_or(&no_ids);
                Ok(ArrHistoryView {
                    arr_id: arr_id_of(ids, &row.source_id)?,
                    event: row.event,
                    download_id: row.download_id,
                    episode_arr_id: row
                        .episode_id
                        .as_deref()
                        .map(|id| arr_id_of(&episode_ids, id))
                        .transpose()?,
                    title_arr_id: arr_id_of(&title_ids, &row.title_id)?,
                    source_title: row.source_title,
                    date: row.date,
                    file_arr_id: row
                        .file_id
                        .as_deref()
                        .map(|id| arr_id_of(&file_ids, id))
                        .transpose()?,
                    dropped_path: row
                        .dropped_path
                        .as_deref()
                        .map(|path| dropped_path(row.download_folder.as_deref(), path)),
                    imported_path: row.imported_path,
                })
            })
            .collect()
    }
}

/// The path an import took its file from, as an Arr reports `droppedPath`:
/// the file's path inside the folder its download client reported, joined to
/// that folder. Without the folder it is the file's path inside the download.
fn dropped_path(download_folder: Option<&str>, relative_path: &str) -> String {
    let Some(folder) = download_folder.filter(|folder| !folder.is_empty()) else {
        return relative_path.to_owned();
    };
    stored_path_to_display_string(&path_to_stored_string(
        stored_path_to_path_buf(folder).join(stored_path_to_path_buf(relative_path)),
    ))
}

#[cfg(all(test, unit_test_group = "1"))]
mod tests {
    use super::*;

    #[test]
    fn dropped_path_joins_the_client_folder() {
        assert_eq!(
            dropped_path(Some("/downloads/tv/Show.S01E01"), "Show.S01E01.mkv"),
            "/downloads/tv/Show.S01E01/Show.S01E01.mkv"
        );
        assert_eq!(
            dropped_path(Some("/downloads/tv/Show.S01"), "Season 1/Show.S01E02.mkv"),
            "/downloads/tv/Show.S01/Season 1/Show.S01E02.mkv"
        );
        assert_eq!(dropped_path(None, "Show.S01E01.mkv"), "Show.S01E01.mkv");
        assert_eq!(dropped_path(Some(""), "Show.S01E01.mkv"), "Show.S01E01.mkv");
    }

    #[test]
    fn event_codes_round_trip_and_only_served_types_are_read() {
        for event in ArrHistoryEvent::ALL {
            assert_eq!(
                ArrHistoryEvent::from_wire_code(event.wire_code()),
                Some(event)
            );
        }
        assert_eq!(ArrHistoryEvent::from_wire_code(2), None);
        let request = ArrHistoryRequest {
            event_codes: Some(vec![4, 2, 1, 4]),
            ..Default::default()
        };
        assert_eq!(
            request.events(),
            vec![ArrHistoryEvent::Grabbed, ArrHistoryEvent::DownloadFailed]
        );
        let unserved = ArrHistoryRequest {
            event_codes: Some(vec![5, 6]),
            ..Default::default()
        };
        assert!(unserved.events().is_empty());
        assert_eq!(ArrHistoryRequest::default().events().len(), 3);
    }

    #[test]
    fn paging_defaults_to_ten_and_is_cut_to_the_maximum() {
        let request = |page, page_size| ArrHistoryRequest {
            page,
            page_size,
            ..Default::default()
        };
        assert_eq!(request(None, None).page(), 1);
        assert_eq!(request(None, None).page_size(), 10);
        assert_eq!(request(Some(0), Some(0)).page(), 1);
        assert_eq!(request(Some(-3), Some(-1)).page_size(), 10);
        assert_eq!(request(None, Some(1_000)).page_size(), 1_000);
        assert_eq!(request(None, Some(5_000)).page_size(), 1_000);
        assert_eq!(request(Some(3), Some(25)).page(), 3);
    }
}
