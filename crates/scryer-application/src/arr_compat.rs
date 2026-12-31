//! Catalog reads for the Sonarr/Radarr compatibility API.
//!
//! Arr clients address records by integer id and keep those ids between
//! calls. Scryer's records are keyed by text, so every record served through
//! the compatibility API is given an integer the first time it is served and
//! keeps it for good ([`ArrCompatRepository::arr_ids`]). Paths and sizes come
//! from the catalog only; nothing here touches the filesystem.

use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use scryer_domain::{Library, MediaFacet, Title};

use crate::{AppError, AppResult, AppUseCase, TitleListProjection, TitleRowProjection};

mod commands;
mod download_clients;
mod files;
mod history;
mod history_failed;
mod queue;
pub mod refusal;

pub use commands::{
    ARR_COMMAND_MAX_IDS, ArrCommandName, ArrCommandStarted, ArrCommandStatus, ArrCommandView,
};
pub use download_clients::{ArrDownloadClientTest, ArrDownloadClientView};
pub use files::{ARR_FILE_DELETE_MAX_IDS, ArrFileDeleteOutcome};
pub use history::{
    ARR_HISTORY_DEFAULT_PAGE_SIZE, ARR_HISTORY_MAX_MOVIE_IDS, ARR_HISTORY_MAX_PAGE_SIZE,
    ArrHistoryEpisode, ArrHistoryEvent, ArrHistoryFilter, ArrHistoryPage, ArrHistoryQuery,
    ArrHistoryRequest, ArrHistoryRow, ArrHistoryRows, ArrHistoryView,
};
pub use history_failed::{ArrHistoryGrab, ArrHistoryGrabRecord, ArrHistoryTitleRef};
pub use queue::{
    ARR_QUEUE_DEFAULT_PAGE_SIZE, ARR_QUEUE_MAX_EPISODE_IDS, ARR_QUEUE_MAX_PAGE_SIZE,
    ArrQueueDetailsFilter, ArrQueuePage, ArrQueueProtocol, ArrQueueRequest, ArrQueueStates,
    ArrQueueStatus, ArrQueueView, ArrTrackedDownloadState, ArrTrackedDownloadStatus,
    arr_queue_states, queue_record_key,
};

/// The kind of record an Arr integer id names. The ids of all kinds come from
/// one sequence, so an integer names at most one record of any kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArrIdKind {
    RootFolder,
    Title,
    Episode,
    MediaFile,
    /// A grab, keyed by its download submission.
    HistoryGrab,
    /// A failed download, keyed by its download submission.
    HistoryFailed,
    /// An imported file, keyed by its import artifact.
    HistoryImport,
    /// A queue record: one download in a client's queue, and for a series one
    /// of its episodes. Keyed as [`queue_record_key`] builds it.
    Queue,
    /// A configured download client, keyed by its Scryer id.
    DownloadClient,
}

impl ArrIdKind {
    /// The kinds of the history records `GET /api/v3/history` serves.
    pub const HISTORY: [Self; 3] = [Self::HistoryGrab, Self::HistoryFailed, Self::HistoryImport];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::RootFolder => "root_folder",
            Self::Title => "title",
            Self::Episode => "episode",
            Self::MediaFile => "media_file",
            Self::HistoryGrab => "history_grab",
            Self::HistoryFailed => "history_failed",
            Self::HistoryImport => "history_import",
            Self::Queue => "queue",
            Self::DownloadClient => "download_client",
        }
    }
}

/// A media file as the compatibility API reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrCompatFileRow {
    pub id: String,
    pub title_id: String,
    pub path: String,
    pub size_bytes: i64,
    pub primary: bool,
    pub created_at: String,
}

/// An episode as the compatibility API reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrCompatEpisodeRow {
    pub id: String,
    pub title_id: String,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub monitored: bool,
}

