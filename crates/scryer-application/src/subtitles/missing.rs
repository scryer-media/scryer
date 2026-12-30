//! The stored list of media files still missing a wanted subtitle.
//!
//! A row exists only while a file misses at least one language its title's
//! profile wants, and says whether the file is monitored, its facet, and when
//! an automatic search may next look for it. The automatic search reads the
//! due rows from it instead of walking the catalog.
//!
//! Rows are worked out per title, from batched reads, and only the rows that
//! changed are written. Events about files and subtitles name the titles to
//! work out again; changes that raise no event (monitoring, a profile
//! assignment, a sidecar found on disk) mark their titles in a durable table;
//! a change to the default or a library's profile asks for a rebuild that
//! walks the titles in bounded, resumable pages. A slow repair pass walks
//! every title and writes nothing when the list is right. Rows have no foreign
//! keys: working out a title again removes the rows of files it no longer
//! has, and the repair pass removes rows whose title is gone.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Timelike, Utc};
use scryer_domain::{
    DomainEvent, DomainEventFilter, DomainEventPayload, DomainEventType, SubtitleDownload, Title,
};
use tokio_util::sync::CancellationToken;

use super::orchestration::SubtitleFileFacts;
use super::profiles::{
    DEFAULT_SUBTITLE_PROFILE_ID, SubtitleLanguageProfile, normalize_profile, resolve_profile_id,
};
use super::search_backoff::{SubtitleSearchBackoff, wanted_languages_key};
use super::wanted::{EmbeddedSubtitlePolicy, SubtitleLanguagePref};
use crate::{AppError, AppResult, AppUseCase, MediaFileSubtitleFacts, SubtitleWantedRepository};

/// The event-log subscriber that keeps the list current.
pub(crate) const SUBTITLE_MISSING_SUBSCRIBER: &str = "subtitle_missing";
/// Titles worked out together: one read of each kind per page.
pub(crate) const SUBTITLE_MISSING_TITLE_PAGE: usize = 100;
const SUBTITLE_MISSING_EVENT_PAGE: usize = 500;
const SUBTITLE_MISSING_RETRY_DELAY: Duration = Duration::from_secs(30);
/// How often the repair pass walks every title.
const SUBTITLE_MISSING_REPAIR_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// Events after which a title's files, subtitles, monitoring or analysis may
/// have changed what it misses.
const SUBTITLE_MISSING_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::ImportCompleted,
    DomainEventType::MediaFileImported,
    DomainEventType::MediaFileAnalyzed,
    DomainEventType::MediaFileRenamed,
    DomainEventType::MediaFileReassigned,
    DomainEventType::MediaFileDeleted,
    DomainEventType::MediaFileRestored,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::FilmFileLinked,
    DomainEventType::FilmFileLinkBroken,
    DomainEventType::FilmFileLinkCleared,
    DomainEventType::SubtitleDownloaded,
    DomainEventType::SubtitleDeleted,
    DomainEventType::SubtitleBlocklisted,
    DomainEventType::TitleAdded,
    DomainEventType::TitleUpdated,
    DomainEventType::TitleRematched,
    DomainEventType::TitleMoved,
    DomainEventType::TitleDeleted,
    DomainEventType::LibraryScanTitleDiscovered,
];

/// Whether the list follows events of this kind: the worker is woken for
/// those alone.
pub(crate) fn subtitle_missing_follows(event_type: DomainEventType) -> bool {
    SUBTITLE_MISSING_EVENT_TYPES.contains(&event_type)
}

/// Where a file stands within its title on the Wanted page: the season and
/// number of the first episode it carries, both zero for a file with none.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
pub struct SubtitleMissingPosition {
    pub season: i64,
    pub episode: i64,
}

/// One media file that misses at least one wanted subtitle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleMissingRow {
    pub media_file_id: String,
    pub title_id: String,
    /// The title's library.
    pub library_id: String,
    /// The title's facet, as `MediaFacet::as_str` writes it.
    pub facet: String,
    /// Whether the title is monitored and the file carries a monitored
    /// episode, or none at all.
    pub monitored: bool,
    /// The title's name in lower case: the order of the Wanted page.
    pub sort_title: String,
    /// The order of the title's files on the Wanted page.
    pub position: SubtitleMissingPosition,
    /// The wanted languages the file misses, in profile order.
    pub missing: Vec<SubtitleLanguagePref>,
    /// When an automatic search may next look for the file: the earliest
    /// time one of its missing languages is out of its nothing-found
    /// backoff, or the epoch when one has none.
    pub due_at: DateTime<Utc>,
    /// Whether OCR of an image track serves the file, and how; `None` when
    /// it does not.
    pub ocr_state: Option<SubtitleOcrState>,
    /// The subtitle reason code of the last OCR failure, while the state is
    /// [`SubtitleOcrState::Failed`].
    pub ocr_failure_reason: Option<String>,
}

/// How OCR of an image subtitle track serves a missing row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SubtitleOcrState {
    /// The file was just imported, analysed or upgraded: OCR runs now.
    Immediate,
    /// OCR waits for the nightly backlog run.
    Backlog,
    /// OCR failed; providers are searched instead until the file is
    /// analysed again.
    Failed,
}

impl SubtitleOcrState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Immediate => "immediate",
            Self::Backlog => "backlog",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "immediate" => Some(Self::Immediate),
            "backlog" => Some(Self::Backlog),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    /// Whether OCR, not a provider search, is to make the subtitle.
    pub fn waits_for_ocr(self) -> bool {
        matches!(self, Self::Immediate | Self::Backlog)
    }
}

/// Which missing rows the Wanted page keeps by their OCR state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SubtitleMissingOcrFilter {
    /// Every row.
    #[default]
    Any,
    /// Rows in this OCR state.
    State(SubtitleOcrState),
    /// Rows OCR does not serve.
    None,
}

impl SubtitleMissingOcrFilter {
    /// Whether `state` passes the filter.
    pub fn keeps(self, state: Option<SubtitleOcrState>) -> bool {
        match self {
            Self::Any => true,
            Self::State(wanted) => state == Some(wanted),
            Self::None => state.is_none(),
        }
    }
}

/// What named the titles a recompute works out, so a row OCR serves knows
/// whether its file is new.
#[derive(Clone, Debug, Default)]
pub struct SubtitleOcrOrigin {
    /// Titles a file was imported into, analysed or upgraded in: their new
    /// rows are served now.
    pub titles: HashSet<String>,
    /// Files analysed again or put in place by an upgrade: served now, even
    /// after a failure.
    pub files: HashSet<String>,
}

/// The OCR state of each computed row: the rule that a new file is served
/// now, a row waiting or failed keeps its state, and anything else waits for
/// the nightly run. A row OCR cannot serve, or any row while OCR is off, has
/// none.
pub(crate) fn assign_ocr_states<F: SubtitleFileFacts>(
    computed: &mut [SubtitleMissingRow],
    current: &[SubtitleMissingRow],
    files: &HashMap<&str, &F>,
    origin: &SubtitleOcrOrigin,
    ocr_enabled: bool,
) {
    let current = current
        .iter()
        .map(|row| (row.media_file_id.as_str(), row))
        .collect::<HashMap<_, _>>();
    for row in computed {
        let eligible = ocr_enabled
            && files.get(row.media_file_id.as_str()).is_some_and(|file| {
                row.missing
                    .iter()
                    .any(|pref| super::generation::ocr_source_for(*file, pref).is_some())
            });
        let (state, reason) = if !eligible {
            (None, None)
        } else if origin.files.contains(&row.media_file_id) {
            (Some(SubtitleOcrState::Immediate), None)
        } else if let Some(existing) = current
            .get(row.media_file_id.as_str())
            .filter(|existing| existing.ocr_state.is_some())
        {
            (existing.ocr_state, existing.ocr_failure_reason.clone())
        } else if origin.titles.contains(&row.title_id) {
            (Some(SubtitleOcrState::Immediate), None)
        } else {
            (Some(SubtitleOcrState::Backlog), None)
        };
        row.ocr_state = state;
        row.ocr_failure_reason = reason;
    }
}

/// Where a page of due rows continues.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleMissingCursor {
    pub due_at: DateTime<Utc>,
    pub media_file_id: String,
}

impl From<&SubtitleMissingRow> for SubtitleMissingCursor {
    fn from(row: &SubtitleMissingRow) -> Self {
        Self {
            due_at: row.due_at,
            media_file_id: row.media_file_id.clone(),
        }
    }
}

/// Where a page of the Wanted list continues: after this row, in library,
/// title, season and episode order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleMissingPageCursor {
    pub library_id: String,
    pub sort_title: String,
    /// Keeps the files of two titles of one name apart.
    pub title_id: String,
    pub position: SubtitleMissingPosition,
    pub media_file_id: String,
}

