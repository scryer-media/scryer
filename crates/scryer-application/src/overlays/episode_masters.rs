//! Episode masters: Scryer's own copy of each episode's upstream still, kept
//! for episodes in libraries with episode overlays on. The master is fetched
//! once, capped at [`EPISODE_MASTER_MAX_WIDTH`] x [`EPISODE_MASTER_MAX_HEIGHT`]
//! and never upscaled; a small copy [`EPISODE_MASTER_SMALL_WIDTH`] wide is
//! made from its pixels for in-app lists. An episode without an upstream
//! still has no master.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_domain::MediaFacet;

use crate::AppResult;

/// The widest a master is stored.
pub const EPISODE_MASTER_MAX_WIDTH: u32 = 1280;
/// The tallest a master is stored.
pub const EPISODE_MASTER_MAX_HEIGHT: u32 = 720;
/// Width of the small copy in-app lists show.
pub const EPISODE_MASTER_SMALL_WIDTH: u32 = 300;

/// Where an episode's master stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpisodeMasterState {
    /// The master and its small copy are on disk.
    Ready,
    /// The last fetch did not produce them; it is tried again later.
    Failed,
}

impl EpisodeMasterState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ready" => Some(Self::Ready),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// One stored image of a master: the master itself or its small copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeMasterImage {
    pub width: u32,
    pub height: u32,
    /// BLAKE3 digest of the stored bytes.
    pub digest: String,
}

/// Which stored image of a master.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EpisodeMasterVariant {
    Master,
    Small,
    /// The episode overlay drawn over the master, at the master's size.
    Overlay,
    /// The small copy of the overlay, [`EPISODE_MASTER_SMALL_WIDTH`] wide.
    OverlaySmall,
}

impl EpisodeMasterVariant {
    /// Every stored image of a master, the ones a removal takes with it.
    pub const ALL: [Self; 4] = [Self::Master, Self::Small, Self::Overlay, Self::OverlaySmall];

    /// The overlay copy in this variant's size.
    pub fn overlay(self) -> Self {
        match self {
            Self::Master | Self::Overlay => Self::Overlay,
            Self::Small | Self::OverlaySmall => Self::OverlaySmall,
        }
    }

    /// The image served for an episode-still variant of the image route:
    /// the small copy for in-app lists, the master for the full image.
    pub fn from_route(variant: &str) -> Option<Self> {
        match variant {
            "w300" => Some(Self::Small),
            "original" => Some(Self::Master),
            _ => None,
        }
    }
}

/// What one fetch of an episode's still produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EpisodeMasterOutcome {
    Ready {
        master: EpisodeMasterImage,
        small: EpisodeMasterImage,
    },
    Failed {
        /// Reason code of the failure.
        reason: String,
        retry_after: DateTime<Utc>,
    },
}

/// A fetch to record. Recording a fetch leaves the render columns alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeMasterFetch {
    pub episode_id: String,
    pub title_id: String,
    /// BLAKE3 identity of the upstream URL fetched.
    pub source_identity: String,
    pub outcome: EpisodeMasterOutcome,
    pub at: DateTime<Utc>,
}

/// An episode that needs its master fetched: it has a file and an
/// upstream still, and either no master row or a failed one whose retry is
/// due.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeMasterCandidate {
    pub episode_id: String,
    pub title_id: String,
    /// The still URL as stored on the episode.
    pub image_url: String,
    /// Failed fetches so far.
    pub failure_count: u32,
}

/// A failed master whose retry is due, with the time it fell due, which
/// pages the retry read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeMasterDueRetry {
    pub candidate: EpisodeMasterCandidate,
    pub retry_after: DateTime<Utc>,
}

/// A ready master, as serving reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeMasterServed {
    pub episode_id: String,
    pub title_id: String,
    pub master_digest: String,
    pub small_digest: String,
    /// Digest of the overlay drawn over the master, once one is.
    pub render_output_digest: Option<String>,
}

/// A ready master whose episode overlay is checked: its episode has a file
/// and its library has the episode switch on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeOverlayCandidate {
    pub episode_id: String,
    pub title_id: String,
    pub master_digest: String,
    /// The inputs the stored overlay was drawn from, if one was.
    pub render_input_hash: Option<String>,
    /// BLAKE3 digest of the stored overlay; `None` when none was drawn, or
    /// when no badge applies and the plain master is served.
    pub render_output_digest: Option<String>,
    /// The episode template the library chooses; `None` draws the default
    /// one.
    pub template_id: Option<String>,
}

/// One episode template as a page of episodes is drawn with it: its SVG,
/// the version that joins the episodes' change keys, and the landscape form
/// of the countdown it chooses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EpisodeTemplate {
    pub(crate) svg: std::sync::Arc<str>,
    pub(crate) version: String,
    pub(crate) countdown: super::Countdown,
}

impl EpisodeTemplate {
    pub(crate) fn new(svg: &str, countdown_svg: &str) -> Self {
        Self {
            version: super::template_version(svg),
            svg: std::sync::Arc::from(svg),
            countdown: super::Countdown::new(countdown_svg),
        }
    }
}

/// The episode templates one page of episodes is drawn with: the default
/// one, and the others its libraries choose.
#[derive(Clone, Debug, Default)]
pub(crate) struct EpisodeTemplates {
    pub(crate) default: Option<EpisodeTemplate>,
    pub(crate) custom: std::collections::HashMap<String, EpisodeTemplate>,
}

impl EpisodeTemplates {
    /// The default episode template, with the templates among
    /// `candidates`' choices, read in one statement. The default template
    /// is drawn as shipped until it is stored; a chosen template that is
    /// gone leaves its episodes on the default one.
    pub(crate) async fn for_candidates<'a>(
        repository: &dyn super::PosterOverlayRepository,
        files: &dyn EpisodeMasterFiles,
        engine: &dyn super::PosterOverlayEngine,
        candidates: impl IntoIterator<Item = &'a EpisodeOverlayCandidate>,
    ) -> crate::AppResult<Self> {
        let Some(shipped) = files.overlay_template() else {
            return Ok(Self::default());
        };
        let mut ids = candidates
            .into_iter()
            .filter_map(|candidate| candidate.template_id.clone())
            .collect::<std::collections::BTreeSet<_>>();
        ids.insert(super::DEFAULT_EPISODE_TEMPLATE_ID.to_string());
        let ids = ids.into_iter().collect::<Vec<_>>();
        let mut drawings = repository.get_template_drawings(&ids).await?;
        let template = |drawing: super::StoredTemplateDrawing| {
            EpisodeTemplate::new(
                &drawing.svg,
                engine.landscape_countdown_template(drawing.countdown_style),
            )
        };
        let default = match drawings.remove(super::DEFAULT_EPISODE_TEMPLATE_ID) {
            Some(drawing) => template(drawing),
            None => EpisodeTemplate::new(
                shipped,
                engine.landscape_countdown_template(super::DEFAULT_COUNTDOWN_STYLE),
            ),
        };
        Ok(Self {
            default: Some(default),
            custom: drawings
                .into_iter()
                .map(|(id, drawing)| (id, template(drawing)))
                .collect(),
        })
    }

    /// The template `candidate` is drawn with; `None` where no episode
    /// overlays are drawn.
    pub(crate) fn for_candidate(
        &self,
        candidate: &EpisodeOverlayCandidate,
    ) -> Option<&EpisodeTemplate> {
        let default = self.default.as_ref()?;
        Some(
            candidate
                .template_id
                .as_ref()
                .and_then(|id| self.custom.get(id))
                .unwrap_or(default),
        )
    }
}

/// Where dated episodes get their countdown, and the moment it counts from:
/// the season and episode dates an overlay pass reads.
#[derive(Clone)]
pub(crate) struct EpisodeDating {
    pub(crate) source: std::sync::Arc<dyn super::ItemBadgeSource>,
    /// The time of each read when `None`.
    pub(crate) now: Option<DateTime<Utc>>,
}

impl EpisodeDating {
    /// The countdown of each dated episode of `title_ids`, by episode id,
    /// from `rows` when they hold the titles' dates, read otherwise.
    async fn episode_countdowns(
        &self,
        title_ids: &[String],
        rows: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
    ) -> AppResult<std::collections::HashMap<String, super::OverlayCountdown>> {
        let now = self.now.unwrap_or_else(Utc::now);
        Ok(self
            .source
            .item_dates(title_ids, rows, now)
            .await?
            .into_iter()
            .filter(|date| date.kind == super::ItemArtworkKind::Episode)
            .map(|date| (date.entity_id, date.countdown))
            .collect())
    }
}