/// One link between a live media file and an episode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrCompatEpisodeLink {
    pub file_id: String,
    pub episode_id: String,
    pub primary: bool,
    pub season_number: Option<String>,
}

/// Which episode links to read.
#[derive(Clone, Copy, Debug)]
pub enum ArrEpisodeLinkScope<'a> {
    Title(&'a str),
    File(&'a str),
    Episodes(&'a [String]),
}

/// A command as stored: who posted it, and the runs it started in the order
/// their ids were named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrCommandRecord {
    pub actor_user_id: String,
    pub run_ids: Vec<String>,
}

/// The job-run columns a command reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrCommandRunRow {
    pub id: String,
    pub status: crate::JobRunStatus,
    pub actor_user_id: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub progress_json: Option<String>,
}

#[async_trait]
pub trait ArrCompatRepository: Send + Sync {
    /// The Arr id of each record in `scryer_ids`, allocating ids for records
    /// that have none yet. A read that finds every id allocated writes nothing.
    async fn arr_ids(
        &self,
        kind: ArrIdKind,
        scryer_ids: &[String],
    ) -> AppResult<HashMap<String, i64>>;

    /// The Scryer record an Arr id was allocated for, if any.
    async fn scryer_id(&self, kind: ArrIdKind, arr_id: i64) -> AppResult<Option<String>>;

    /// The Scryer record of each Arr id in `arr_ids` that names one of `kind`.
    async fn scryer_ids(&self, kind: ArrIdKind, arr_ids: &[i64])
    -> AppResult<HashMap<i64, String>>;

    /// The episodes among `episode_ids` that exist.
    async fn episodes_by_ids(&self, episode_ids: &[String]) -> AppResult<Vec<ArrCompatEpisodeRow>>;

    /// Stores a command posted by `actor_user_id` that started `run_ids`, and
    /// returns its new Arr id. Every call allocates a new id.
    async fn create_command(&self, actor_user_id: &str, run_ids: &[String]) -> AppResult<i64>;

    /// The command with Arr id `arr_id`, if it is still kept.
    async fn command(&self, arr_id: i64) -> AppResult<Option<ArrCommandRecord>>;

    /// The job runs among `run_ids` that still exist.
    async fn command_runs(&self, run_ids: &[String]) -> AppResult<Vec<ArrCommandRunRow>>;

    /// The live (not recycled, not an upgrade replacement) media files of the
    /// given titles.
    async fn live_files_for_titles(&self, title_ids: &[String])
    -> AppResult<Vec<ArrCompatFileRow>>;

    /// One live media file.
    async fn live_file(&self, file_id: &str) -> AppResult<Option<ArrCompatFileRow>>;

    /// The live media files among `file_ids`.
    async fn live_files(&self, file_ids: &[String]) -> AppResult<Vec<ArrCompatFileRow>>;

    /// Every episode of one title.
    async fn title_episodes(&self, title_id: &str) -> AppResult<Vec<ArrCompatEpisodeRow>>;

    /// The links between live media files and episodes in `scope`.
    async fn episode_links(
        &self,
        scope: ArrEpisodeLinkScope<'_>,
    ) -> AppResult<Vec<ArrCompatEpisodeLink>>;

    /// One page of grab, failed-download and import history, newest first,
    /// with the number of rows across all pages.
    async fn history_page(&self, query: &ArrHistoryQuery) -> AppResult<ArrHistoryRows>;

    /// The kind and Scryer record of the history record (one of
    /// [`ArrIdKind::HISTORY`]) an Arr id was allocated for, if any.
    async fn history_record_id(&self, arr_id: i64) -> AppResult<Option<(ArrIdKind, String)>>;

    /// The history record of `kind` keyed `scryer_id` and the grab Scryer
    /// made for its download, if the record still exists.
    async fn history_grab(
        &self,
        kind: ArrIdKind,
        scryer_id: &str,
    ) -> AppResult<Option<ArrHistoryGrabRecord>>;