impl From<&SubtitleMissingRow> for SubtitleMissingPageCursor {
    fn from(row: &SubtitleMissingRow) -> Self {
        Self {
            library_id: row.library_id.clone(),
            sort_title: row.sort_title.clone(),
            title_id: row.title_id.clone(),
            position: row.position,
            media_file_id: row.media_file_id.clone(),
        }
    }
}

/// One row of the Wanted list with what the page shows beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleMissingPageRow {
    pub row: SubtitleMissingRow,
    /// The title's name as the catalog holds it.
    pub title_name: String,
    /// The media file's stored path.
    pub file_path: String,
}

/// The order key of a title on the Wanted page.
pub(crate) fn subtitle_missing_sort_title(name: &str) -> String {
    name.trim().to_lowercase()
}

/// A rebuild asked for and not finished: every title, or one library's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleMissingRebuild {
    pub library_id: Option<String>,
    /// The last title worked out, in id order.
    pub after_title_id: Option<String>,
    /// Which request this is; a later request starts the rebuild over.
    pub version: i64,
}

/// The due time of a file one of whose missing languages has no backoff.
pub fn due_now() -> DateTime<Utc> {
    DateTime::<Utc>::UNIX_EPOCH
}

/// `at` moved up to the next whole second, as the stores keep it. A backoff
/// written with a finer time would otherwise never equal its stored row, and
/// every recompute would write it again; rounding up keeps a row from coming
/// due before its backoff ends.
pub(crate) fn due_at_whole_second(at: DateTime<Utc>) -> DateTime<Utc> {
    let whole = at
        .with_nanosecond(0)
        .expect("zero nanoseconds is always valid");
    if whole == at {
        at
    } else {
        whole + chrono::Duration::seconds(1)
    }
}

/// Profiles, assignments and settings that one pass over titles reads once.
#[derive(Clone, Debug)]
pub(crate) struct SubtitleProfileResolver {
    profiles: HashMap<String, SubtitleLanguageProfile>,
    libraries: HashMap<String, String>,
    titles: HashMap<String, String>,
    loaded_titles: HashSet<String>,
    default: SubtitleLanguageProfile,
}

impl SubtitleProfileResolver {
    /// Read the profiles and library assignments, and the assignments of
    /// `title_ids`.
    pub(crate) async fn load(app: &AppUseCase, title_ids: &[String]) -> AppResult<Self> {
        let repo = &app.services.workflow.subtitle_wanted;
        let mut resolver = Self::without_titles(repo.as_ref()).await?;
        resolver.load_titles(repo.as_ref(), title_ids).await?;
        Ok(resolver)
    }

    pub(crate) async fn without_titles(repo: &dyn SubtitleWantedRepository) -> AppResult<Self> {
        let profiles = repo
            .list_subtitle_profiles()
            .await?
            .into_iter()
            .map(|profile| (profile.id.clone(), normalize_profile(profile)))
            .collect::<HashMap<_, _>>();
        let default = profiles
            .get(DEFAULT_SUBTITLE_PROFILE_ID)
            .cloned()
            .unwrap_or_else(SubtitleLanguageProfile::empty_default);
        Ok(Self {
            libraries: repo
                .list_library_subtitle_profiles()
                .await?
                .into_iter()
                .collect(),
            titles: HashMap::new(),
            loaded_titles: HashSet::new(),
            profiles,
            default,
        })
    }

    /// Read the assignments of these titles, replacing those read before.
    pub(crate) async fn load_titles(
        &mut self,
        repo: &dyn SubtitleWantedRepository,
        title_ids: &[String],
    ) -> AppResult<()> {
        self.loaded_titles = title_ids.iter().cloned().collect();
        self.titles = if title_ids.is_empty() {
            HashMap::new()
        } else {
            repo.list_title_subtitle_profiles(title_ids)
                .await?
                .into_iter()
                .collect()
        };
        Ok(())
    }

    /// Whether this title's assignment was read.
    pub(crate) fn covers(&self, title_id: &str) -> bool {
        self.loaded_titles.contains(title_id)
    }

    /// The profile `title` uses.
    pub(crate) fn for_title(&self, title: &Title) -> &SubtitleLanguageProfile {
        let id = resolve_profile_id(
            self.titles.get(&title.id).map(String::as_str),
            self.libraries.get(&title.library_id).map(String::as_str),
            |id| self.profiles.contains_key(id),
        );
        self.profiles.get(id).unwrap_or(&self.default)
    }
}

/// The rows of one title's files. `files` holds one row per episode a file
/// carries; `unmonitored` the title's unmonitored episodes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn missing_rows_for_title(
    title: &Title,
    profile: &SubtitleLanguageProfile,
    files: &[&MediaFileSubtitleFacts],
    unmonitored: &HashSet<String>,
    downloads: &HashMap<&str, Vec<SubtitleDownload>>,
    backoffs: &HashMap<&str, Vec<&SubtitleSearchBackoff>>,
    providers_key: &str,
    policy: EmbeddedSubtitlePolicy,
) -> Vec<SubtitleMissingRow> {
    if profile.items.is_empty() {
        return Vec::new();
    }
    let wanted_key = wanted_languages_key(&profile.languages());
    let mut order = Vec::new();
    let mut by_file: HashMap<&str, Vec<&MediaFileSubtitleFacts>> = HashMap::new();
    for file in files {
        let rows = by_file.entry(file.id()).or_default();
        if rows.is_empty() {
            order.push(file.id());
        }
        rows.push(file);
    }
    let mut out = Vec::new();
    for file_id in order {
        let rows = &by_file[file_id];
        let file = rows[0];
        let existing = downloads.get(file_id).map(Vec::as_slice).unwrap_or(&[]);
        let embedded = super::orchestration::embedded_subtitle_streams(file);
        let missing = profile.missing_for_file(file.audio_languages(), existing, &embedded, policy);
        if missing.is_empty() {
            continue;
        }
        let carries_monitored_episode = rows.iter().any(|row| {
            row.episode_id()
                .is_none_or(|episode| !unmonitored.contains(episode))
        });
        let file_backoffs = backoffs.get(file_id).map(Vec::as_slice).unwrap_or(&[]);
        let due_at = missing
            .iter()
            .map(|pref| {
                file_backoffs
                    .iter()
                    .find(|row| row.applies_to(file, pref, &wanted_key, providers_key))
                    .and_then(|row| DateTime::parse_from_rfc3339(&row.retry_after).ok())
                    .map_or_else(due_now, |at| due_at_whole_second(at.with_timezone(&Utc)))
            })
            .min()
            .unwrap_or_else(due_now);
        out.push(SubtitleMissingRow {
            media_file_id: file.id().to_string(),
            title_id: title.id.clone(),
            library_id: title.library_id.clone(),
            facet: title.facet.as_str().to_string(),
            monitored: title.monitored && carries_monitored_episode,
            sort_title: subtitle_missing_sort_title(&title.name),
            position: rows
                .iter()
                .map(|row| row.position)
                .min()
                .unwrap_or_default(),
            missing,
            due_at,
            ocr_state: None,
            ocr_failure_reason: None,
        });
    }
    out
}

/// What a recompute writes: rows that are new or differ, and files whose
/// row goes.
pub(crate) fn diff_missing_rows(
    current: Vec<SubtitleMissingRow>,
    computed: Vec<SubtitleMissingRow>,
) -> (Vec<SubtitleMissingRow>, Vec<String>) {
    let mut current = current
        .into_iter()
        .map(|row| (row.media_file_id.clone(), row))
        .collect::<HashMap<_, _>>();
    let mut upserts = Vec::new();
    for row in computed {
        match current.remove(&row.media_file_id) {
            Some(existing) if existing == row => {}
            _ => upserts.push(row),
        }
    }
    let mut removed = current.into_keys().collect::<Vec<_>>();
    removed.sort();
    (upserts, removed)
}

/// What one recompute knows about OCR.
pub(crate) struct OcrPass<'a> {
    enabled: bool,
    origin: &'a SubtitleOcrOrigin,
}

/// A version for marks and rebuild requests: later requests get larger
/// values.
fn request_version(app: &AppUseCase) -> i64 {
    app.runtime.environment.now().timestamp_micros()
}

impl AppUseCase {
    /// The profile `title` uses.
    pub(crate) async fn subtitle_profile_for_title(
        &self,
        title: &Title,
    ) -> AppResult<SubtitleLanguageProfile> {
        Ok(
            SubtitleProfileResolver::load(self, std::slice::from_ref(&title.id))
                .await?
                .for_title(title)
                .clone(),
        )
    }