/// What an episode master run reads once before it starts: the facets
/// turned off for the instance, whose titles are left alone, and where
/// episode countdowns come from. Without dating no episode is dated.
#[derive(Clone, Default)]
pub struct EpisodeMasterContext {
    pub excluded_facets: Vec<MediaFacet>,
    pub(crate) dating: Option<EpisodeDating>,
}

impl From<Vec<MediaFacet>> for EpisodeMasterContext {
    fn from(excluded_facets: Vec<MediaFacet>) -> Self {
        Self {
            excluded_facets,
            dating: None,
        }
    }
}

impl EpisodeMasterContext {
    /// The context of an overlay pass: its excluded facets, and its season
    /// and episode dates while badges follow them.
    pub fn of(pass: &super::OverlayPass) -> Self {
        Self {
            excluded_facets: pass.excluded_facets.clone(),
            dating: match &pass.item_badges {
                super::ItemBadges::On(source) => Some(EpisodeDating {
                    source: source.clone(),
                    now: pass.now,
                }),
                super::ItemBadges::Off => None,
            },
        }
    }
}

impl EpisodeOverlayCandidate {
    /// The stored image a media server is sent for this episode, with its
    /// digest: the overlay when one is drawn, the plain master otherwise.
    pub fn pushed_variant(&self) -> (EpisodeMasterVariant, &str) {
        match self.render_output_digest.as_deref() {
            Some(digest) => (EpisodeMasterVariant::Overlay, digest),
            None => (EpisodeMasterVariant::Master, self.master_digest.as_str()),
        }
    }
}

/// An episode overlay drawn and stored, to record. It is recorded only while
/// the master it was drawn from is still the ready one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeOverlayRender {
    pub episode_id: String,
    pub master_digest: String,
    pub input_hash: String,
    /// BLAKE3 digest of the stored overlay bytes; `None` when no badge
    /// applies to the episode, so the plain master is served.
    pub output_digest: Option<String>,
    pub at: DateTime<Utc>,
}

/// The stored master and small copy of a fetch that worked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeMasterMade {
    pub master: EpisodeMasterImage,
    pub small: EpisodeMasterImage,
}

/// Episode master files under the overlay data root: fetching the upstream
/// still, encoding and storing the master and its small copy, and reading
/// them back. File names are built from ids only.
#[async_trait]
pub trait EpisodeMasterFiles: Send + Sync {
    /// Fetch `source_url` through the overlay source fetch, then on the
    /// artwork pool decode it, cap it, encode the master and the small
    /// copy, and store both atomically, replacing earlier ones.
    async fn make_master(
        &self,
        title_id: &str,
        episode_id: &str,
        source_url: &str,
    ) -> AppResult<EpisodeMasterMade>;
    /// The stored bytes of one image of a master, if present.
    async fn read_master(
        &self,
        title_id: &str,
        episode_id: &str,
        variant: EpisodeMasterVariant,
    ) -> AppResult<Option<Vec<u8>>>;
    /// The SVG the default episode template ships with, or `None` where no
    /// episode overlay is drawn.
    fn overlay_template(&self) -> Option<&'static str>;
    /// Read the stored master, then on the artwork pool draw `template_svg`
    /// with `values` over its pixels, and `countdown_svg` over it where the
    /// template shows no lifecycle field, encode the overlay and its small copy
    /// made from the drawn pixels, and store both atomically, replacing
    /// earlier ones. The overlay carries Scryer's marker with `input_hash`,
    /// since media servers are sent it as it is. Returns the stored overlay;
    /// the master is left as it is.
    async fn render_overlay(
        &self,
        title_id: &str,
        episode_id: &str,
        template_svg: &str,
        countdown_svg: &str,
        values: std::collections::BTreeMap<&'static str, String>,
        input_hash: &str,
    ) -> AppResult<EpisodeMasterImage>;
    /// List the stored master files, a bounded batch of title directories
    /// at a time: the directories of `title_ids` when given, otherwise
    /// every title directory. Listing removes nothing.
    fn sweep(&self, title_ids: Option<Vec<String>>) -> Box<dyn EpisodeMasterSweep>;
    /// Remove these master files, each name built again from its ids, then
    /// each title directory they leave empty. Each title directory is
    /// opened without following a link and its files are removed relative
    /// to it, so a link at its name is refused and nothing behind it is
    /// touched. Each file is checked to be a regular file, without
    /// following a link, just before its removal; a symlink, directory or
    /// anything else there is kept and counted as foreign. A file already
    /// gone counts as removed; a removal that fails leaves the file for a
    /// later sweep.
    async fn remove_master_files(&self, files: Vec<EpisodeMasterFileRef>) -> EpisodeMasterRemoval;
}

/// One master file a sweep found, named by the ids its path parsed into.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EpisodeMasterFileRef {
    pub title_id: String,
    pub episode_id: String,
    pub variant: EpisodeMasterVariant,
}

/// What one batch of a sweep listed, by name alone: no entry's type is read
/// while listing. Names that parse as a master's are listed as files;
/// everything else is counted and left alone. The type of a listed name is
/// read only if it comes up for removal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpisodeMasterListing {
    pub files: Vec<EpisodeMasterFileRef>,
    /// Title directories listed.
    pub directories: usize,
    /// Entries that are not a master's: other names, names that do not
    /// parse as ids, and root entries that are not directories.
    pub foreign: usize,
    /// Names of the temporary files of writes, from this process or an
    /// earlier one.
    pub temporary: usize,
    /// Title directories that could not be listed.
    pub unreadable: usize,
}

/// A sweep of the stored master files in progress.
#[async_trait]
pub trait EpisodeMasterSweep: Send {
    /// The next batch of at most `max_directories` title directories, or
    /// `None` once every one is listed. Directory work runs off the async
    /// runtime.
    async fn next_batch(
        &mut self,
        max_directories: usize,
    ) -> AppResult<Option<EpisodeMasterListing>>;
}

/// What a removal of master files did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EpisodeMasterRemoval {
    /// Files removed, or already gone.
    pub removed: usize,
    /// Files whose removal failed; a later sweep tries them again.
    pub failed: usize,
    /// Title directories removed because they were left empty.
    pub directories: usize,
    /// Names of the master shape that were not a regular file when checked
    /// before removal: symlinks, directories and the like. Kept.
    pub foreign: usize,
}

impl EpisodeMasterRemoval {
    fn add(&mut self, other: Self) {
        self.removed += other.removed;
        self.failed += other.failed;
        self.directories += other.directories;
        self.foreign += other.foreign;
    }
}

/// What one sweep found, logged once as totals.
#[derive(Clone, Debug, Default)]
struct EpisodeMasterSweepTotals {
    directories: usize,
    files: usize,
    kept: usize,
    wrong_directory: usize,
    /// Files kept because a row's id matches theirs only when letter case
    /// is ignored.
    case_differs: usize,
    /// Rows a full sweep removed because their episode has no file linked.
    rows_removed: usize,
    foreign: usize,
    temporary: usize,
    unreadable: usize,
    removal: EpisodeMasterRemoval,
    listing: std::time::Duration,
    row_checks: std::time::Duration,
}

/// Titles read per page of a master pass.
const MASTER_TITLE_PAGE: usize = 50;
/// Candidates fetched per batch; their outcomes are recorded in one write.
const MASTER_BATCH: usize = 50;
/// Titles whose fileless episodes are read, and their masters removed, per
/// statement of a cleanup.
const CLEANUP_TITLE_PAGE: usize = 500;
/// Title directories listed per batch of a sweep; their master rows are
/// read before the next batch is listed.
const SWEEP_DIRECTORIES: usize = 200;
/// Failed runs in a row after which held cleanups are dropped. The next
/// full sweep still clears them: it removes the masters of listed titles'
/// episodes left with no file linked, then the files of rowless masters.
const CLEANUP_ATTEMPTS: u32 = 3;
/// Most stills fetched and encoded at once. The encodes run on the artwork
/// pool, which has two or four workers.
const MAX_MASTERS_IN_FLIGHT: usize = 4;

/// Stills fetched and encoded at once: one per core, up to
/// [`MAX_MASTERS_IN_FLIGHT`], and at least one.
fn masters_in_flight() -> usize {
    std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(1)
        .clamp(1, MAX_MASTERS_IN_FLIGHT)
}
/// First wait after a failed fetch; it doubles with each further failure.
const MASTER_RETRY_BASE: chrono::Duration = chrono::Duration::hours(1);
/// Longest wait between tries.
const MASTER_RETRY_MAX: chrono::Duration = chrono::Duration::days(7);

/// TMDB still sizes are `w92`, `w185`, `w300` and `original`; episodes store
/// `w300`, smaller than a master. The next size up is `original`, which is
/// then fitted within the master bounds.
const TMDB_IMAGE_PREFIXES: [&str; 2] =
    ["https://image.tmdb.org/t/p/", "http://image.tmdb.org/t/p/"];