    /// Up to `limit` Scryer records of `kind` that hold an Arr id, in order,
    /// starting after `after`.
    async fn arr_id_records_after(
        &self,
        kind: ArrIdKind,
        after: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;

    /// Drops the Arr ids of `scryer_ids` of `kind`, in one transaction, and
    /// returns how many went. An empty list writes nothing.
    async fn delete_arr_ids(&self, kind: ArrIdKind, scryer_ids: &[String]) -> AppResult<u64>;
}

/// The repository an assembly without the compatibility store answers with.
pub(crate) struct NullArrCompatRepository;

fn unconfigured() -> AppError {
    AppError::Repository("the Arr compatibility store is not configured".into())
}

#[async_trait]
impl ArrCompatRepository for NullArrCompatRepository {
    async fn arr_ids(&self, _: ArrIdKind, _: &[String]) -> AppResult<HashMap<String, i64>> {
        Err(unconfigured())
    }
    async fn scryer_id(&self, _: ArrIdKind, _: i64) -> AppResult<Option<String>> {
        Err(unconfigured())
    }
    async fn scryer_ids(&self, _: ArrIdKind, _: &[i64]) -> AppResult<HashMap<i64, String>> {
        Err(unconfigured())
    }
    async fn episodes_by_ids(&self, _: &[String]) -> AppResult<Vec<ArrCompatEpisodeRow>> {
        Err(unconfigured())
    }
    async fn create_command(&self, _: &str, _: &[String]) -> AppResult<i64> {
        Err(unconfigured())
    }
    async fn command(&self, _: i64) -> AppResult<Option<ArrCommandRecord>> {
        Err(unconfigured())
    }
    async fn command_runs(&self, _: &[String]) -> AppResult<Vec<ArrCommandRunRow>> {
        Err(unconfigured())
    }
    async fn live_files_for_titles(&self, _: &[String]) -> AppResult<Vec<ArrCompatFileRow>> {
        Err(unconfigured())
    }
    async fn live_file(&self, _: &str) -> AppResult<Option<ArrCompatFileRow>> {
        Err(unconfigured())
    }
    async fn live_files(&self, _: &[String]) -> AppResult<Vec<ArrCompatFileRow>> {
        Err(unconfigured())
    }
    async fn title_episodes(&self, _: &str) -> AppResult<Vec<ArrCompatEpisodeRow>> {
        Err(unconfigured())
    }
    async fn episode_links(
        &self,
        _: ArrEpisodeLinkScope<'_>,
    ) -> AppResult<Vec<ArrCompatEpisodeLink>> {
        Err(unconfigured())
    }
    async fn history_page(&self, _: &ArrHistoryQuery) -> AppResult<ArrHistoryRows> {
        Err(unconfigured())
    }
    async fn history_record_id(&self, _: i64) -> AppResult<Option<(ArrIdKind, String)>> {
        Err(unconfigured())
    }
    async fn history_grab(&self, _: ArrIdKind, _: &str) -> AppResult<Option<ArrHistoryGrabRecord>> {
        Err(unconfigured())
    }
    async fn arr_id_records_after(
        &self,
        _: ArrIdKind,
        _: Option<&str>,
        _: usize,
    ) -> AppResult<Vec<String>> {
        Err(unconfigured())
    }
    async fn delete_arr_ids(&self, _: ArrIdKind, _: &[String]) -> AppResult<u64> {
        Err(unconfigured())
    }
}

/// The libraries and facets one compatibility endpoint may read.
#[derive(Clone, Debug)]
pub struct ArrCompatScope {
    pub library_ids: HashSet<String>,
    pub facets: Vec<MediaFacet>,
}

impl ArrCompatScope {
    pub fn allows(&self, title: &Title) -> bool {
        self.library_ids.contains(&title.library_id) && self.facets.contains(&title.facet)
    }
}

/// The title columns the compatibility API emits.
pub const ARR_COMPAT_TITLE_PROJECTION: TitleListProjection = TitleListProjection {
    include_external_ids: true,
    include_canonical_tags: false,
    row: TitleRowProjection {
        name: true,
        monitored: true,
        tags: false,
        root_folder_id: false,
        created_by: false,
        created_at: false,
        year: false,
        overview: false,
        poster: false,
        background: false,
        sort_title: false,
        catalog_sort_key: false,
        slug: false,
        imdb_id: true,
        runtime_minutes: false,
        popularity: false,
        content_status: false,
        language: false,
        first_aired: false,
        network: false,
        studio: false,
        country: false,
        aliases: true,
        tagged_aliases: false,
        metadata_language: false,
        metadata_fetched_at: false,
        min_availability: false,
        digital_release_date: false,
        movie_release_dates: false,
        folder_path: true,
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrRootFolderView {
    pub arr_id: i64,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrFileView {
    pub arr_id: i64,
    pub title_arr_id: i64,
    pub path: String,
    /// The path below the title folder, when the file lies inside it.
    pub relative_path: Option<String>,
    pub size_bytes: i64,
    /// The lowest season among the episodes the file is linked to.
    pub season_number: Option<i32>,
}

#[derive(Clone, Debug)]
pub struct ArrTitleView {
    pub arr_id: i64,
    pub title: Title,
    /// The movie's file, for a movie that has one. Always `None` for series.
    pub movie_file: Option<ArrFileView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrEpisodeView {
    pub arr_id: i64,
    pub series_arr_id: i64,
    pub season_number: Option<i32>,
    pub episode_number: Option<i32>,
    pub file_arr_id: Option<i64>,
    pub monitored: bool,
}

/// `path` relative to `folder`, when it lies inside it.
fn relative_to(folder: Option<&str>, path: &str) -> Option<String> {
    let folder = folder?.trim_end_matches(['/', '\\']);
    if folder.is_empty() {
        return None;
    }
    let rest = path.strip_prefix(folder)?;
    let rest = rest.strip_prefix(['/', '\\'])?;
    (!rest.is_empty()).then(|| rest.to_owned())
}

fn parse_number(value: Option<&str>) -> Option<i32> {
    value.and_then(|value| value.trim().parse().ok())
}

/// The file a movie reports: a primary file before an additional one, then
/// the largest, then the newest.
fn movie_file_rank(file: &ArrCompatFileRow) -> impl Ord + '_ {
    (
        file.primary,
        file.size_bytes,
        file.created_at.as_str(),
        file.id.as_str(),
    )
}

impl AppUseCase {
    fn arr_compat(&self) -> &dyn ArrCompatRepository {
        self.services.catalog.arr_compat.as_ref()
    }

    /// The roots of `libraries`, each with its Arr id.
    pub async fn arr_compat_root_folders(
        &self,
        libraries: &[Library],
    ) -> AppResult<Vec<ArrRootFolderView>> {
        let roots: Vec<_> = libraries
            .iter()
            .flat_map(|library| library.roots.iter())
            .collect();
        let ids = self
            .arr_compat()
            .arr_ids(
                ArrIdKind::RootFolder,
                &roots.iter().map(|root| root.id.clone()).collect::<Vec<_>>(),
            )
            .await?;
        roots
            .into_iter()
            .map(|root| {
                Ok(ArrRootFolderView {
                    arr_id: arr_id_of(&ids, &root.id)?,
                    path: root.path.clone(),
                })
            })
            .collect()
    }

    /// Gives one page of titles their Arr ids and, for movies, their file.
    /// A page costs one id read (and one allocation when new titles appear),
    /// plus, for movies, one file read and one file id read.
    pub async fn arr_compat_titles(
        &self,
        titles: Vec<Title>,
        with_movie_files: bool,
    ) -> AppResult<Vec<ArrTitleView>> {
        let title_ids: Vec<String> = titles.iter().map(|title| title.id.clone()).collect();
        let ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::Title, &title_ids)
            .await?;
        let mut movie_files: HashMap<String, ArrCompatFileRow> = HashMap::new();
        if with_movie_files && !title_ids.is_empty() {
            for file in self.arr_compat().live_files_for_titles(&title_ids).await? {
                let better = movie_files
                    .get(&file.title_id)
                    .is_none_or(|current| movie_file_rank(&file) > movie_file_rank(current));
                if better {
                    movie_files.insert(file.title_id.clone(), file);
                }
            }
        }
        let file_ids = self
            .arr_compat()
            .arr_ids(
                ArrIdKind::MediaFile,
                &movie_files
                    .values()
                    .map(|file| file.id.clone())
                    .collect::<Vec<_>>(),
            )
            .await?;
        titles
            .into_iter()
            .map(|title| {
                let arr_id = arr_id_of(&ids, &title.id)?;
                let movie_file = movie_files
                    .remove(&title.id)
                    .map(|file| file_view(file, arr_id, &file_ids, &title, None))
                    .transpose()?;
                Ok(ArrTitleView {
                    arr_id,
                    title,
                    movie_file,
                })
            })
            .collect()
    }

    /// The title an Arr id names, when `scope` may read it.
    pub async fn arr_compat_title(
        &self,
        arr_id: i64,
        scope: &ArrCompatScope,
    ) -> AppResult<Option<Title>> {
        let Some(title_id) = self
            .arr_compat()
            .scryer_id(ArrIdKind::Title, arr_id)
            .await?
        else {
            return Ok(None);
        };
        self.arr_compat_scoped_title(&title_id, scope).await
    }

    async fn arr_compat_scoped_title(
        &self,
        title_id: &str,
        scope: &ArrCompatScope,
    ) -> AppResult<Option<Title>> {
        Ok(self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(&[title_id.to_owned()], ARR_COMPAT_TITLE_PROJECTION)
            .await?
            .into_iter()
            .find(|title| title.id == title_id && scope.allows(title)))
    }

    /// The live files of one title. Episode files carry the lowest season of
    /// the episodes they are linked to.
    pub async fn arr_compat_title_files(
        &self,
        title: &Title,
        title_arr_id: i64,
        with_seasons: bool,
    ) -> AppResult<Vec<ArrFileView>> {
        let seasons = if with_seasons {
            lowest_seasons(
                self.arr_compat()
                    .episode_links(ArrEpisodeLinkScope::Title(&title.id))
                    .await?,
            )
        } else {
            HashMap::new()
        };
        self.arr_compat_file_views(&[(title_arr_id, title)], &seasons)
            .await
    }

    /// The live files of the titles `arr_ids` name that `scope` may read,
    /// title by title in the order asked. Ids that name nothing readable are
    /// left out. A call costs a fixed number of batched reads whatever the
    /// number of ids.
    pub async fn arr_compat_files_by_title_arr_ids(
        &self,
        arr_ids: &[i64],
        scope: &ArrCompatScope,
    ) -> AppResult<Vec<ArrFileView>> {
        let titles = self.arr_compat_titles_by_arr_ids(arr_ids, scope).await?;
        if titles.is_empty() {
            return Ok(Vec::new());
        }
        let titles: Vec<(i64, &Title)> = titles
            .iter()
            .map(|(arr_id, title)| (*arr_id, title))
            .collect();
        self.arr_compat_file_views(&titles, &HashMap::new()).await
    }

    /// The live files of `titles`, title by title in the order given and by
    /// path within a title.
    async fn arr_compat_file_views(
        &self,
        titles: &[(i64, &Title)],
        seasons: &HashMap<String, i32>,
    ) -> AppResult<Vec<ArrFileView>> {
        let title_ids: Vec<String> = titles.iter().map(|(_, title)| title.id.clone()).collect();
        let files = self.arr_compat().live_files_for_titles(&title_ids).await?;
        let file_ids = self
            .arr_compat()
            .arr_ids(
                ArrIdKind::MediaFile,
                &files.iter().map(|file| file.id.clone()).collect::<Vec<_>>(),
            )
            .await?;
        let mut files_by_title: HashMap<String, Vec<ArrCompatFileRow>> = HashMap::new();
        for file in files {
            files_by_title
                .entry(file.title_id.clone())
                .or_default()
                .push(file);
        }
        let mut views = Vec::new();
        for (title_arr_id, title) in titles {
            let mut files = files_by_title.remove(&title.id).unwrap_or_default();
            files.sort_by(|left, right| left.path.cmp(&right.path));
            for file in files {
                let season = seasons.get(&file.id).copied();
                views.push(file_view(file, *title_arr_id, &file_ids, title, season)?);
            }
        }
        Ok(views)
    }

    /// The live file an Arr id names, with its title, when `scope` may read
    /// the title.
    pub async fn arr_compat_file(
        &self,
        arr_id: i64,
        scope: &ArrCompatScope,
        with_season: bool,
    ) -> AppResult<Option<(Title, ArrFileView)>> {
        let Some(file_id) = self
            .arr_compat()
            .scryer_id(ArrIdKind::MediaFile, arr_id)
            .await?
        else {
            return Ok(None);
        };
        let Some(file) = self.arr_compat().live_file(&file_id).await? else {
            return Ok(None);
        };
        let Some(title) = self.arr_compat_scoped_title(&file.title_id, scope).await? else {
            return Ok(None);
        };
        let season = if with_season {
            lowest_seasons(
                self.arr_compat()
                    .episode_links(ArrEpisodeLinkScope::File(&file.id))
                    .await?,
            )
            .get(&file.id)
            .copied()
        } else {
            None
        };
        let title_ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::Title, std::slice::from_ref(&title.id))
            .await?;
        let title_arr_id = arr_id_of(&title_ids, &title.id)?;
        let file_ids = HashMap::from([(file.id.clone(), arr_id)]);
        let view = file_view(file, title_arr_id, &file_ids, &title, season)?;
        Ok(Some((title, view)))
    }

    /// The episodes of one series, in season and episode order. Each reports
    /// the live file that is its primary link, or else the first other live
    /// file linked to it.
    pub async fn arr_compat_episodes(
        &self,
        title: &Title,
        series_arr_id: i64,
    ) -> AppResult<Vec<ArrEpisodeView>> {
        let episodes = self.arr_compat().title_episodes(&title.id).await?;
        let episode_file = episode_files(
            self.arr_compat()
                .episode_links(ArrEpisodeLinkScope::Title(&title.id))
                .await?,
        );
        let episode_ids = self
            .arr_compat()
            .arr_ids(
                ArrIdKind::Episode,
                &episodes
                    .iter()
                    .map(|episode| episode.id.clone())
                    .collect::<Vec<_>>(),
            )
            .await?;
        let mut linked_files: Vec<String> = episode_file
            .values()
            .map(|(_, file_id)| file_id.clone())
            .collect();
        linked_files.sort();
        linked_files.dedup();
        let file_ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::MediaFile, &linked_files)
            .await?;
        let mut views = episodes
            .into_iter()
            .map(|episode| {
                let file_arr_id = episode_file
                    .get(&episode.id)
                    .map(|(_, file_id)| arr_id_of(&file_ids, file_id))
                    .transpose()?;
                Ok(ArrEpisodeView {
                    arr_id: arr_id_of(&episode_ids, &episode.id)?,
                    series_arr_id,
                    season_number: parse_number(episode.season_number.as_deref()),
                    episode_number: parse_number(episode.episode_number.as_deref()),
                    file_arr_id,
                    monitored: episode.monitored,
                })
            })
            .collect::<AppResult<Vec<_>>>()?;
        views.sort_by_key(|view| (view.season_number, view.episode_number, view.arr_id));
        Ok(views)
    }

    /// The episodes `arr_ids` name that `scope` may read, in the order asked,
    /// each once. Ids that name nothing, another kind or a title outside
    /// `scope` are left out. A call costs a fixed number of batched reads
    /// whatever the number of ids.
    pub async fn arr_compat_episodes_by_arr_ids(
        &self,
        arr_ids: &[i64],
        scope: &ArrCompatScope,
    ) -> AppResult<Vec<ArrScopedEpisode>> {
        let names = self
            .arr_compat()
            .scryer_ids(ArrIdKind::Episode, arr_ids)
            .await?;
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let wanted: Vec<String> = names.values().cloned().collect();
        let episodes = self.arr_compat().episodes_by_ids(&wanted).await?;
        let mut title_ids: Vec<String> = episodes.iter().map(|e| e.title_id.clone()).collect();
        title_ids.sort();
        title_ids.dedup();
        let titles: HashMap<String, Title> = self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(&title_ids, ARR_COMPAT_TITLE_PROJECTION)
            .await?
            .into_iter()
            .filter(|title| scope.allows(title))
            .map(|title| (title.id.clone(), title))
            .collect();
        let episodes: HashMap<String, ArrCompatEpisodeRow> = episodes
            .into_iter()
            .filter(|episode| titles.contains_key(&episode.title_id))
            .map(|episode| (episode.id.clone(), episode))
            .collect();
        if episodes.is_empty() {
            return Ok(Vec::new());
        }
        let readable: Vec<String> = episodes.keys().cloned().collect();
        let episode_file = episode_files(
            self.arr_compat()
                .episode_links(ArrEpisodeLinkScope::Episodes(&readable))
                .await?,
        );
        let mut linked_files: Vec<String> = episode_file
            .values()
            .map(|(_, file_id)| file_id.clone())
            .collect();
        linked_files.sort();
        linked_files.dedup();
        let file_ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::MediaFile, &linked_files)
            .await?;
        let readable_titles: Vec<String> = titles.keys().cloned().collect();
        let title_arr_ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::Title, &readable_titles)
            .await?;
        let mut seen = HashSet::new();
        let mut found = Vec::new();
        for arr_id in arr_ids {
            if !seen.insert(*arr_id) {
                continue;
            }
            let Some(episode) = names.get(arr_id).and_then(|id| episodes.get(id)) else {
                continue;
            };
            let Some(title) = titles.get(&episode.title_id) else {
                continue;
            };
            let file_arr_id = episode_file
                .get(&episode.id)
                .map(|(_, file_id)| arr_id_of(&file_ids, file_id))
                .transpose()?;
            found.push(ArrScopedEpisode {
                episode_id: episode.id.clone(),
                title: title.clone(),
                view: ArrEpisodeView {
                    arr_id: *arr_id,
                    series_arr_id: arr_id_of(&title_arr_ids, &title.id)?,
                    season_number: parse_number(episode.season_number.as_deref()),
                    episode_number: parse_number(episode.episode_number.as_deref()),
                    file_arr_id,
                    monitored: episode.monitored,
                },
            });
        }
        Ok(found)
    }

    /// The titles `arr_ids` name that `scope` may read, in the order asked,
    /// each once; ids that name nothing readable are left out.
    pub async fn arr_compat_titles_by_arr_ids(
        &self,
        arr_ids: &[i64],
        scope: &ArrCompatScope,
    ) -> AppResult<Vec<(i64, Title)>> {
        let names = self
            .arr_compat()
            .scryer_ids(ArrIdKind::Title, arr_ids)
            .await?;
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<String> = names.values().cloned().collect();
        let titles: HashMap<String, Title> = self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(&ids, ARR_COMPAT_TITLE_PROJECTION)
            .await?
            .into_iter()
            .filter(|title| scope.allows(title))
            .map(|title| (title.id.clone(), title))
            .collect();
        let mut seen = HashSet::new();
        Ok(arr_ids
            .iter()
            .filter(|arr_id| seen.insert(**arr_id))
            .filter_map(|arr_id| {
                let title = titles.get(names.get(arr_id)?)?;
                Some((*arr_id, title.clone()))
            })
            .collect())
    }
}