    /// The key of the providers asked for each facet, as the automatic
    /// search writes it into backoff rows.
    pub(crate) async fn subtitle_providers_keys(&self) -> AppResult<HashMap<String, String>> {
        let mut keys = HashMap::new();
        let Some(plugin_provider) = self
            .services
            .integrations
            .subtitle_plugin_provider
            .available()
        else {
            return Ok(keys);
        };
        let Some(repo) = self
            .services
            .integrations
            .subtitle_provider_configs
            .available()
        else {
            return Ok(keys);
        };
        let configs = repo
            .list(None)
            .await?
            .into_iter()
            .filter(|config| config.is_enabled)
            .filter(|config| {
                plugin_provider.supports_catalog_search_for_provider(&config.provider_type)
            })
            .collect::<Vec<_>>();
        for definition in crate::facet_definitions() {
            keys.insert(
                definition.id.to_string(),
                super::search_backoff::enabled_providers_key(
                    configs
                        .iter()
                        .filter(|config| config.enabled_facets.names(&definition.facet))
                        .map(|config| config.id.as_str()),
                ),
            );
        }
        Ok(keys)
    }

    /// Work out the rows of these titles again and write those that
    /// changed. Returns how many rows were written or removed.
    #[doc(hidden)]
    pub async fn recompute_subtitle_missing(&self, title_ids: &[String]) -> AppResult<usize> {
        self.recompute_subtitle_missing_from(title_ids, &SubtitleOcrOrigin::default())
            .await
    }

    /// As [`Self::recompute_subtitle_missing`], for titles `origin` says
    /// how they were named.
    #[doc(hidden)]
    pub async fn recompute_subtitle_missing_from(
        &self,
        title_ids: &[String],
        origin: &SubtitleOcrOrigin,
    ) -> AppResult<usize> {
        self.recompute_subtitle_missing_scoped(title_ids, None, origin)
            .await
    }

    /// As [`Self::recompute_subtitle_missing`] for one file of a title: the
    /// title's other files are neither read nor written.
    pub(crate) async fn recompute_subtitle_missing_for_file(
        &self,
        title_id: &str,
        media_file_id: &str,
    ) -> AppResult<usize> {
        self.recompute_subtitle_missing_scoped(
            &[title_id.to_string()],
            Some(&[media_file_id.to_string()]),
            &SubtitleOcrOrigin::default(),
        )
        .await
    }