/// The URL a master is fetched from: a TMDB still at its original size,
/// anything else as stored.
pub fn episode_still_fetch_url(stored: &str) -> String {
    let stored = stored.trim();
    for prefix in TMDB_IMAGE_PREFIXES {
        if let Some(rest) = stored.strip_prefix(prefix)
            && let Some((size, path)) = rest.split_once('/')
            && is_tmdb_size(size)
            && !path.is_empty()
        {
            return format!("https://image.tmdb.org/t/p/original/{path}");
        }
    }
    stored.to_string()
}

fn is_tmdb_size(segment: &str) -> bool {
    segment == "original"
        || segment
            .strip_prefix('w')
            .or_else(|| segment.strip_prefix('h'))
            .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// When a still that failed `failures` times so far, this one included, is
/// tried again.
pub(crate) fn master_retry_after(now: DateTime<Utc>, failures: u32) -> DateTime<Utc> {
    let doublings = failures.saturating_sub(1).min(16);
    let wait = MASTER_RETRY_BASE
        .checked_mul(1_i32 << doublings)
        .unwrap_or(MASTER_RETRY_MAX)
        .min(MASTER_RETRY_MAX);
    now + wait
}

/// Titles a master request names before it widens to every title: past
/// this many, one walk of the library costs no more than the list.
const MAX_REQUESTED_TITLES: usize = 10_000;

/// Which episodes a master pass looks at. Each one reads only where its
/// work can be: the episodes of named titles, one library's titles, every
/// title, or the failed masters whose retry is due.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpisodeMasterScope<'a> {
    /// The episodes of these titles.
    Titles(&'a [String]),
    /// Every title of this library, if its episode switch is on.
    Library(&'a str),
    /// Every title in libraries with the episode switch on.
    All,
    /// Failed masters whose retry is due, read through their index.
    DueRetries,
    /// The episode overlays of every title in libraries with the episode
    /// switch on brought up to date, fetching nothing.
    Renders,
}

/// Master files and rows asked to be cleared away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpisodeMasterCleanup<'a> {
    /// Files of these titles were removed: the masters of their episodes
    /// left with no file go, then their directories are swept.
    FilesRemoved(&'a [String]),
    /// These titles were deleted: their directories are swept.
    TitlesDeleted(&'a [String]),
    /// Every title directory is swept.
    Sweep,
}

/// Episode masters asked for and not yet fetched, and cleanups asked for
/// and not yet run. Requests made before the master loop gets to them are
/// merged; every title covers the rest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpisodeMasterRequest {
    pub all: bool,
    pub libraries: std::collections::BTreeSet<String>,
    pub titles: std::collections::BTreeSet<String>,
    pub due_retries: bool,
    /// Bring every switched-on title's episode overlays up to date.
    pub renders: bool,
    /// Titles whose episodes without a file lose their masters.
    pub cleanup_titles: std::collections::BTreeSet<String>,
    /// Title directories to sweep.
    pub sweep_titles: std::collections::BTreeSet<String>,
    /// Sweep every title directory.
    pub sweep_all: bool,
}

impl EpisodeMasterRequest {
    pub fn is_empty(&self) -> bool {
        !self.has_fetch_work()
            && !self.sweep_all
            && self.cleanup_titles.is_empty()
            && self.sweep_titles.is_empty()
    }

    fn has_fetch_work(&self) -> bool {
        self.all
            || self.due_retries
            || self.renders
            || !self.libraries.is_empty()
            || !self.titles.is_empty()
    }

    /// Take the fetches asked for, leaving cleanups and sweeps in place.
    fn take_fetches(&mut self) -> Self {
        Self {
            all: std::mem::take(&mut self.all),
            libraries: std::mem::take(&mut self.libraries),
            titles: std::mem::take(&mut self.titles),
            due_retries: std::mem::take(&mut self.due_retries),
            renders: std::mem::take(&mut self.renders),
            ..Self::default()
        }
    }

    /// The cleanups and sweeps of this request, without its fetches.
    fn cleanups(&self) -> Self {
        Self {
            cleanup_titles: self.cleanup_titles.clone(),
            sweep_titles: self.sweep_titles.clone(),
            sweep_all: self.sweep_all,
            ..Self::default()
        }
    }

    /// Add the cleanups and sweeps of `held` to this request.
    fn merge_cleanups(&mut self, held: Self) {
        if !held.cleanup_titles.is_empty() {
            let titles = held.cleanup_titles.into_iter().collect::<Vec<_>>();
            self.merge_cleanup(EpisodeMasterCleanup::FilesRemoved(&titles));
        }
        if held.sweep_all {
            self.merge_cleanup(EpisodeMasterCleanup::Sweep);
        } else if !held.sweep_titles.is_empty() {
            let titles = held.sweep_titles.into_iter().collect::<Vec<_>>();
            self.merge_cleanup(EpisodeMasterCleanup::TitlesDeleted(&titles));
        }
    }

    fn merge_cleanup(&mut self, cleanup: EpisodeMasterCleanup<'_>) {
        match cleanup {
            EpisodeMasterCleanup::FilesRemoved(titles) => {
                self.cleanup_titles.extend(titles.iter().cloned());
            }
            EpisodeMasterCleanup::TitlesDeleted(titles) => {
                if !self.sweep_all {
                    self.sweep_titles.extend(titles.iter().cloned());
                    if self.sweep_titles.len() > MAX_REQUESTED_TITLES {
                        self.merge_cleanup(EpisodeMasterCleanup::Sweep);
                    }
                }
            }
            EpisodeMasterCleanup::Sweep => {
                self.sweep_all = true;
                self.sweep_titles.clear();
            }
        }
    }

    fn merge(&mut self, scope: EpisodeMasterScope<'_>) {
        if self.all {
            return;
        }
        match scope {
            EpisodeMasterScope::All => {
                self.all = true;
                self.libraries.clear();
                self.titles.clear();
                self.due_retries = false;
                self.renders = false;
            }
            EpisodeMasterScope::DueRetries => self.due_retries = true,
            EpisodeMasterScope::Renders => self.renders = true,
            EpisodeMasterScope::Library(library_id) => {
                self.libraries.insert(library_id.to_string());
            }
            EpisodeMasterScope::Titles(titles) => {
                self.titles.extend(titles.iter().cloned());
                if self.titles.len() > MAX_REQUESTED_TITLES {
                    self.merge(EpisodeMasterScope::All);
                }
            }
        }
    }
}

/// Whether a write gives an episode its first still: none stored before it,
/// one after. A still that only changes leaves the master as it is.
pub fn still_arrived(previous: Option<&str>, next: Option<&str>) -> bool {
    previous.is_none_or(|url| url.trim().is_empty())
        && next.is_some_and(|url| !url.trim().is_empty())
}

impl crate::AppUseCase {
    /// Ask for the masters of `title_ids`, some of whose episodes were just
    /// given their first still or their first file by a write that emits
    /// no master event. In memory only: nothing is written or awaited, and
    /// nothing is asked while no library has its episode switch on.
    pub(crate) fn request_episode_masters_for_titles(&self, title_ids: &[String]) {
        if let Some(overlays) = self.poster_overlays() {
            overlays.request_episode_masters(EpisodeMasterScope::Titles(title_ids));
        }
    }
}

/// Episode master progress in one library with the episode switch on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpisodeMasterLibraryCounts {
    pub library_id: String,
    /// Episodes with at least one file.
    pub with_file: i64,
    /// Of those, episodes whose master is kept.
    pub ready: i64,
    /// Of those, episodes whose last fetch failed.
    pub failed: i64,
    /// Of those, episodes with a still and no master tried yet.
    pub pending: i64,
    /// The reason code most failures carry; ties go to the first code by
    /// name. `None` when none failed or it was not asked for.
    pub top_failure_reason: Option<String>,
}

/// Which parts of the episode master counts a request reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EpisodeMasterCountParts {
    /// `with_file`, `ready` and `pending`: a walk over every episode of the
    /// switched-on libraries, so read only when an operator asks for it.
    pub episodes: bool,
    /// `failed` and `top_failure_reason`: a read of the failed masters
    /// only, through the retry index.
    pub failures: bool,
}

/// The reason most failures carry in each library, ties to the first code
/// by name.
fn top_failure_reasons(
    reasons: Vec<(String, String, i64)>,
) -> std::collections::HashMap<String, String> {
    let mut top: std::collections::HashMap<String, (String, i64)> =
        std::collections::HashMap::new();
    for (library_id, reason, failures) in reasons {
        match top.get_mut(&library_id) {
            Some((best, most)) => {
                if failures > *most || (failures == *most && reason < *best) {
                    *best = reason;
                    *most = failures;
                }
            }
            None => {
                top.insert(library_id, (reason, failures));
            }
        }
    }
    top.into_iter()
        .map(|(library_id, (reason, _))| (library_id, reason))
        .collect()
}