/// An episode read by its Arr id, with the Scryer records behind it.
#[derive(Clone, Debug)]
pub struct ArrScopedEpisode {
    pub episode_id: String,
    pub title: Title,
    pub view: ArrEpisodeView,
}

/// The file each episode reports: its primary link, or else the first other
/// live file linked to it.
fn episode_files(links: Vec<ArrCompatEpisodeLink>) -> HashMap<String, (bool, String)> {
    let mut episode_file: HashMap<String, (bool, String)> = HashMap::new();
    for link in links {
        let better = episode_file
            .get(&link.episode_id)
            .is_none_or(|(primary, file_id)| {
                (link.primary, std::cmp::Reverse(&link.file_id))
                    > (*primary, std::cmp::Reverse(file_id))
            });
        if better {
            episode_file.insert(link.episode_id, (link.primary, link.file_id));
        }
    }
    episode_file
}

fn arr_id_of(ids: &HashMap<String, i64>, scryer_id: &str) -> AppResult<i64> {
    ids.get(scryer_id).copied().ok_or_else(|| {
        AppError::Repository(format!(
            "no Arr compatibility id was allocated for {scryer_id}"
        ))
    })
}

fn lowest_seasons(links: Vec<ArrCompatEpisodeLink>) -> HashMap<String, i32> {
    let mut seasons: HashMap<String, i32> = HashMap::new();
    for link in links {
        if let Some(season) = parse_number(link.season_number.as_deref()) {
            seasons
                .entry(link.file_id)
                .and_modify(|current| *current = (*current).min(season))
                .or_insert(season);
        }
    }
    seasons
}