    /// Works out the rows of these titles, or of `media_file_ids` alone when
    /// given.
    async fn recompute_subtitle_missing_scoped(
        &self,
        title_ids: &[String],
        media_file_ids: Option<&[String]>,
        origin: &SubtitleOcrOrigin,
    ) -> AppResult<usize> {
        if title_ids.is_empty() {
            return Ok(0);
        }
        let repo = self.services.workflow.subtitle_wanted.clone();
        let mut resolver = SubtitleProfileResolver::without_titles(repo.as_ref()).await?;
        let providers_keys = self.subtitle_providers_keys().await?;
        let policy = EmbeddedSubtitlePolicy {
            count_image_streams: self.count_embedded_image_subtitles().await?,
        };
        let ocr = OcrPass {
            enabled: self.subtitle_ocr_enabled().await?,
            origin,
        };
        let mut written = 0;
        let mut seen = HashSet::new();
        let title_ids = title_ids
            .iter()
            .filter(|id| seen.insert(id.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        for page in title_ids.chunks(SUBTITLE_MISSING_TITLE_PAGE) {
            resolver.load_titles(repo.as_ref(), page).await?;
            written += self
                .recompute_subtitle_missing_page(
                    &resolver,
                    &providers_keys,
                    policy,
                    &ocr,
                    page,
                    media_file_ids,
                )
                .await?;
        }
        Ok(written)
    }

    async fn recompute_subtitle_missing_page(
        &self,
        resolver: &SubtitleProfileResolver,
        providers_keys: &HashMap<String, String>,
        policy: EmbeddedSubtitlePolicy,
        ocr: &OcrPass<'_>,
        title_ids: &[String],
        media_file_ids: Option<&[String]>,
    ) -> AppResult<usize> {
        let repo = &self.services.workflow.subtitle_wanted;
        let titles = self.services.catalog.titles.get_by_ids(title_ids).await?;
        let media_files = &self.services.library.media_files;
        let files = if titles.is_empty() {
            Vec::new()
        } else {
            let ids = titles
                .iter()
                .map(|title| title.id.clone())
                .collect::<Vec<_>>();
            match media_file_ids {
                None => {
                    media_files
                        .list_media_file_subtitle_facts_for_titles(&ids)
                        .await?
                }
                Some(file_ids) => {
                    media_files
                        .list_media_file_subtitle_facts_for_files(&ids, file_ids)
                        .await?
                }
            }
        };
        let mut file_ids = files.iter().map(|file| file.id.clone()).collect::<Vec<_>>();
        file_ids.sort();
        file_ids.dedup();
        let downloads = self
            .services
            .workflow
            .subtitle_downloads
            .list_for_media_files(&file_ids)
            .await?;
        let backoffs = self
            .services
            .workflow
            .subtitle_downloads
            .list_search_backoffs_for_media_files(&file_ids)
            .await?;
        let shows = &self.services.catalog.shows;
        let unmonitored = if media_file_ids.is_some() {
            let episode_ids = files
                .iter()
                .filter_map(|file| file.episode_id.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            if episode_ids.is_empty() {
                HashSet::new()
            } else {
                shows
                    .get_episodes_by_ids(&episode_ids)
                    .await?
                    .into_iter()
                    .filter(|episode| !episode.monitored)
                    .map(|episode| episode.id)
                    .collect::<HashSet<_>>()
            }
        } else {
            let episode_titles = files
                .iter()
                .filter(|file| file.episode_id.is_some())
                .map(|file| file.title_id.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            if episode_titles.is_empty() {
                HashSet::new()
            } else {
                shows
                    .list_unmonitored_episode_ids_for_titles(&episode_titles)
                    .await?
                    .into_iter()
                    .collect::<HashSet<_>>()
            }
        };
        let mut current = match media_file_ids {
            None => repo.list_subtitle_missing_for_titles(title_ids).await?,
            Some(file_ids) => repo.list_subtitle_missing_for_files(file_ids).await?,
        };
        if media_file_ids.is_some() {
            // A file that now belongs to another title keeps that title's row.
            current.retain(|row| title_ids.contains(&row.title_id));
        }
        // A title missing from the read above is either gone, and its rows go
        // with it, or still there with a facet that cannot be read. The rows of
        // the second kind stay as they are.
        let mut absent = current
            .iter()
            .map(|row| row.title_id.as_str())
            .collect::<BTreeSet<_>>();
        for title in &titles {
            absent.remove(title.id.as_str());
        }
        if !absent.is_empty() {
            let absent = absent.into_iter().map(String::from).collect::<Vec<_>>();
            let unreadable = self
                .services
                .catalog
                .titles
                .list_library_ids_for_titles(&absent)
                .await?
                .into_iter()
                .map(|(title_id, _)| title_id)
                .collect::<HashSet<_>>();
            current.retain(|row| !unreadable.contains(&row.title_id));
        }

        let mut downloads_by_file: HashMap<&str, Vec<SubtitleDownload>> = HashMap::new();
        for download in &downloads {
            downloads_by_file
                .entry(download.media_file_id.as_str())
                .or_default()
                .push(download.clone());
        }
        let mut backoffs_by_file: HashMap<&str, Vec<&SubtitleSearchBackoff>> = HashMap::new();
        for row in &backoffs {
            backoffs_by_file
                .entry(row.media_file_id.as_str())
                .or_default()
                .push(row);
        }
        let mut files_by_title: HashMap<&str, Vec<&MediaFileSubtitleFacts>> = HashMap::new();
        for file in &files {
            files_by_title
                .entry(file.title_id.as_str())
                .or_default()
                .push(file);
        }
        let mut computed = Vec::new();
        for title in &titles {
            let Some(title_files) = files_by_title.get(title.id.as_str()) else {
                continue;
            };
            computed.extend(missing_rows_for_title(
                title,
                resolver.for_title(title),
                title_files,
                &unmonitored,
                &downloads_by_file,
                &backoffs_by_file,
                providers_keys
                    .get(title.facet.as_str())
                    .map(String::as_str)
                    .unwrap_or(""),
                policy,
            ));
        }
        let files_by_id = files
            .iter()
            .map(|file| (file.id.as_str(), file))
            .collect::<HashMap<_, _>>();
        assign_ocr_states(
            &mut computed,
            &current,
            &files_by_id,
            ocr.origin,
            ocr.enabled,
        );
        let (upserts, removed) = diff_missing_rows(current, computed);
        if upserts.is_empty() && removed.is_empty() {
            return Ok(0);
        }
        repo.apply_subtitle_missing_changes(&upserts, &removed)
            .await?;
        if upserts
            .iter()
            .any(|row| row.ocr_state == Some(SubtitleOcrState::Immediate))
        {
            self.runtime.plugins.subtitle_ocr_wake.notify_one();
        }
        Ok(upserts.len() + removed.len())
    }

    /// Ask for these titles' rows to be worked out again by the worker, for
    /// a change no event reports.
    pub(crate) async fn mark_subtitle_missing_titles(&self, title_ids: &[String]) {
        if title_ids.is_empty() {
            return;
        }
        if let Err(error) = self
            .services
            .workflow
            .subtitle_wanted
            .mark_subtitle_missing_titles(title_ids, request_version(self))
            .await
        {
            tracing::warn!(%error, "failed to mark titles for the missing-subtitle list");
            return;
        }
        self.runtime.plugins.subtitle_missing_wake.notify_one();
    }

    /// Ask for every title's rows, or one library's, to be worked out again
    /// by the worker, from the start.
    pub(crate) async fn request_subtitle_missing_rebuild(&self, library_id: Option<&str>) {
        if let Err(error) = self
            .services
            .workflow
            .subtitle_wanted
            .request_subtitle_missing_rebuild(library_id, request_version(self))
            .await
        {
            tracing::warn!(%error, "failed to ask for a missing-subtitle list rebuild");
            return;
        }
        self.runtime.plugins.subtitle_missing_wake.notify_one();
    }

    /// Work out the titles marked, a page at a time. Returns whether any
    /// were.
    pub(crate) async fn process_subtitle_missing_marks(&self) -> AppResult<bool> {
        let repo = self.services.workflow.subtitle_wanted.clone();
        let mut worked = false;
        loop {
            let marks = repo
                .list_marked_subtitle_missing_titles(SUBTITLE_MISSING_TITLE_PAGE)
                .await?;
            if marks.is_empty() {
                return Ok(worked);
            }
            worked = true;
            let ids = marks.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
            self.recompute_subtitle_missing(&ids).await?;
            repo.clear_subtitle_missing_marks(&marks).await?;
        }
    }

    /// Work through one page of each rebuild asked for. Returns whether any
    /// rebuild is left.
    pub(crate) async fn step_subtitle_missing_rebuilds(&self) -> AppResult<bool> {
        let repo = self.services.workflow.subtitle_wanted.clone();
        let rebuilds = repo.list_subtitle_missing_rebuilds().await?;
        let mut left = false;
        for rebuild in rebuilds {
            let ids = self
                .services
                .catalog
                .titles
                .list_title_ids_after(
                    rebuild.library_id.as_deref(),
                    rebuild.after_title_id.as_deref().unwrap_or(""),
                    SUBTITLE_MISSING_TITLE_PAGE,
                )
                .await?;
            self.recompute_subtitle_missing(&ids).await?;
            let next = (ids.len() == SUBTITLE_MISSING_TITLE_PAGE)
                .then(|| ids.last().cloned())
                .flatten();
            left |= next.is_some();
            repo.advance_subtitle_missing_rebuild(&rebuild, next.as_deref())
                .await?;
        }
        Ok(left)
    }

    /// Work out every title again, a page at a time, writing only rows that
    /// are wrong, then remove rows whose title is gone. Returns how many rows
    /// it wrote or removed.
    #[doc(hidden)]
    pub async fn repair_subtitle_missing(&self, token: &CancellationToken) -> AppResult<usize> {
        let mut written = self.repair_subtitle_missing_titles(token).await?;
        written += self.remove_subtitle_missing_orphans(token).await?;
        Ok(written)
    }

    /// Rows of titles that no longer exist: a page of stored title ids at a
    /// time, one batched title read each.
    async fn remove_subtitle_missing_orphans(&self, token: &CancellationToken) -> AppResult<usize> {
        let repo = self.services.workflow.subtitle_wanted.clone();
        let mut after = String::new();
        let mut written = 0;
        loop {
            if token.is_cancelled() {
                return Ok(written);
            }
            let ids = repo
                .list_subtitle_missing_title_ids_after(&after, SUBTITLE_MISSING_TITLE_PAGE)
                .await?;
            let Some(last) = ids.last().cloned() else {
                return Ok(written);
            };
            let present = self
                .services
                .catalog
                .titles
                .get_by_ids(&ids)
                .await?
                .into_iter()
                .map(|title| title.id)
                .collect::<HashSet<_>>();
            let gone = ids
                .into_iter()
                .filter(|id| !present.contains(id))
                .collect::<Vec<_>>();
            let full = gone.len() + present.len() == SUBTITLE_MISSING_TITLE_PAGE;
            written += self.recompute_subtitle_missing(&gone).await?;
            if !full {
                return Ok(written);
            }
            after = last;
        }
    }

    async fn repair_subtitle_missing_titles(&self, token: &CancellationToken) -> AppResult<usize> {
        let mut after = String::new();
        let mut written = 0;
        loop {
            if token.is_cancelled() {
                return Ok(written);
            }
            let ids = self
                .services
                .catalog
                .titles
                .list_title_ids_after(None, &after, SUBTITLE_MISSING_TITLE_PAGE)
                .await?;
            let Some(last) = ids.last().cloned() else {
                return Ok(written);
            };
            written += self.recompute_subtitle_missing(&ids).await?;
            if ids.len() < SUBTITLE_MISSING_TITLE_PAGE {
                return Ok(written);
            }
            after = last;
        }
    }
}

/// The titles a batch of events names.
fn titles_named_by(events: &[DomainEvent]) -> Vec<String> {
    let mut titles = BTreeSet::new();
    for event in events {
        if let Some(title_id) = &event.title_id {
            titles.insert(title_id.clone());
        }
        match &event.payload {
            DomainEventPayload::FilmFileLinked(data)
            | DomainEventPayload::FilmFileLinkBroken(data)
            | DomainEventPayload::FilmFileLinkCleared(data) => {
                titles.insert(data.other_title_id.clone());
            }
            DomainEventPayload::LibraryScanTitleDiscovered(data) => {
                titles.insert(data.title_id.clone());
            }
            // A merge into another title moves the source's files too.
            DomainEventPayload::TitleMoved(data) => {
                titles.insert(data.source_title_id.clone());
            }
            _ => {}
        }
    }
    titles.into_iter().collect()
}

/// The titles and files a batch of events says are new to OCR: files
/// imported, analysed again, or put in place by an upgrade.
fn ocr_origin_of(events: &[DomainEvent]) -> SubtitleOcrOrigin {
    let mut origin = SubtitleOcrOrigin::default();
    for event in events {
        let file = match &event.payload {
            DomainEventPayload::MediaFileImported(_) => None,
            DomainEventPayload::MediaFileAnalyzed(data) => Some(data.file_id.clone()),
            DomainEventPayload::MediaFileUpgraded(data) => data.current_file_id.clone(),
            _ => continue,
        };
        if let Some(title_id) = &event.title_id {
            origin.titles.insert(title_id.clone());
        }
        origin.files.extend(file);
    }
    origin
}

/// Read the events after `offset` and work out the titles they name. Returns
/// the sequence read up to. Where sequences commit in order, that is past
/// every event in the log when the drain started, followed or not, so the
/// next drain does not read the others again; elsewhere a lower sequence may
/// still commit, so it is the last followed event read. Only the last
/// followed event's sequence is stored.
async fn drain_subtitle_missing_events(app: &AppUseCase, mut offset: i64) -> AppResult<i64> {
    let events = app.services.events.domain_events.clone();
    let head = if events.sequences_commit_in_order() {
        let head = events.latest_sequence().await?;
        if head <= offset {
            return Ok(offset);
        }
        head
    } else {
        offset
    };
    loop {
        let batch = events
            .list(&DomainEventFilter {
                event_types: Some(SUBTITLE_MISSING_EVENT_TYPES.to_vec()),
                after_sequence: Some(offset),
                limit: SUBTITLE_MISSING_EVENT_PAGE,
                ..Default::default()
            })
            .await?;
        let Some(last) = batch.iter().map(|event| event.sequence).max() else {
            return Ok(offset.max(head));
        };
        app.recompute_subtitle_missing_from(&titles_named_by(&batch), &ocr_origin_of(&batch))
            .await?;
        offset = last;
        events
            .set_subscriber_offset(SUBTITLE_MISSING_SUBSCRIBER, offset)
            .await?;
        if batch.len() < SUBTITLE_MISSING_EVENT_PAGE {
            return Ok(offset.max(head));
        }
    }
}

impl AppUseCase {
    /// One pass of the worker from event `offset`: followed events, then
    /// marks, then one page of each rebuild. Returns the offset read up to
    /// and whether a rebuild has pages left. A pass with nothing to do
    /// writes nothing.
    #[doc(hidden)]
    pub async fn run_subtitle_missing_pass(&self, offset: i64) -> AppResult<(i64, bool)> {
        let offset = drain_subtitle_missing_events(self, offset).await?;
        self.process_subtitle_missing_marks().await?;
        let more = self.step_subtitle_missing_rebuilds().await?;
        Ok((offset, more))
    }
}

/// The stored offset of the worker, or the head of the log on a fresh
/// install: the rebuild the migration asked for covers everything before it.
async fn load_subtitle_missing_offset(app: &AppUseCase) -> AppResult<i64> {
    let events = &app.services.events.domain_events;
    match events
        .get_subscriber_offset(SUBTITLE_MISSING_SUBSCRIBER)
        .await?
    {
        0 => {
            let latest = events.latest_sequence().await?;
            events
                .set_subscriber_offset(SUBTITLE_MISSING_SUBSCRIBER, latest)
                .await?;
            Ok(latest)
        }
        sequence => Ok(sequence),
    }
}

/// Keep the missing-subtitle list current: events, marks and rebuilds as
/// they come, and a repair pass once a day.
pub async fn start_subtitle_missing_worker(app: AppUseCase, token: CancellationToken) {
    // Followed events, marks and rebuild requests ring this; nothing else
    // wakes the worker.
    let wake = app.runtime.plugins.subtitle_missing_wake.clone();
    // Nothing is drained until the offset is known: starting at 0 would
    // replay the whole event log.
    let mut offset = loop {
        match load_subtitle_missing_offset(&app).await {
            Ok(offset) => break offset,
            Err(error) => {
                tracing::warn!(%error, "failed to load the missing-subtitle event offset; will retry");
                tokio::select! {
                    _ = token.cancelled() => return,
                    _ = tokio::time::sleep(SUBTITLE_MISSING_RETRY_DELAY) => {}
                }
            }
        }
    };
    let mut next_repair = tokio::time::Instant::now() + SUBTITLE_MISSING_REPAIR_EVERY;
    let mut work = true;
    loop {
        if work {
            match app.run_subtitle_missing_pass(offset).await {
                // A rebuild with pages left goes on at once, after any
                // events that came meanwhile.
                Ok((read_to, more)) => {
                    offset = read_to;
                    work = more;
                }
                Err(error) => {
                    tracing::warn!(%error, "missing-subtitle list update failed; will retry");
                    tokio::select! {
                        _ = token.cancelled() => return,
                        _ = tokio::time::sleep(SUBTITLE_MISSING_RETRY_DELAY) => {}
                    }
                    work = true;
                    continue;
                }
            }
            if work {
                tokio::task::yield_now().await;
                continue;
            }
        }
        tokio::select! {
            _ = token.cancelled() => return,
            _ = wake.notified() => work = true,
            _ = tokio::time::sleep_until(next_repair) => {
                match app.repair_subtitle_missing(&token).await {
                    Ok(0) => {}
                    Ok(written) => tracing::info!(written, "repaired the missing-subtitle list"),
                    Err(error) => tracing::warn!(%error, "missing-subtitle list repair failed"),
                }
                next_repair = tokio::time::Instant::now() + SUBTITLE_MISSING_REPAIR_EVERY;
            }
        }
    }
}

/// `at` kept to the microsecond, as SQLite text and Postgres timestamptz
/// keep it.
fn stored_precision(at: DateTime<Utc>) -> DateTime<Utc> {
    at.with_nanosecond(at.nanosecond() / 1_000 * 1_000)
        .unwrap_or(at)
}

/// Profiles, assignments and the missing list kept in memory, for tests and
/// for an app built without a database.
#[derive(Default)]
pub struct InMemorySubtitleWantedRepository {
    state: Mutex<InMemoryWantedState>,
}

#[derive(Default)]
struct InMemoryWantedState {
    profiles: Vec<SubtitleLanguageProfile>,
    libraries: HashMap<String, String>,
    titles: HashMap<String, String>,
    missing: HashMap<String, SubtitleMissingRow>,
    marks: HashMap<String, i64>,
    rebuilds: HashMap<String, SubtitleMissingRebuild>,
    upgrades: HashMap<String, crate::subtitles::upgrade::SubtitleUpgradeRow>,
    writes: usize,
    title_reads: usize,
}

impl InMemorySubtitleWantedRepository {
    fn state(&self) -> std::sync::MutexGuard<'_, InMemoryWantedState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// How many write calls changed something, for tests of idle passes.
    pub fn writes(&self) -> usize {
        self.state().writes
    }

    /// How many reads took every row of a title, for tests of file-scoped
    /// work.
    pub fn title_reads(&self) -> usize {
        self.state().title_reads
    }

    /// Every stored upgrade row, for tests.
    pub fn upgrade_rows(&self) -> Vec<crate::subtitles::upgrade::SubtitleUpgradeRow> {
        let mut rows = self.state().upgrades.values().cloned().collect::<Vec<_>>();
        rows.sort_by(|a, b| a.subtitle_download_id.cmp(&b.subtitle_download_id));
        rows
    }

    /// Every stored missing row, for tests.
    pub fn missing_rows(&self) -> Vec<SubtitleMissingRow> {
        let mut rows = self.state().missing.values().cloned().collect::<Vec<_>>();
        rows.sort_by(|a, b| a.media_file_id.cmp(&b.media_file_id));
        rows
    }
}

/// Most rows one page of the Wanted list returns.
pub const SUBTITLE_MISSING_PAGE_MAX: usize = 200;

/// A page of the Wanted list and where the next one starts.
#[derive(Clone, Debug, Default)]
pub struct SubtitleMissingPage {
    pub rows: Vec<SubtitleMissingPageRow>,
    /// The cursor of the next page, when this one was full.
    pub next_cursor: Option<String>,
}

/// The libraries an actor may manage subtitles in, as
/// [`AppUseCase::subtitle_managed_library_ids`] resolved them. Only that
/// resolution builds one, so a list read with it has passed the check.
#[derive(Clone, Debug, Default)]
pub struct SubtitleManagedLibraries {
    ids: Vec<String>,
}

impl SubtitleManagedLibraries {
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub(crate) fn ids(&self) -> &[String] {
        &self.ids
    }

    pub(crate) fn into_ids(self) -> Vec<String> {
        self.ids
    }
}

/// The cursor a client sends back for the page after `row`.
pub(crate) fn encode_missing_cursor(row: &SubtitleMissingRow) -> String {
    let cursor = SubtitleMissingPageCursor::from(row);
    base64_simd::URL_SAFE_NO_PAD
        .encode_to_string(scryer_codec::json::to_vec(&cursor).unwrap_or_default())
}

/// A cursor a client sent back, refused when the server did not make it.
pub(crate) fn decode_missing_cursor(text: &str) -> AppResult<SubtitleMissingPageCursor> {
    base64_simd::URL_SAFE_NO_PAD
        .decode_to_vec(text.trim())
        .ok()
        .and_then(|bytes| scryer_codec::json::from_slice(&bytes).ok())
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::SubtitleReason::MissingCursorInvalid,
                "The page cursor is not valid",
            )
        })
}

impl AppUseCase {
    /// The libraries of `facets` and `library_ids` (empty: all) that `actor`
    /// may manage subtitles in, sorted: read once per request and shared by
    /// [`Self::list_subtitle_missing_page_in`] and
    /// [`Self::count_subtitle_missing_in`].
    pub async fn subtitle_managed_library_ids(
        &self,
        actor: &scryer_domain::User,
        facets: &[scryer_domain::MediaFacet],
        library_ids: &[String],
    ) -> AppResult<SubtitleManagedLibraries> {
        let libraries = self.services.catalog.libraries.list(None).await?;
        let authorization = self.authorization_for_actor(actor).await?;
        let requested = library_ids
            .iter()
            .map(|id| id.trim())
            .filter(|id| !id.is_empty())
            .collect::<HashSet<_>>();
        let mut ids = libraries
            .into_iter()
            .filter(|library| facets.is_empty() || facets.contains(&library.facet))
            .filter(|library| requested.is_empty() || requested.contains(library.id.as_str()))
            .filter(|library| {
                crate::authorization::effective_library_permission(
                    &authorization,
                    &library.id,
                    scryer_domain::LibraryPermission::ManageSubtitles,
                )
            })
            .map(|library| library.id)
            .collect::<Vec<_>>();
        ids.sort();
        Ok(SubtitleManagedLibraries { ids })
    }