impl crate::AppUseCase {
    /// Episode master progress of every library with the episode switch
    /// on, in library order, reading only the `parts` asked for: the episode
    /// counts in one grouped statement, the failures in another. Requires
    /// catalog or library settings access.
    pub async fn poster_overlay_episode_masters(
        &self,
        actor: &scryer_domain::User,
        parts: EpisodeMasterCountParts,
    ) -> AppResult<Vec<EpisodeMasterLibraryCounts>> {
        self.require_library_settings_read_permission(actor).await?;
        let overlays = self.require_poster_overlays()?;
        let repository = &overlays.repository;
        let libraries = repository.list_library_configs().await?;
        let mut counts: std::collections::HashMap<String, EpisodeMasterLibraryCounts> =
            if parts.episodes {
                repository
                    .episode_master_counts()
                    .await?
                    .into_iter()
                    .map(|counts| (counts.library_id.clone(), counts))
                    .collect()
            } else {
                std::collections::HashMap::new()
            };
        let (mut failed, mut reasons) = if parts.failures {
            let rows = repository.episode_master_failure_reasons().await?;
            let mut failed: std::collections::HashMap<String, i64> =
                std::collections::HashMap::new();
            for (library_id, _, failures) in &rows {
                *failed.entry(library_id.clone()).or_default() += failures;
            }
            (failed, top_failure_reasons(rows))
        } else {
            Default::default()
        };
        Ok(libraries
            .into_iter()
            .filter(|library| library.episodes_enabled && library.facet.is_ok())
            .map(|library| {
                let mut row = counts.remove(&library.library_id).unwrap_or_else(|| {
                    EpisodeMasterLibraryCounts {
                        library_id: library.library_id.clone(),
                        ..EpisodeMasterLibraryCounts::default()
                    }
                });
                row.failed = failed.remove(&library.library_id).unwrap_or_default();
                row.top_failure_reason = reasons.remove(&library.library_id);
                row
            })
            .collect())
    }
}

/// What one master pass did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EpisodeMasterPassCounts {
    pub fetched: usize,
    pub failed: usize,
}

impl EpisodeMasterPassCounts {
    fn add(&mut self, other: Self) {
        self.fetched += other.fetched;
        self.failed += other.failed;
    }
}

impl super::AppPosterOverlayServices {
    /// Ask the master loop to fetch the missing masters of `scope`.
    /// Requests made before the loop gets to them are merged. Nothing is
    /// asked where no master files are kept, while no library has its
    /// episode switch on, or for no titles.
    pub fn request_episode_masters(&self, scope: EpisodeMasterScope<'_>) {
        if self.episode_masters.is_none()
            || !self
                .any_episodes_enabled
                .load(std::sync::atomic::Ordering::Relaxed)
            || matches!(scope, EpisodeMasterScope::Titles(titles) if titles.is_empty())
        {
            return;
        }
        if let Ok(mut request) = self.masters_request.lock() {
            request.merge(scope);
        }
        self.masters_wake.notify_one();
    }

    /// Ask the master loop to clear away masters and files that are no
    /// longer wanted. Merged like fetch requests. Asked wherever master
    /// files are kept, whatever the episode switches say, so files of a
    /// library switched off still go when their title does.
    pub fn request_episode_master_cleanup(&self, cleanup: EpisodeMasterCleanup<'_>) {
        if self.episode_masters.is_none()
            || matches!(
                cleanup,
                EpisodeMasterCleanup::FilesRemoved(titles)
                    | EpisodeMasterCleanup::TitlesDeleted(titles) if titles.is_empty()
            )
        {
            return;
        }
        if let Ok(mut request) = self.masters_request.lock() {
            request.merge_cleanup(cleanup);
        }
        self.masters_wake.notify_one();
    }

    /// Take only the fetches asked for, leaving cleanups and sweeps for the
    /// loop's next turn.
    fn take_episode_master_fetches(&self) -> EpisodeMasterRequest {
        self.masters_request
            .lock()
            .map(|mut request| request.take_fetches())
            .unwrap_or_default()
    }

    /// The episode master loop: waits until masters are asked for, then
    /// fetches them, one request at a time. Requests made meanwhile are
    /// merged and run next. Only this loop fetches masters, so no two
    /// fetches of one episode overlap. With nothing asked it does nothing.
    /// `context` reads the facets turned off for the instance, and where
    /// episode countdowns come from, before each request; while it fails,
    /// the request is kept for the next wake. The cleanups and sweeps of a request that fails are held
    /// in memory and run again with the next request, up to
    /// `CLEANUP_ATTEMPTS` failed runs in a row; then they are dropped and
    /// left to the next sweep. Returns once `stop` completes, mid-fetch
    /// included.
    pub async fn run_episode_master_loop<F, Fut, C>(
        &self,
        context: F,
        stop: impl std::future::Future<Output = ()>,
    ) where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = AppResult<C>>,
        C: Into<EpisodeMasterContext>,
    {
        let mut stop = std::pin::pin!(stop);
        // Cleanups of the last failed request, and how many requests in a
        // row have failed with them.
        let mut held = EpisodeMasterRequest::default();
        let mut failures: u32 = 0;
        loop {
            tokio::select! {
                _ = &mut stop => return,
                _ = self.masters_wake.notified() => {}
            }
            loop {
                // Read before the request is taken, so a failed read keeps
                // it for the next wake.
                let context: EpisodeMasterContext = match context().await {
                    Ok(context) => context.into(),
                    Err(error) => {
                        tracing::warn!(%error, "episode masters held: facets unreadable");
                        break;
                    }
                };
                let mut request = self.take_episode_master_request();
                if request.is_empty() {
                    break;
                }
                // Held cleanups ride along with new work only, so a wake
                // with nothing asked never retries them.
                let retrying = !held.is_empty();
                request.merge_cleanups(std::mem::take(&mut held));
                tokio::select! {
                    _ = &mut stop => return,
                    result = self.run_episode_master_request_in(&request, &context) => {
                        match result {
                            Ok(masters) if masters.fetched + masters.failed > 0 => tracing::info!(
                                fetched = masters.fetched,
                                failed = masters.failed,
                                "episode masters fetched"
                            ),
                            Ok(_) => {}
                            Err(error) => {
                                tracing::warn!(%error, "episode master fetch failed");
                                let cleanups = request.cleanups();
                                if !cleanups.is_empty() {
                                    failures = if retrying { failures + 1 } else { 1 };
                                    if failures < CLEANUP_ATTEMPTS {
                                        held = cleanups;
                                    } else {
                                        tracing::warn!(
                                            attempts = failures,
                                            titles = cleanups.cleanup_titles.len(),
                                            "episode master cleanup dropped until the next sweep"
                                        );
                                    }
                                }
                            }
                        }
                        if held.is_empty() {
                            failures = 0;
                        }
                    }
                }
                self.masters_runs.send_modify(|runs| *runs += 1);
            }
        }
    }

    /// Of `episode_ids`, those with a ready master, overlay drawn or not, in
    /// a library with the episode switch on, as `(episode id, title id)`.
    /// Read by primary key in one batched statement; nothing is read where
    /// no master files are kept or no library has the switch on.
    pub(crate) async fn episodes_with_masters(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        if self.episode_masters.is_none()
            || episode_ids.is_empty()
            || !self
                .any_episodes_enabled
                .load(std::sync::atomic::Ordering::Relaxed)
        {
            return Ok(Vec::new());
        }
        Ok(self
            .repository
            .ready_episode_masters(episode_ids)
            .await?
            .into_iter()
            .map(|served| (served.episode_id, served.title_id))
            .collect())
    }

    /// Follows the count of requests the master loop has finished.
    pub fn episode_master_runs(&self) -> tokio::sync::watch::Receiver<u64> {
        self.masters_runs.subscribe()
    }

    /// Take the request the master loop is to run, leaving nothing asked.
    pub(crate) fn take_episode_master_request(&self) -> EpisodeMasterRequest {
        self.masters_request
            .lock()
            .map(|mut request| std::mem::take(&mut *request))
            .unwrap_or_default()
    }