fn file_view(
    file: ArrCompatFileRow,
    title_arr_id: i64,
    file_ids: &HashMap<String, i64>,
    title: &Title,
    season_number: Option<i32>,
) -> AppResult<ArrFileView> {
    Ok(ArrFileView {
        arr_id: arr_id_of(file_ids, &file.id)?,
        title_arr_id,
        relative_path: relative_to(title.folder_path.as_deref(), &file.path),
        path: file.path,
        size_bytes: file.size_bytes,
        season_number,
    })
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;

    #[test]
    fn relative_paths_only_inside_the_title_folder() {
        assert_eq!(
            relative_to(
                Some("/media/Quiet Harbour (2020)"),
                "/media/Quiet Harbour (2020)/a.mkv"
            ),
            Some("a.mkv".into())
        );
        assert_eq!(
            relative_to(
                Some("/media/Quiet Harbour/"),
                "/media/Quiet Harbour/S01/e.mkv"
            ),
            Some("S01/e.mkv".into())
        );
        assert_eq!(
            relative_to(Some("/media/Quiet Harbour"), "/media/Quiet Harbour 2/a.mkv"),
            None
        );
        assert_eq!(relative_to(None, "/media/a.mkv"), None);
        assert_eq!(
            relative_to(Some("D:\\Media\\Lantern"), "D:\\Media\\Lantern\\a.mkv"),
            Some("a.mkv".into())
        );
    }

    #[test]
    fn movie_file_prefers_primary_then_largest() {
        let file = |id: &str, primary, size| ArrCompatFileRow {
            id: id.into(),
            title_id: "t".into(),
            path: format!("/m/{id}"),
            size_bytes: size,
            primary,
            created_at: "2024-01-01T00:00:00Z".into(),
        };
        let additional = file("a", false, 900);
        let small = file("b", true, 10);
        let large = file("c", true, 20);
        assert!(movie_file_rank(&small) > movie_file_rank(&additional));
        assert!(movie_file_rank(&large) > movie_file_rank(&small));
    }
}