    /// A page of the files missing a subtitle in the libraries `actor` may
    /// manage subtitles in: monitored files that `ocr` keeps, by library,
    /// title, season and episode.
    pub async fn list_subtitle_missing_page(
        &self,
        actor: &scryer_domain::User,
        facets: &[scryer_domain::MediaFacet],
        library_ids: &[String],
        ocr: SubtitleMissingOcrFilter,
        after: Option<&str>,
        limit: usize,
    ) -> AppResult<SubtitleMissingPage> {
        let libraries = self
            .subtitle_managed_library_ids(actor, facets, library_ids)
            .await?;
        self.list_subtitle_missing_page_in(&libraries, ocr, after, limit)
            .await
    }

    /// [`Self::list_subtitle_missing_page`] over libraries already resolved
    /// by [`Self::subtitle_managed_library_ids`].
    pub async fn list_subtitle_missing_page_in(
        &self,
        libraries: &SubtitleManagedLibraries,
        ocr: SubtitleMissingOcrFilter,
        after: Option<&str>,
        limit: usize,
    ) -> AppResult<SubtitleMissingPage> {
        let after = after
            .filter(|text| !text.trim().is_empty())
            .map(decode_missing_cursor)
            .transpose()?;
        let limit = limit.clamp(1, SUBTITLE_MISSING_PAGE_MAX);
        if libraries.is_empty() {
            return Ok(SubtitleMissingPage::default());
        }
        // One row past the page says whether another page follows.
        let mut rows = self
            .services
            .workflow
            .subtitle_wanted
            .list_subtitle_missing_page(libraries.ids(), ocr, after.as_ref(), limit + 1)
            .await?;
        let more = rows.len() > limit;
        rows.truncate(limit);
        let next_cursor = more
            .then(|| rows.last().map(|last| encode_missing_cursor(&last.row)))
            .flatten();
        Ok(SubtitleMissingPage { rows, next_cursor })
    }