    /// The local copy of an episode's still for an image-route variant: the
    /// small copy for `w300`, the master for `original`, or the episode
    /// overlay of the same size once one is drawn. Only a ready master in a
    /// library with the episode switch on is served; anything else is
    /// `Original`, and the proxied still is served as before. The master row
    /// is read once by primary key: `answer_current` is given its ETag
    /// first, and when it answers (a matching revalidation) the file is not
    /// read.
    pub async fn episode_master_image_or_answer<A: Send>(
        &self,
        episode_id: &str,
        variant: &str,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<super::PosterOverlayImageRead<A>> {
        use super::PosterOverlayImageRead;
        let Some(files) = &self.episode_masters else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let Some(variant) = EpisodeMasterVariant::from_route(variant) else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let Some(served) = self
            .repository
            .ready_episode_masters(&[episode_id.to_string()])
            .await?
            .into_iter()
            .next()
        else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let plain_etag = || {
            let digest = match variant {
                EpisodeMasterVariant::Small | EpisodeMasterVariant::OverlaySmall => {
                    &served.small_digest
                }
                EpisodeMasterVariant::Master | EpisodeMasterVariant::Overlay => {
                    &served.master_digest
                }
            };
            format!("episode-master:{digest}")
        };
        // The overlay when one is drawn; the plain master otherwise, or when
        // the overlay file is missing.
        let (first, etag) = match served.render_output_digest.as_deref() {
            Some(digest) => {
                let overlay = variant.overlay();
                let size = match overlay {
                    EpisodeMasterVariant::OverlaySmall => "small",
                    _ => "full",
                };
                (overlay, format!("episode-overlay:{digest}:{size}"))
            }
            None => (variant, plain_etag()),
        };
        if let Some(answer) = answer_current(&etag) {
            return Ok(PosterOverlayImageRead::Answered(answer));
        }
        let image = |bytes, etag| {
            PosterOverlayImageRead::Image(super::PosterOverlayImage {
                bytes,
                content_type: crate::ImageFormat::Webp.content_type(),
                etag,
            })
        };
        if let Some(bytes) = files
            .read_master(&served.title_id, &served.episode_id, first)
            .await?
        {
            return Ok(image(bytes, etag));
        }
        if first == variant {
            return Ok(PosterOverlayImageRead::Original);
        }
        Ok(
            match files
                .read_master(&served.title_id, &served.episode_id, variant)
                .await?
            {
                Some(bytes) => image(bytes, plain_etag()),
                None => PosterOverlayImageRead::Original,
            },
        )
    }

    /// Run a merged request: first the cleanup of titles that lost files,
    /// then the fetches (every title when asked, otherwise each named
    /// library, the named titles, then the due retries), then the sweep.
    /// The sweep runs last, after every fetch of the request has saved its
    /// rows, so it never sees a master whose row is still to be written.
    /// No episode is dated: an overlay drawn with a countdown is drawn
    /// again without it.
    pub async fn run_episode_master_request(
        &self,
        request: &EpisodeMasterRequest,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<EpisodeMasterPassCounts> {
        self.run_episode_master_request_in(request, &excluded_facets.to_vec().into())
            .await
    }

    /// [`Self::run_episode_master_request`] with the episode countdowns
    /// `context` gives.
    pub(crate) async fn run_episode_master_request_in(
        &self,
        request: &EpisodeMasterRequest,
        context: &EpisodeMasterContext,
    ) -> AppResult<EpisodeMasterPassCounts> {
        let excluded_facets = context.excluded_facets.as_slice();
        let Some(files) = self.episode_masters.clone() else {
            return Ok(EpisodeMasterPassCounts::default());
        };
        if !request.cleanup_titles.is_empty() {
            let titles = request.cleanup_titles.iter().cloned().collect::<Vec<_>>();
            self.remove_masters_without_file(&titles, excluded_facets)
                .await?;
        }
        let mut counts = self.run_episode_master_fetches(request, context).await?;
        if request.sweep_all {
            self.sweep_episode_masters(&files, None, context, &mut counts)
                .await?;
        } else if !request.cleanup_titles.is_empty() || !request.sweep_titles.is_empty() {
            let titles = request
                .cleanup_titles
                .union(&request.sweep_titles)
                .cloned()
                .collect::<Vec<_>>();
            self.sweep_episode_masters(&files, Some(titles), context, &mut counts)
                .await?;
        }
        Ok(counts)
    }

    /// Remove the master rows of episodes of `title_ids` left with no file
    /// linked, a page of titles per read. Their files go in the sweep that
    /// follows, once these removals are committed.
    async fn remove_masters_without_file(
        &self,
        title_ids: &[String],
        excluded_facets: &[MediaFacet],
    ) -> AppResult<()> {
        let mut removed = 0;
        for page in title_ids.chunks(CLEANUP_TITLE_PAGE) {
            removed += self
                .repository
                .remove_episode_masters_without_file(page, excluded_facets)
                .await?
                .len();
        }
        if removed > 0 {
            tracing::info!(
                removed,
                "episode masters removed: their episodes have no file"
            );
        }
        Ok(())
    }

    /// Sweep the stored master files: the directories of `title_ids`, or
    /// every title directory. A bounded batch of directories is listed at a
    /// time, off the async runtime. A full sweep first removes, for the
    /// titles of the batch's files and outside `excluded_facets`, the
    /// master rows of episodes with no file linked, the rule a removal
    /// event applies, and commits that before any file goes. The master
    /// rows of the episodes found are then read by id with letter case
    /// ignored; a file is removed only when no row's id matches its own in
    /// any case, with its name built again from the ids. Anything else is
    /// left alone and counted, and the totals are logged once. Between
    /// batches the loop yields and runs any fetch asked for meanwhile, so a
    /// long sweep holds no fetch back; those fetches save their rows before
    /// the next batch is listed.
    async fn sweep_episode_masters(
        &self,
        files: &std::sync::Arc<dyn EpisodeMasterFiles>,
        title_ids: Option<Vec<String>>,
        context: &EpisodeMasterContext,
        counts: &mut EpisodeMasterPassCounts,
    ) -> AppResult<()> {
        let excluded_facets = context.excluded_facets.as_slice();
        let full = title_ids.is_none();
        let mut sweep = files.sweep(title_ids);
        let mut totals = EpisodeMasterSweepTotals::default();
        loop {
            let listed_at = std::time::Instant::now();
            let Some(listing) = sweep.next_batch(SWEEP_DIRECTORIES).await? else {
                break;
            };
            totals.listing += listed_at.elapsed();
            totals.directories += listing.directories;
            totals.files += listing.files.len();
            totals.foreign += listing.foreign;
            totals.temporary += listing.temporary;
            totals.unreadable += listing.unreadable;
            if !listing.files.is_empty() {
                let checked_at = std::time::Instant::now();
                if full {
                    // The masters of these titles' episodes left with no
                    // file linked, as a removal event clears them: their
                    // rows are removed and committed here, so the row read
                    // below finds none and their files go with the rest.
                    // This catches a cleanup dropped after failing.
                    let titles = listing
                        .files
                        .iter()
                        .map(|file| file.title_id.clone())
                        .collect::<std::collections::BTreeSet<_>>()
                        .into_iter()
                        .collect::<Vec<_>>();
                    totals.rows_removed += self
                        .repository
                        .remove_episode_masters_without_file(&titles, excluded_facets)
                        .await?
                        .len();
                }
                let episode_ids = listing
                    .files
                    .iter()
                    .map(|file| file.episode_id.clone())
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>();
                // Rows by id with letter case ignored: on a volume that
                // ignores case, a file named like a row's id in other case
                // is that row's file.
                let mut rows: std::collections::HashMap<String, Vec<(String, String)>> =
                    std::collections::HashMap::new();
                for (episode_id, title_id) in self
                    .repository
                    .episode_master_titles_ignoring_case(&episode_ids)
                    .await?
                {
                    rows.entry(episode_id.to_ascii_lowercase())
                        .or_default()
                        .push((episode_id, title_id));
                }
                totals.row_checks += checked_at.elapsed();
                let mut orphans = Vec::new();
                for file in listing.files {
                    let Some(matches) = rows.get(&file.episode_id.to_ascii_lowercase()) else {
                        orphans.push(file);
                        continue;
                    };
                    let exact = matches
                        .iter()
                        .find(|(episode_id, _)| *episode_id == file.episode_id);
                    match exact {
                        Some((_, title_id)) if *title_id == file.title_id => totals.kept += 1,
                        // A row of another title: not this file's to judge.
                        Some(_) => totals.wrong_directory += 1,
                        // A row whose id differs only in case: kept.
                        None => totals.case_differs += 1,
                    }
                }
                if !orphans.is_empty() {
                    totals.removal.add(files.remove_master_files(orphans).await);
                }
            }
            tokio::task::yield_now().await;
            let fetches = self.take_episode_master_fetches();
            if !fetches.is_empty() {
                match self.run_episode_master_fetches(&fetches, context).await {
                    Ok(fetched) => counts.add(fetched),
                    Err(error) => tracing::warn!(%error, "episode master fetch failed"),
                }
            }
        }
        if totals.rows_removed > 0 {
            tracing::info!(
                removed = totals.rows_removed,
                "episode masters removed: their episodes have no file"
            );
        }
        if totals.removal.removed + totals.removal.failed > 0 {
            tracing::info!(
                removed = totals.removal.removed,
                failed = totals.removal.failed,
                "episode master files without a master removed"
            );
        }
        tracing::debug!(
            full,
            directories = totals.directories,
            files = totals.files,
            kept = totals.kept,
            removed = totals.removal.removed,
            failed = totals.removal.failed,
            directories_removed = totals.removal.directories,
            wrong_directory = totals.wrong_directory,
            case_differs = totals.case_differs,
            rows_removed = totals.rows_removed,
            foreign = totals.foreign + totals.removal.foreign,
            temporary = totals.temporary,
            unreadable = totals.unreadable,
            listing_ms = u64::try_from(totals.listing.as_millis()).unwrap_or(u64::MAX),
            row_checks_ms = u64::try_from(totals.row_checks.as_millis()).unwrap_or(u64::MAX),
            "episode master sweep"
        );
        Ok(())
    }

    /// The fetches of a merged request.
    async fn run_episode_master_fetches(
        &self,
        request: &EpisodeMasterRequest,
        context: &EpisodeMasterContext,
    ) -> AppResult<EpisodeMasterPassCounts> {
        if request.all {
            return self
                .fetch_episode_masters_in(EpisodeMasterScope::All, context)
                .await;
        }
        let mut counts = EpisodeMasterPassCounts::default();
        for library_id in &request.libraries {
            counts.add(
                self.fetch_episode_masters_in(EpisodeMasterScope::Library(library_id), context)
                    .await?,
            );
        }
        if !request.titles.is_empty() {
            let titles = request.titles.iter().cloned().collect::<Vec<_>>();
            counts.add(
                self.fetch_episode_masters_in(EpisodeMasterScope::Titles(&titles), context)
                    .await?,
            );
        }
        if request.due_retries {
            counts.add(
                self.fetch_episode_masters_in(EpisodeMasterScope::DueRetries, context)
                    .await?,
            );
        }
        if request.renders {
            counts.add(
                self.fetch_episode_masters_in(EpisodeMasterScope::Renders, context)
                    .await?,
            );
        }
        Ok(counts)
    }

    /// Fetch the master of every episode of `scope` that needs one, in
    /// libraries with episode overlays on, then bring the episode overlays
    /// of the same titles up to date. Titles of `excluded_facets` are left
    /// alone. A pass that finds nothing to fetch or draw writes nothing.
    /// No episode is dated: an overlay drawn with a countdown is drawn again
    /// without it.
    pub async fn fetch_episode_masters(
        &self,
        scope: EpisodeMasterScope<'_>,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<EpisodeMasterPassCounts> {
        self.fetch_episode_masters_in(scope, &excluded_facets.to_vec().into())
            .await
    }

    /// [`Self::fetch_episode_masters`] with the episode countdowns `context`
    /// gives.
    pub async fn fetch_episode_masters_in(
        &self,
        scope: EpisodeMasterScope<'_>,
        context: &EpisodeMasterContext,
    ) -> AppResult<EpisodeMasterPassCounts> {
        let excluded_facets = context.excluded_facets.as_slice();
        let mut counts = EpisodeMasterPassCounts::default();
        let Some(files) = self.episode_masters.clone() else {
            return Ok(counts);
        };
        let (library_id, fetch) = match scope {
            EpisodeMasterScope::Titles(title_ids) => {
                for page in title_ids.chunks(MASTER_TITLE_PAGE) {
                    self.fetch_masters_of(&files, page, context, &mut counts)
                        .await?;
                }
                return Ok(counts);
            }
            EpisodeMasterScope::DueRetries => {
                self.retry_due_masters(&files, context, &mut counts).await?;
                return Ok(counts);
            }
            EpisodeMasterScope::Library(library_id) => (Some(library_id), true),
            EpisodeMasterScope::All => (None, true),
            EpisodeMasterScope::Renders => (None, false),
        };
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_episode_master_title_ids(
                    after.as_deref(),
                    MASTER_TITLE_PAGE,
                    excluded_facets,
                    library_id,
                )
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            if fetch {
                self.fetch_masters_of(&files, &page, context, &mut counts)
                    .await?;
            } else {
                self.render_episode_overlays(&files, &page, context, None, None)
                    .await?;
            }
            if page.len() < MASTER_TITLE_PAGE {
                break;
            }
            after = Some(last);
        }
        Ok(counts)
    }

    /// Failed masters whose retry is due, a batch at a time, keyset-paged
    /// on the retry index so a row that fails again, and so falls due
    /// later, is not read twice.
    async fn retry_due_masters(
        &self,
        files: &std::sync::Arc<dyn EpisodeMasterFiles>,
        context: &EpisodeMasterContext,
        counts: &mut EpisodeMasterPassCounts,
    ) -> AppResult<()> {
        let excluded_facets = context.excluded_facets.as_slice();
        let now = Utc::now();
        let mut after: Option<(DateTime<Utc>, String)> = None;
        loop {
            let due = self
                .repository
                .list_due_episode_master_retries(after.as_ref(), excluded_facets, now, MASTER_BATCH)
                .await?;
            let Some(last) = due.last() else {
                return Ok(());
            };
            let full = due.len() == MASTER_BATCH;
            after = Some((last.retry_after, last.candidate.episode_id.clone()));
            let batch = due.into_iter().map(|due| due.candidate).collect::<Vec<_>>();
            let titles = batch
                .iter()
                .map(|candidate| candidate.title_id.clone())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            let fetched = counts.fetched;
            self.fetch_and_save(files, batch, counts).await?;
            // Masters that are ready now get their overlays.
            if counts.fetched > fetched {
                self.render_episode_overlays(files, &titles, context, None, None)
                    .await?;
            }
            if !full {
                return Ok(());
            }
        }
    }

    /// Fetch one batch of candidates and record every outcome in one write.
    async fn fetch_and_save(
        &self,
        files: &std::sync::Arc<dyn EpisodeMasterFiles>,
        batch: Vec<EpisodeMasterCandidate>,
        counts: &mut EpisodeMasterPassCounts,
    ) -> AppResult<()> {
        use futures_util::StreamExt;
        let (files, purge_gate) = (files.clone(), self.purge_gate.clone());
        let fetches = futures_util::stream::iter(batch)
            .map(move |candidate| fetch_one(files.clone(), purge_gate.clone(), candidate))
            .buffer_unordered(masters_in_flight())
            .collect::<Vec<_>>()
            .await;
        for fetch in &fetches {
            match fetch.outcome {
                EpisodeMasterOutcome::Ready { .. } => counts.fetched += 1,
                EpisodeMasterOutcome::Failed { .. } => counts.failed += 1,
            }
        }
        self.repository.save_episode_master_fetches(&fetches).await
    }

    /// Every candidate of one page of titles, a batch at a time, then the
    /// episode overlays of the page. Each candidate fetched is recorded,
    /// ready or failed, which takes it out of the next read, so the reads
    /// end.
    async fn fetch_masters_of(
        &self,
        files: &std::sync::Arc<dyn EpisodeMasterFiles>,
        title_ids: &[String],
        context: &EpisodeMasterContext,
        counts: &mut EpisodeMasterPassCounts,
    ) -> AppResult<()> {
        let excluded_facets = context.excluded_facets.as_slice();
        loop {
            let now = Utc::now();
            let batch = self
                .repository
                .list_episode_master_candidates(title_ids, excluded_facets, now, MASTER_BATCH)
                .await?;
            if batch.is_empty() {
                break;
            }
            let full = batch.len() == MASTER_BATCH;
            self.fetch_and_save(files, batch, counts).await?;
            if !full {
                break;
            }
        }
        self.render_episode_overlays(files, title_ids, context, None, None)
            .await
    }

    /// Bring the episode overlays of `title_ids` up to date: each ready
    /// master in a library with the episode switch on, whose episode has a
    /// file, is drawn over again when the master, the template, the
    /// episode's badge fields or its countdown changed since its overlay was
    /// drawn. A dated episode gets the landscape form of its template's
    /// countdown on top, as its pushed image does, and its key carries the
    /// countdown's day and template, so a new day draws it again. A few titles are read at a
    /// time: their masters in one statement, their episodes' files in
    /// another, and, where `context` dates episodes, their dates in a third
    /// unless `rows` holds them. The draws of a batch run on the artwork
    /// pool and are recorded in one write. A draw that fails is logged and
    /// tried again on the next check; nothing is written for it, so a title
    /// with nothing to draw writes nothing. An episode no badge applies to
    /// is recorded without an overlay, so its plain master is served.
    /// `held` is the file work the caller already holds, which is not taken
    /// again; a caller holding none asks for a pass once something changed,
    /// so media servers get the new images.
    pub(crate) async fn render_episode_overlays(
        &self,
        files: &std::sync::Arc<dyn EpisodeMasterFiles>,
        title_ids: &[String],
        context: &EpisodeMasterContext,
        rows: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
        held: Option<&super::service::FileWorkGuard<'_>>,
    ) -> AppResult<()> {
        use futures_util::StreamExt;
        if files.overlay_template().is_none() {
            return Ok(());
        }
        let excluded_facets = context.excluded_facets.as_slice();
        let mut rendered = 0usize;
        let mut failed = 0usize;
        // Episodes whose overlay went because no badge applies any more.
        let mut changed = 0usize;
        for page in title_ids.chunks(RENDER_TITLE_PAGE) {
            let candidates = self
                .repository
                .list_episode_overlay_candidates(page, excluded_facets)
                .await?;
            if candidates.is_empty() {
                continue;
            }
            let templates = EpisodeTemplates::for_candidates(
                self.repository.as_ref(),
                files.as_ref(),
                self.engine.as_ref(),
                &candidates,
            )
            .await?;
            let titles = candidates
                .iter()
                .map(|candidate| candidate.title_id.clone())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            let facts = self
                .repository
                .load_episode_media_facts_for_titles(&titles)
                .await?;
            let countdowns = match &context.dating {
                Some(dating) => dating.episode_countdowns(&titles, rows).await?,
                None => std::collections::HashMap::new(),
            };
            let mut work = Vec::new();
            // Episodes no badge applies to: the plain master is served, and
            // an overlay drawn before is no longer named.
            let mut plain = Vec::new();
            for candidate in candidates {
                let Some(template) = templates.for_candidate(&candidate) else {
                    continue;
                };
                let template = template.clone();
                let fields = facts
                    .get(&candidate.episode_id)
                    .map(|files| super::OverlayFields::aggregate(files))
                    .unwrap_or_default()
                    .for_template(&template.svg);
                let countdown = countdowns.get(&candidate.episode_id).copied();
                // Undated, the key is the one drawn before countdowns were.
                let hash = super::push_change_key(
                    &super::input_hash(&candidate.master_digest, &template.version, &fields),
                    countdown,
                    &template.countdown.version,
                );
                let fields = fields.with_countdown(countdown);
                if candidate.render_input_hash.as_deref() == Some(hash.as_str()) {
                    continue;
                }
                if fields.is_empty() {
                    plain.push(EpisodeOverlayRender {
                        episode_id: candidate.episode_id,
                        master_digest: candidate.master_digest,
                        input_hash: hash,
                        output_digest: None,
                        at: Utc::now(),
                    });
                } else {
                    work.push((candidate, template, hash, fields));
                }
            }
            drop(facts);
            if !plain.is_empty() {
                self.repository.save_episode_overlay_renders(&plain).await?;
                changed += plain.len();
            }
            let mut work = work.into_iter().peekable();
            while work.peek().is_some() {
                let batch = work.by_ref().take(MASTER_BATCH).collect::<Vec<_>>();
                // Held while files are written and their rows recorded, so
                // housekeeping never removes a master's files in between.
                let _file_work = match held {
                    Some(_) => None,
                    None => Some(self.purge_gate.file_work().await),
                };
                let files = files.clone();
                let draws = futures_util::stream::iter(batch)
                    .map(move |item| draw_one(files.clone(), item))
                    .buffer_unordered(masters_in_flight())
                    .collect::<Vec<_>>()
                    .await;
                let mut renders = Vec::with_capacity(draws.len());
                for (candidate, input_hash, drawn) in draws {
                    match drawn {
                        Ok(image) => renders.push(EpisodeOverlayRender {
                            episode_id: candidate.episode_id,
                            master_digest: candidate.master_digest,
                            input_hash,
                            output_digest: Some(image.digest),
                            at: Utc::now(),
                        }),
                        Err(error) => {
                            failed += 1;
                            tracing::debug!(
                                episode_id = %candidate.episode_id,
                                %error,
                                "episode overlay could not be drawn"
                            );
                        }
                    }
                }
                if !renders.is_empty() {
                    rendered += renders.len();
                    self.repository
                        .save_episode_overlay_renders(&renders)
                        .await?;
                }
            }
        }
        if rendered + failed > 0 {
            tracing::info!(rendered, failed, "episode overlays drawn");
        }
        // Media servers show the new images after the pass this asks for;
        // a pass drawing them pushes them itself.
        if held.is_none()
            && rendered + changed > 0
            && self.push_targets().await.is_ok_and(|t| !t.is_empty())
        {
            self.request_pass();
        }
        Ok(())
    }

    /// Housekeeping: remove the masters, small copies and overlays of
    /// episodes marked when their library's episode overlays were turned
    /// off, while they stay off. A master still shown, drawn on, by an item
    /// on a connection with push on is kept until that item has the plain
    /// master back. Each page's rows are deleted in one
    /// transaction, and only then are the files of exactly the rows it
    /// returned removed, every name built again from the ids. Files stay
    /// and are left for the sweep when their removal fails. With nothing
    /// marked it reads one empty page and writes nothing. Returns how many
    /// masters were purged.
    pub async fn purge_marked_episode_masters(&self) -> AppResult<usize> {
        let Some(files) = self.episode_masters.clone() else {
            return Ok(0);
        };
        let mut purged = 0;
        let mut failed = 0;
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_purgeable_episode_masters(after.as_deref(), PURGE_PAGE)
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            // Held from the removal of the rows until their files are gone,
            // so a master fetched again meanwhile keeps its new files.
            let purge = self.purge_gate.purge().await;
            let removed = self.repository.purge_marked_episode_masters(&page).await?;
            purged += removed.len();
            let refs = removed
                .into_iter()
                .flat_map(|(episode_id, title_id)| {
                    EpisodeMasterVariant::ALL.map(|variant| EpisodeMasterFileRef {
                        title_id: title_id.clone(),
                        episode_id: episode_id.clone(),
                        variant,
                    })
                })
                .collect::<Vec<_>>();
            if !refs.is_empty() {
                failed += remove_purged_master_files(&purge, files.as_ref(), refs)
                    .await
                    .failed;
            }
            after = Some(last);
        }
        if purged > 0 {
            tracing::info!(
                purged,
                failed,
                "removed episode masters of libraries with episode overlays off"
            );
        }
        Ok(purged)
    }
}