    /// How many monitored files that `ocr` keeps miss a subtitle in the
    /// libraries `actor` may manage subtitles in.
    pub async fn count_subtitle_missing(
        &self,
        actor: &scryer_domain::User,
        facets: &[scryer_domain::MediaFacet],
        library_ids: &[String],
        ocr: SubtitleMissingOcrFilter,
    ) -> AppResult<i64> {
        let libraries = self
            .subtitle_managed_library_ids(actor, facets, library_ids)
            .await?;
        self.count_subtitle_missing_in(&libraries, ocr).await
    }

    /// [`Self::count_subtitle_missing`] over libraries already resolved by
    /// [`Self::subtitle_managed_library_ids`].
    pub async fn count_subtitle_missing_in(
        &self,
        libraries: &SubtitleManagedLibraries,
        ocr: SubtitleMissingOcrFilter,
    ) -> AppResult<i64> {
        self.services
            .workflow
            .subtitle_wanted
            .count_subtitle_missing(libraries.ids(), ocr)
            .await
    }
}

/// The key a rebuild is stored under: every title, or one library's.
pub fn rebuild_scope(library_id: Option<&str>) -> String {
    library_id.map_or_else(|| "all".to_string(), |id| format!("library:{id}"))
}

fn facet_readable(row: &SubtitleMissingRow) -> bool {
    scryer_domain::MediaFacet::from_stored(&row.facet).is_ok()
}

#[async_trait]
impl SubtitleWantedRepository for InMemorySubtitleWantedRepository {
    async fn list_subtitle_profiles(&self) -> AppResult<Vec<SubtitleLanguageProfile>> {
        let mut profiles = self.state().profiles.clone();
        if !profiles.iter().any(SubtitleLanguageProfile::is_default) {
            profiles.push(SubtitleLanguageProfile::empty_default());
        }
        profiles.sort_by(|a, b| {
            b.is_default()
                .cmp(&a.is_default())
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(profiles)
    }

    async fn list_subtitle_profiles_page(
        &self,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<SubtitleLanguageProfile>> {
        Ok(self
            .list_subtitle_profiles()
            .await?
            .into_iter()
            .skip(offset)
            .take(limit)
            .collect())
    }

    async fn count_subtitle_profiles(&self) -> AppResult<i64> {
        Ok(i64::try_from(self.list_subtitle_profiles().await?.len()).unwrap_or(i64::MAX))
    }

    async fn list_libraries_of_subtitle_profiles(
        &self,
        profile_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        let mut rows = self
            .state()
            .libraries
            .iter()
            .filter(|(_, profile)| profile_ids.contains(profile))
            .map(|(library, profile)| (library.clone(), profile.clone()))
            .collect::<Vec<_>>();
        rows.sort();
        Ok(rows)
    }

    async fn list_named_library_subtitle_profiles(
        &self,
    ) -> AppResult<Vec<crate::subtitles::profiles::LibrarySubtitleProfile>> {
        let state = self.state();
        let mut rows = state
            .libraries
            .iter()
            .filter_map(|(library, profile_id)| {
                let profile = state.profiles.iter().find(|one| one.id == *profile_id)?;
                Some(crate::subtitles::profiles::LibrarySubtitleProfile {
                    library_id: library.clone(),
                    profile_id: profile_id.clone(),
                    profile_name: profile.name.clone(),
                })
            })
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| a.library_id.cmp(&b.library_id));
        Ok(rows)
    }

    async fn get_subtitle_profile(
        &self,
        profile_id: &str,
    ) -> AppResult<Option<SubtitleLanguageProfile>> {
        Ok(self
            .state()
            .profiles
            .iter()
            .find(|profile| profile.id == profile_id)
            .cloned())
    }

    async fn save_subtitle_profile(&self, profile: &SubtitleLanguageProfile) -> AppResult<()> {
        let mut state = self.state();
        if state
            .profiles
            .iter()
            .any(|existing| existing.id != profile.id && existing.name == profile.name)
        {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::ProfileNameTaken,
                "another subtitle language profile has this name",
            ));
        }
        state.profiles.retain(|existing| existing.id != profile.id);
        state.profiles.push(profile.clone());
        state.writes += 1;
        Ok(())
    }

    async fn delete_subtitle_profile(&self, profile_id: &str) -> AppResult<bool> {
        let mut state = self.state();
        let before = state.profiles.len();
        state.profiles.retain(|profile| profile.id != profile_id);
        let deleted = state.profiles.len() != before;
        state.writes += usize::from(deleted);
        Ok(deleted)
    }

    async fn count_subtitle_profile_users(&self, profile_id: &str) -> AppResult<i64> {
        let state = self.state();
        Ok((state
            .libraries
            .values()
            .filter(|id| *id == profile_id)
            .count()
            + state.titles.values().filter(|id| *id == profile_id).count()) as i64)
    }

    async fn list_library_subtitle_profiles(&self) -> AppResult<Vec<(String, String)>> {
        Ok(self
            .state()
            .libraries
            .iter()
            .map(|(library, profile)| (library.clone(), profile.clone()))
            .collect())
    }

    async fn set_library_subtitle_profile(
        &self,
        library_id: &str,
        profile_id: Option<&str>,
    ) -> AppResult<()> {
        let mut state = self.state();
        match profile_id {
            Some(profile_id) => state
                .libraries
                .insert(library_id.to_string(), profile_id.to_string()),
            None => state.libraries.remove(library_id),
        };
        state.writes += 1;
        Ok(())
    }

    async fn list_title_subtitle_profiles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        let state = self.state();
        Ok(title_ids
            .iter()
            .filter_map(|id| {
                state
                    .titles
                    .get(id)
                    .map(|profile| (id.clone(), profile.clone()))
            })
            .collect())
    }

    async fn set_title_subtitle_profile(
        &self,
        title_id: &str,
        profile_id: Option<&str>,
    ) -> AppResult<()> {
        let mut state = self.state();
        match profile_id {
            Some(profile_id) => state
                .titles
                .insert(title_id.to_string(), profile_id.to_string()),
            None => state.titles.remove(title_id),
        };
        state.writes += 1;
        Ok(())
    }

    async fn list_subtitle_missing_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<SubtitleMissingRow>> {
        let ids = title_ids.iter().collect::<HashSet<_>>();
        let mut state = self.state();
        state.title_reads += 1;
        Ok(state
            .missing
            .values()
            .filter(|row| ids.contains(&row.title_id))
            .cloned()
            .collect())
    }

    async fn list_subtitle_missing_title_ids_after(
        &self,
        after: &str,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        let ids = self
            .state()
            .missing
            .values()
            .filter(|row| row.title_id.as_str() > after)
            .map(|row| row.title_id.clone())
            .collect::<BTreeSet<_>>();
        Ok(ids.into_iter().take(limit).collect())
    }

    async fn apply_subtitle_missing_changes(
        &self,
        upserts: &[SubtitleMissingRow],
        removed: &[String],
    ) -> AppResult<()> {
        if upserts.is_empty() && removed.is_empty() {
            return Ok(());
        }
        let mut state = self.state();
        for id in removed {
            state.missing.remove(id);
        }
        for row in upserts {
            // Kept to the microsecond, as the stores keep it.
            let mut row = row.clone();
            row.due_at = stored_precision(row.due_at);
            state.missing.insert(row.media_file_id.clone(), row);
        }
        state.writes += 1;
        Ok(())
    }

    async fn list_due_subtitle_missing(
        &self,
        facet: &str,
        now: DateTime<Utc>,
        after: Option<&SubtitleMissingCursor>,
        limit: usize,
    ) -> AppResult<Vec<SubtitleMissingRow>> {
        let mut rows = self
            .state()
            .missing
            .values()
            .filter(|row| row.monitored && row.facet == facet && row.due_at <= now)
            .filter(|row| {
                after.is_none_or(|after| {
                    (row.due_at, row.media_file_id.as_str())
                        > (after.due_at, after.media_file_id.as_str())
                })
            })
            .cloned()
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| (a.due_at, &a.media_file_id).cmp(&(b.due_at, &b.media_file_id)));
        rows.truncate(limit);
        Ok(rows)
    }

    async fn list_subtitle_missing_page(
        &self,
        library_ids: &[String],
        ocr: SubtitleMissingOcrFilter,
        after: Option<&SubtitleMissingPageCursor>,
        limit: usize,
    ) -> AppResult<Vec<SubtitleMissingPageRow>> {
        let key = |row: &SubtitleMissingRow| {
            (
                row.library_id.clone(),
                row.sort_title.clone(),
                row.title_id.clone(),
                row.position,
                row.media_file_id.clone(),
            )
        };
        let mut rows = self
            .state()
            .missing
            .values()
            .filter(|row| row.monitored && library_ids.contains(&row.library_id))
            .filter(|row| ocr.keeps(row.ocr_state) && facet_readable(row))
            .filter(|row| {
                after.is_none_or(|after| {
                    key(row)
                        > (
                            after.library_id.clone(),
                            after.sort_title.clone(),
                            after.title_id.clone(),
                            after.position,
                            after.media_file_id.clone(),
                        )
                })
            })
            .cloned()
            .collect::<Vec<_>>();
        rows.sort_by_key(key);
        rows.truncate(limit);
        // The test double holds no catalog: the sort key stands in for the
        // name, and the file id for its path.
        Ok(rows
            .into_iter()
            .map(|row| SubtitleMissingPageRow {
                title_name: row.sort_title.clone(),
                file_path: row.media_file_id.clone(),
                row,
            })
            .collect())
    }

    async fn list_subtitle_missing_for_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<SubtitleMissingRow>> {
        let state = self.state();
        Ok(media_file_ids
            .iter()
            .filter_map(|id| state.missing.get(id).cloned())
            .collect())
    }

    async fn count_subtitle_missing(
        &self,
        library_ids: &[String],
        ocr: SubtitleMissingOcrFilter,
    ) -> AppResult<i64> {
        Ok(self
            .state()
            .missing
            .values()
            .filter(|row| row.monitored && library_ids.contains(&row.library_id))
            .filter(|row| ocr.keeps(row.ocr_state) && facet_readable(row))
            .count() as i64)
    }

    async fn set_subtitle_missing_due_at(
        &self,
        media_file_id: &str,
        due_at: DateTime<Utc>,
    ) -> AppResult<()> {
        let mut state = self.state();
        if let Some(row) = state.missing.get_mut(media_file_id) {
            row.due_at = stored_precision(due_at);
            state.writes += 1;
        }
        Ok(())
    }

    async fn list_subtitle_missing_by_ocr_state(
        &self,
        ocr_state: SubtitleOcrState,
        skip_facets: &[String],
        after: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<SubtitleMissingRow>> {
        let mut rows = self
            .state()
            .missing
            .values()
            .filter(|row| row.monitored && row.ocr_state == Some(ocr_state) && facet_readable(row))
            .filter(|row| !skip_facets.contains(&row.facet))
            .filter(|row| after.is_none_or(|after| row.media_file_id.as_str() > after))
            .cloned()
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| a.media_file_id.cmp(&b.media_file_id));
        rows.truncate(limit);
        Ok(rows)
    }

    async fn count_subtitle_missing_by_ocr_state(
        &self,
        ocr_state: SubtitleOcrState,
    ) -> AppResult<i64> {
        Ok(self
            .state()
            .missing
            .values()
            .filter(|row| row.monitored && row.ocr_state == Some(ocr_state) && facet_readable(row))
            .count() as i64)
    }

    async fn set_subtitle_missing_ocr_state(
        &self,
        media_file_id: &str,
        ocr_state: Option<SubtitleOcrState>,
        failure_reason: Option<&str>,
    ) -> AppResult<()> {
        let mut state = self.state();
        let Some(row) = state.missing.get_mut(media_file_id) else {
            return Ok(());
        };
        if row.ocr_state == ocr_state && row.ocr_failure_reason.as_deref() == failure_reason {
            return Ok(());
        }
        row.ocr_state = ocr_state;
        row.ocr_failure_reason = failure_reason.map(str::to_string);
        state.writes += 1;
        Ok(())
    }

    async fn mark_subtitle_missing_titles(
        &self,
        title_ids: &[String],
        version: i64,
    ) -> AppResult<()> {
        let mut state = self.state();
        for id in title_ids {
            state.marks.insert(id.clone(), version);
        }
        state.writes += 1;
        Ok(())
    }

    async fn list_marked_subtitle_missing_titles(
        &self,
        limit: usize,
    ) -> AppResult<Vec<(String, i64)>> {
        let mut marks = self
            .state()
            .marks
            .iter()
            .map(|(id, version)| (id.clone(), *version))
            .collect::<Vec<_>>();
        marks.sort();
        marks.truncate(limit);
        Ok(marks)
    }

    async fn clear_subtitle_missing_marks(&self, marks: &[(String, i64)]) -> AppResult<()> {
        let mut state = self.state();
        for (id, version) in marks {
            if state.marks.get(id) == Some(version) {
                state.marks.remove(id);
            }
        }
        Ok(())
    }

    async fn request_subtitle_missing_rebuild(
        &self,
        library_id: Option<&str>,
        version: i64,
    ) -> AppResult<()> {
        let mut state = self.state();
        state.rebuilds.insert(
            rebuild_scope(library_id),
            SubtitleMissingRebuild {
                library_id: library_id.map(str::to_string),
                after_title_id: None,
                version,
            },
        );
        state.writes += 1;
        Ok(())
    }

    async fn list_subtitle_missing_rebuilds(&self) -> AppResult<Vec<SubtitleMissingRebuild>> {
        Ok(self.state().rebuilds.values().cloned().collect())
    }

    async fn advance_subtitle_missing_rebuild(
        &self,
        rebuild: &SubtitleMissingRebuild,
        after_title_id: Option<&str>,
    ) -> AppResult<()> {
        let mut state = self.state();
        let scope = rebuild_scope(rebuild.library_id.as_deref());
        let Some(current) = state.rebuilds.get_mut(&scope) else {
            return Ok(());
        };
        if current.version != rebuild.version {
            return Ok(());
        }
        match after_title_id {
            Some(after) => current.after_title_id = Some(after.to_string()),
            None => {
                state.rebuilds.remove(&scope);
            }
        }
        Ok(())
    }
    async fn save_subtitle_upgrade(
        &self,
        row: &crate::subtitles::upgrade::SubtitleUpgradeRow,
    ) -> AppResult<()> {
        let mut state = self.state();
        state.writes += 1;
        state
            .upgrades
            .insert(row.subtitle_download_id.clone(), row.clone());
        Ok(())
    }

    // Rows here carry no facet, so none is left out.
    async fn list_due_subtitle_upgrades(
        &self,
        now: DateTime<Utc>,
        _skip_facets: &[scryer_domain::MediaFacet],
        limit: usize,
    ) -> AppResult<Vec<crate::subtitles::upgrade::SubtitleUpgradeRow>> {
        let mut rows = self
            .state()
            .upgrades
            .values()
            .filter(|row| row.due_at <= now)
            .cloned()
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| {
            (a.due_at, &a.subtitle_download_id).cmp(&(b.due_at, &b.subtitle_download_id))
        });
        rows.truncate(limit);
        Ok(rows)
    }

    async fn reschedule_subtitle_upgrades(
        &self,
        subtitle_download_ids: &[String],
        due_at: DateTime<Utc>,
    ) -> AppResult<()> {
        let mut state = self.state();
        let mut changed = false;
        for id in subtitle_download_ids {
            if let Some(row) = state.upgrades.get_mut(id) {
                row.due_at = due_at;
                row.attempts += 1;
                changed = true;
            }
        }
        if changed {
            state.writes += 1;
        }
        Ok(())
    }

    async fn delete_subtitle_upgrades(&self, subtitle_download_ids: &[String]) -> AppResult<()> {
        let mut state = self.state();
        let before = state.upgrades.len();
        for id in subtitle_download_ids {
            state.upgrades.remove(id);
        }
        if state.upgrades.len() != before {
            state.writes += 1;
        }
        Ok(())
    }

    async fn clear_subtitle_upgrades(&self) -> AppResult<()> {
        let mut state = self.state();
        state.upgrades.clear();
        state.writes += 1;
        Ok(())
    }
}