/// Titles whose episode overlays are checked per read. Small, since a
/// title can have thousands of episodes.
const RENDER_TITLE_PAGE: usize = 10;
/// Marked masters read per page of a purge.
const PURGE_PAGE: usize = 500;

/// Draw one episode's overlay; the candidate and its input hash come back
/// with the outcome.
async fn draw_one(
    files: std::sync::Arc<dyn EpisodeMasterFiles>,
    (candidate, template, input_hash, fields): (
        EpisodeOverlayCandidate,
        EpisodeTemplate,
        String,
        super::OverlayFields,
    ),
) -> (
    EpisodeOverlayCandidate,
    String,
    AppResult<EpisodeMasterImage>,
) {
    // The values are made here, not carried through the stream: they borrow
    // static field names, which a stream item may not hold.
    let drawn = files
        .render_overlay(
            &candidate.title_id,
            &candidate.episode_id,
            &template.svg,
            &template.countdown.svg,
            fields.template_values(),
            &input_hash,
        )
        .await;
    (candidate, input_hash, drawn)
}

/// Remove the files of masters whose rows a purge just removed; only
/// callable under that purge's hold.
async fn remove_purged_master_files(
    _purge: &super::service::PurgeGuard<'_>,
    files: &dyn EpisodeMasterFiles,
    refs: Vec<EpisodeMasterFileRef>,
) -> EpisodeMasterRemoval {
    files.remove_master_files(refs).await
}