#[cfg(test)]
impl AppUseCase {
    /// Bring the stored list up to date with everything the test changed,
    /// then run one automatic search cycle over it.
    pub(crate) async fn run_subtitle_search_job_settled(&self) -> AppResult<bool> {
        self.repair_subtitle_missing(&CancellationToken::new())
            .await?;
        self.run_subtitle_search_job().await
    }

    /// Do what the worker does once: read the events after its offset, then
    /// the marks, then every rebuild page.
    pub(crate) async fn settle_subtitle_missing(&self) -> AppResult<()> {
        let offset = self
            .services
            .events
            .domain_events
            .get_subscriber_offset(SUBTITLE_MISSING_SUBSCRIBER)
            .await?;
        drain_subtitle_missing_events(self, offset).await?;
        self.process_subtitle_missing_marks().await?;
        while self.step_subtitle_missing_rebuilds().await? {}
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TitleMediaFile;
    use scryer_domain::{DomainEventStream, FilmFileLinkEventData};

    fn ocr_file(id: &str) -> TitleMediaFile {
        TitleMediaFile {
            id: id.to_string(),
            file_path: format!("/synthetic/{id}.mkv"),
            subtitle_streams: vec![crate::SubtitleStreamDetail {
                codec: Some("hdmv_pgs_subtitle".to_string()),
                language: Some("swe".to_string()),
                name: None,
                forced: false,
                default: false,
                commentary: false,
                hearing_impaired: false,
            }],
            ..Default::default()
        }
    }

    fn ocr_row(id: &str, title: &str, state: Option<SubtitleOcrState>) -> SubtitleMissingRow {
        SubtitleMissingRow {
            media_file_id: id.to_string(),
            title_id: title.to_string(),
            library_id: "library-1".to_string(),
            facet: "movie".to_string(),
            monitored: true,
            sort_title: id.to_string(),
            position: SubtitleMissingPosition::default(),
            missing: vec![SubtitleLanguagePref {
                code: "swe".to_string(),
                hearing_impaired: crate::subtitles::wanted::SubtitleHearingImpaired::Exclude,
                forced: false,
            }],
            due_at: due_now(),
            ocr_state: state,
            ocr_failure_reason: state
                .filter(|state| *state == SubtitleOcrState::Failed)
                .map(|_| "SUBTITLES_GENERATE_NO_TEXT".to_string()),
        }
    }

    /// A new file of a named title is served now, a waiting or failed row
    /// keeps its state until its file is analysed again, a rebuild sends the
    /// rest to the nightly run, and nothing has a state with OCR off or
    /// without an image track.
    #[test]
    fn ocr_states_follow_where_a_row_came_from() {
        use SubtitleOcrState::{Backlog, Failed, Immediate};
        let files = ["new", "waiting", "failed", "analysed", "other", "plain"]
            .map(ocr_file)
            .to_vec();
        let mut plain = files[5].clone();
        plain.subtitle_streams.clear();
        let mut files = files;
        files[5] = plain;
        let by_id = files
            .iter()
            .map(|file| (file.id.as_str(), file))
            .collect::<HashMap<_, _>>();
        let current = vec![
            ocr_row("waiting", "imported", Some(Backlog)),
            ocr_row("failed", "imported", Some(Failed)),
            ocr_row("analysed", "other", Some(Failed)),
        ];
        let origin = SubtitleOcrOrigin {
            titles: ["imported".to_string()].into(),
            files: ["analysed".to_string()].into(),
        };
        let computed = || {
            vec![
                ocr_row("new", "imported", None),
                ocr_row("waiting", "imported", None),
                ocr_row("failed", "imported", None),
                ocr_row("analysed", "other", None),
                ocr_row("other", "other", None),
                ocr_row("plain", "imported", None),
            ]
        };

        let mut rows = computed();
        assign_ocr_states(&mut rows, &current, &by_id, &origin, true);
        let states = rows
            .iter()
            .map(|row| (row.ocr_state, row.ocr_failure_reason.is_some()))
            .collect::<Vec<_>>();
        assert_eq!(
            states,
            [
                (Some(Immediate), false),
                (Some(Backlog), false),
                (Some(Failed), true),
                (Some(Immediate), false),
                (Some(Backlog), false),
                (None, false),
            ]
        );

        let mut rows = computed();
        assign_ocr_states(&mut rows, &current, &by_id, &origin, false);
        assert!(rows.iter().all(|row| row.ocr_state.is_none()));
    }

    #[test]
    fn a_page_cursor_is_unpadded_base64_with_space_around_it_ignored() {
        // Two characters past a whole group, so a padded form would differ.
        let json = br#"{"library_id":"l","sort_title":"a title","title_id":"t","position":{"season":1,"episode":2},"media_file_id":"f1"}"#;
        let text = base64_simd::URL_SAFE_NO_PAD.encode_to_string(json);
        for accepted in [text.clone(), format!(" {text}\n")] {
            let cursor = decode_missing_cursor(&accepted).expect("a cursor the server made");
            assert_eq!(cursor.library_id, "l");
            assert_eq!(cursor.sort_title, "a title");
            assert_eq!(cursor.title_id, "t");
            assert_eq!(
                cursor.position,
                SubtitleMissingPosition {
                    season: 1,
                    episode: 2,
                }
            );
            assert_eq!(cursor.media_file_id, "f1");
        }
        let padding = "=".repeat((4 - text.len() % 4) % 4);
        assert!(!padding.is_empty());
        for refused in [
            format!("{text}{padding}"),
            text.replacen('e', "!", 1),
            String::new(),
        ] {
            assert!(decode_missing_cursor(&refused).is_err(), "{refused:?}");
        }
    }

    /// A due time moves up to the next whole second unless it is one.
    #[test]
    fn due_times_round_up_to_whole_seconds() {
        use chrono::TimeZone;
        let whole = Utc.timestamp_opt(1_900_000_000, 0).unwrap();
        assert_eq!(due_at_whole_second(whole), whole);
        let finer = Utc.timestamp_opt(1_900_000_000, 1).unwrap();
        assert_eq!(
            due_at_whole_second(finer),
            Utc.timestamp_opt(1_900_000_001, 0).unwrap()
        );
        assert_eq!(due_at_whole_second(due_now()), due_now());
    }

    /// Every change the list follows through the event log names the title
    /// it works out again; a film link names both titles.
    #[test]
    fn the_events_the_list_follows_name_their_titles() {
        for event_type in [
            DomainEventType::ImportCompleted,
            DomainEventType::MediaFileImported,
            DomainEventType::MediaFileAnalyzed,
            DomainEventType::MediaFileRenamed,
            DomainEventType::MediaFileReassigned,
            DomainEventType::MediaFileDeleted,
            DomainEventType::MediaFileRestored,
            DomainEventType::MediaFileUpgraded,
            DomainEventType::FilmFileLinked,
            DomainEventType::FilmFileLinkBroken,
            DomainEventType::FilmFileLinkCleared,
            DomainEventType::SubtitleDownloaded,
            DomainEventType::SubtitleDeleted,
            DomainEventType::SubtitleBlocklisted,
            DomainEventType::TitleAdded,
            DomainEventType::TitleUpdated,
            DomainEventType::TitleRematched,
            DomainEventType::TitleMoved,
            DomainEventType::TitleDeleted,
            DomainEventType::LibraryScanTitleDiscovered,
        ] {
            assert!(
                SUBTITLE_MISSING_EVENT_TYPES.contains(&event_type),
                "{event_type:?} is not followed"
            );
        }

        let link = FilmFileLinkEventData {
            title: scryer_domain::TitleContextSnapshot {
                title_name: "Harbor Lantern".to_string(),
                facet: scryer_domain::MediaFacet::Series,
                external_ids: Default::default(),
                poster_url: None,
                year: None,
            },
            series_movie_link_id: "link-1".to_string(),
            other_title_id: "title-film".to_string(),
            other_title_name: "Lumen Drift".to_string(),
            reason: None,
        };
        let event = DomainEvent {
            sequence: 1,
            event_id: "event-1".to_string(),
            occurred_at: Utc::now(),
            actor_kind: scryer_domain::DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: String::new(),
            title_id: Some("title-series".to_string()),
            facet: None,
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: DomainEventStream::Title {
                title_id: "title-series".to_string(),
            },
            payload: DomainEventPayload::FilmFileLinked(link),
        };
        assert_eq!(
            titles_named_by(&[event]),
            vec!["title-film".to_string(), "title-series".to_string()]
        );
    }
}