async fn fetch_one(
    files: std::sync::Arc<dyn EpisodeMasterFiles>,
    purge_gate: super::service::PurgeGate,
    candidate: EpisodeMasterCandidate,
) -> EpisodeMasterFetch {
    let source_url = episode_still_fetch_url(&candidate.image_url);
    let source_identity = crate::helpers::blake3_identity_hex(
        crate::helpers::HashDomain::EpisodeMasterSource,
        &source_url,
    );
    // Held while the files are written, so housekeeping never removes them
    // in between.
    let made = {
        let _file_work = purge_gate.file_work().await;
        files
            .make_master(&candidate.title_id, &candidate.episode_id, &source_url)
            .await
    };
    let outcome = match made {
        Ok(made) => EpisodeMasterOutcome::Ready {
            master: made.master,
            small: made.small,
        },
        Err(error) => {
            tracing::debug!(
                episode_id = %candidate.episode_id,
                %error,
                "episode still could not be kept as a master"
            );
            EpisodeMasterOutcome::Failed {
                reason: error
                    .reason()
                    .unwrap_or(super::reasons::OverlayReason::EpisodeStillFetchFailed.code())
                    .to_string(),
                retry_after: master_retry_after(
                    Utc::now(),
                    candidate.failure_count.saturating_add(1),
                ),
            }
        }
    };
    EpisodeMasterFetch {
        episode_id: candidate.episode_id,
        title_id: candidate.title_id,
        source_identity,
        outcome,
        at: Utc::now(),
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;

    #[test]
    fn tmdb_stills_are_fetched_at_their_original_size() {
        assert_eq!(
            episode_still_fetch_url("https://image.tmdb.org/t/p/w300/abc.jpg"),
            "https://image.tmdb.org/t/p/original/abc.jpg"
        );
        assert_eq!(
            episode_still_fetch_url(" http://image.tmdb.org/t/p/original/abc.jpg "),
            "https://image.tmdb.org/t/p/original/abc.jpg"
        );
        // Anything else is fetched as stored.
        for stored in [
            "https://artworks.thetvdb.com/banners/episodes/1/2.jpg",
            "https://image.tmdb.org/t/p/abc.jpg",
            "https://image.tmdb.org/t/p/w300/",
            "https://image.tmdb.org.example.test/t/p/w300/abc.jpg",
            "https://image.tmdb.org/t/p/large/abc.jpg",
        ] {
            assert_eq!(episode_still_fetch_url(stored), stored);
        }
    }

    #[test]
    fn retries_back_off_to_a_week() {
        let now = Utc::now();
        assert_eq!(master_retry_after(now, 1), now + chrono::Duration::hours(1));
        assert_eq!(master_retry_after(now, 2), now + chrono::Duration::hours(2));
        assert_eq!(master_retry_after(now, 4), now + chrono::Duration::hours(8));
        assert_eq!(master_retry_after(now, 9), now + chrono::Duration::days(7));
        assert_eq!(
            master_retry_after(now, u32::MAX),
            now + chrono::Duration::days(7)
        );
    }

    #[test]
    fn the_top_failure_reason_is_the_most_common_then_the_first_by_name() {
        let row = |library: &str, reason: &str, failures: i64| {
            (library.to_string(), reason.to_string(), failures)
        };
        let top = top_failure_reasons(vec![
            row("lib-a", "REASON_B", 2),
            row("lib-a", "REASON_C", 5),
            row("lib-a", "REASON_A", 1),
            row("lib-b", "REASON_Z", 3),
            row("lib-b", "REASON_Y", 3),
        ]);
        assert_eq!(top.len(), 2);
        assert_eq!(top["lib-a"], "REASON_C");
        assert_eq!(top["lib-b"], "REASON_Y");
    }

    #[test]
    fn master_requests_merge_and_widen_to_every_title() {
        let names = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        let mut request = EpisodeMasterRequest::default();
        assert!(request.is_empty());
        request.merge(EpisodeMasterScope::Titles(&names(&["b", "a"])));
        request.merge(EpisodeMasterScope::Titles(&names(&["a", "c"])));
        request.merge(EpisodeMasterScope::Library("lib-a"));
        request.merge(EpisodeMasterScope::DueRetries);
        assert_eq!(
            request,
            EpisodeMasterRequest {
                all: false,
                libraries: ["lib-a"].map(String::from).into(),
                titles: ["a", "b", "c"].map(String::from).into(),
                due_retries: true,
                ..EpisodeMasterRequest::default()
            }
        );
        // Every title covers anything else, before or after it.
        request.merge(EpisodeMasterScope::All);
        let every = EpisodeMasterRequest {
            all: true,
            ..EpisodeMasterRequest::default()
        };
        assert_eq!(request, every);
        request.merge(EpisodeMasterScope::Titles(&names(&["d"])));
        request.merge(EpisodeMasterScope::DueRetries);
        assert_eq!(request, every);
        // Past the cap, a list becomes every title.
        let many = (0..=MAX_REQUESTED_TITLES)
            .map(|n| format!("t{n}"))
            .collect::<Vec<_>>();
        let mut request = EpisodeMasterRequest::default();
        request.merge(EpisodeMasterScope::Titles(&many));
        assert_eq!(request, every);
    }

    #[test]
    fn cleanups_merge_apart_from_fetches() {
        let names = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        let mut request = EpisodeMasterRequest::default();
        request.merge_cleanup(EpisodeMasterCleanup::FilesRemoved(&names(&["a"])));
        request.merge_cleanup(EpisodeMasterCleanup::TitlesDeleted(&names(&["b"])));
        assert!(!request.is_empty());
        assert!(!request.has_fetch_work());
        // Every title of a fetch keeps the cleanups asked for.
        request.merge(EpisodeMasterScope::Titles(&names(&["c"])));
        request.merge(EpisodeMasterScope::All);
        assert_eq!(
            request,
            EpisodeMasterRequest {
                all: true,
                cleanup_titles: ["a"].map(String::from).into(),
                sweep_titles: ["b"].map(String::from).into(),
                ..EpisodeMasterRequest::default()
            }
        );
        // Taking the fetches leaves the cleanups for the next turn.
        let fetches = request.take_fetches();
        assert!(fetches.all && fetches.cleanup_titles.is_empty());
        assert!(!request.has_fetch_work() && !request.is_empty());
        // A sweep of every directory covers the named ones, before or
        // after; cleanups of titles that lost files stay.
        request.merge_cleanup(EpisodeMasterCleanup::Sweep);
        request.merge_cleanup(EpisodeMasterCleanup::TitlesDeleted(&names(&["d"])));
        assert_eq!(
            request,
            EpisodeMasterRequest {
                sweep_all: true,
                cleanup_titles: ["a"].map(String::from).into(),
                ..EpisodeMasterRequest::default()
            }
        );
        let many = (0..=MAX_REQUESTED_TITLES)
            .map(|n| format!("t{n}"))
            .collect::<Vec<_>>();
        let mut request = EpisodeMasterRequest::default();
        request.merge_cleanup(EpisodeMasterCleanup::TitlesDeleted(&many));
        assert!(request.sweep_all && request.sweep_titles.is_empty());
    }

    #[test]
    fn held_cleanups_merge_into_the_next_request_without_its_fetches() {
        let names = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        let mut failed = EpisodeMasterRequest::default();
        failed.merge(EpisodeMasterScope::Titles(&names(&["f"])));
        failed.merge_cleanup(EpisodeMasterCleanup::FilesRemoved(&names(&["a"])));
        failed.merge_cleanup(EpisodeMasterCleanup::TitlesDeleted(&names(&["b"])));
        let held = failed.cleanups();
        assert!(!held.has_fetch_work());

        let mut next = EpisodeMasterRequest::default();
        next.merge_cleanup(EpisodeMasterCleanup::FilesRemoved(&names(&["c"])));
        next.merge_cleanups(held.clone());
        assert_eq!(
            next,
            EpisodeMasterRequest {
                cleanup_titles: ["a", "c"].map(String::from).into(),
                sweep_titles: ["b"].map(String::from).into(),
                ..EpisodeMasterRequest::default()
            }
        );
        // A held full sweep covers the named folders; held names past the
        // cap become one.
        let mut next = EpisodeMasterRequest::default();
        next.merge_cleanups(EpisodeMasterRequest {
            sweep_all: true,
            ..held
        });
        assert!(next.sweep_all && next.sweep_titles.is_empty());
        let mut next = EpisodeMasterRequest::default();
        next.merge_cleanup(EpisodeMasterCleanup::TitlesDeleted(&names(&["z"])));
        next.merge_cleanups(EpisodeMasterRequest {
            sweep_titles: (0..MAX_REQUESTED_TITLES).map(|n| format!("t{n}")).collect(),
            ..EpisodeMasterRequest::default()
        });
        assert!(next.sweep_all && next.sweep_titles.is_empty());
        // Held cleanup titles take the same path as new ones: every title
        // is kept, and the cleanup pages through them.
        let mut next = EpisodeMasterRequest::default();
        next.merge_cleanup(EpisodeMasterCleanup::FilesRemoved(&names(&["z"])));
        next.merge_cleanups(EpisodeMasterRequest {
            cleanup_titles: (0..MAX_REQUESTED_TITLES).map(|n| format!("t{n}")).collect(),
            ..EpisodeMasterRequest::default()
        });
        assert_eq!(next.cleanup_titles.len(), MAX_REQUESTED_TITLES + 1);
        assert!(!next.sweep_all && !next.has_fetch_work());
    }
}
