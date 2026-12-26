use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use scryer_domain::{AppPermission, Id, MediaFacet, MediaServerProvider, User};

use super::dated::{Countdown, Countdowns};
use super::fields::{
    OverlayCountdown, OverlayFields, OverlaySampleValues, change_key_countdown, input_hash,
    push_change_key, source_digest, template_digest, template_version,
};
use super::item_artwork::ItemBadgeCounts;
use super::item_badges::{ItemBadgePassCounts, ItemBadges};
use super::pass_memo::in_pass;
use super::plex::PlexPush;
use super::ports::{
    MIN_OVERLAY_RECONCILE_INTERVAL_SECONDS, OverlayTemplateShape, PageDeletionDates,
    PosterCountdownStyle, PosterOverlayDeletionDates, PosterOverlayEngine, PosterOverlayInputs,
    PosterOverlayJellyfinClient, PosterOverlayLibraryConfig, PosterOverlayLibraryUpdate,
    PosterOverlayPlexClient, PosterOverlayPreviewPoster, PosterOverlayPreviewRequest,
    PosterOverlayRenderRequest, PosterOverlayRepository, PosterOverlaySettings, PosterOverlayState,
    PosterOverlayStatusCounts, PosterOverlayTemplate, PosterOverlayThumbnailRequest,
    PosterOverlayVariant, PosterPushConnectionCounts, PushPixels,
};
use super::push::{JellyfinPush, PosterPushCounts, PushTitle};
use super::reasons;
use crate::host_tier::{HostTier, host_tier};
use crate::{
    AppError, AppResult, AppUseCase, ImageProxyKind, ImageProxyOwnerType, ImageProxySourceRecord,
    MediaServerConnectionRepository,
};

/// Keyset page size for library-wide passes.
pub(crate) const OVERLAY_PASS_PAGE: usize = 200;
/// Length of the `?v=` version token, matching the stored-image route.
const PRESENTED_VERSION_LEN: usize = 16;
/// Titles rendered at once. The renders run on the artwork pool, which has
/// one to four workers; this keeps each busy without holding more decoded
/// posters in memory than it can work on: four, or fewer on a host with
/// fewer cores.
pub(super) fn renders_in_flight(cores: usize) -> usize {
    cores.clamp(1, 4)
}
/// Finished renders recorded in one write while a page is still drawing.
const SAVE_FLUSH_TITLES: usize = 50;
/// Longest a finished render waits to be recorded while a page draws.
const SAVE_FLUSH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(30);
/// Fitted posters kept from a page's renders for its push on a host of
/// `tier`, about 6 MB each: two on a small host, one push chunk's on a
/// standard one. A copy past the bound is composed again from the original.
pub(super) fn max_held_push_bases(tier: HostTier) -> usize {
    match tier {
        HostTier::Small => 2,
        HostTier::Standard => super::push::PUSH_CHUNK_TITLES,
    }
}
/// Titles a pass over titles alone is asked for, past which a library-wide
/// pass is asked instead.
const MAX_PASS_TITLES: usize = 10_000;

type ConnectionCache = Arc<Mutex<Option<(Instant, Vec<super::push::PushConnection>)>>>;

/// What a pass needs besides its titles, worked out once per pass.
#[derive(Clone)]
pub struct OverlayPass {
    /// Facets turned off for the instance. Their titles are drawn and
    /// pushed nothing new and show no countdown: a countdown Scryer drew
    /// comes off once and pushed copies are restored.
    pub excluded_facets: Vec<MediaFacet>,
    /// Where countdown dates come from. `None` when no lifecycle rule shows
    /// dates on posters or lifecycle is off: no date is read and no title
    /// carries a countdown, so badges drawn earlier come off.
    pub deletion_dates: Option<Arc<dyn PosterOverlayDeletionDates>>,
    /// The moment countdowns count from; the time of each page when `None`.
    pub now: Option<DateTime<Utc>>,
    /// What happens to season and episode badges.
    pub item_badges: ItemBadges,
    /// The countdown of each poster template, drawn over a dated portrait
    /// poster or season badge whose template shows no lifecycle field, and
    /// alone where a library has overlays off: a title draws the one of the
    /// poster template its library uses.
    pub countdowns: Countdowns,
}

/// Poster overlays: the store, the render engine, and the wake handle the
/// worker listens on. Absent in assemblies without an overlay data root.
#[derive(Clone)]
pub struct AppPosterOverlayServices {
    pub(crate) repository: Arc<dyn PosterOverlayRepository>,
    pub(crate) engine: Arc<dyn PosterOverlayEngine>,
    pub(crate) wake: Arc<tokio::sync::Notify>,
    /// Asks the worker for a Plex list collection sync.
    pub(crate) collections_wake: Arc<tokio::sync::Notify>,
    /// Asks the episode master loop to run [`Self::masters_request`].
    pub(crate) masters_wake: Arc<tokio::sync::Notify>,
    /// The episode masters asked for and not yet fetched.
    pub(crate) masters_request: Arc<Mutex<super::episode_masters::EpisodeMasterRequest>>,
    /// Counts the requests the master loop has finished, for those that
    /// wait on one.
    pub(crate) masters_runs: Arc<tokio::sync::watch::Sender<u64>>,
    /// The library-wide pass in progress, if any. Kept in memory so the
    /// settings page can follow a rebuild without querying the database, and
    /// the pass's run can follow it without polling.
    pass: Arc<tokio::sync::watch::Sender<PosterOverlayPassProgress>>,
    /// The run an operator started by hand, waiting for the worker's next
    /// library-wide pass to take it. Held while such a run is registered, so
    /// two starts at once record one run.
    requested_run: Arc<tokio::sync::Mutex<Option<crate::JobRunHandle>>>,
    /// Titles a pass is asked for, short of a library-wide one, woken
    /// through [`Self::wake`] like it. A library-wide pass covers them.
    pass_titles: Arc<Mutex<std::collections::BTreeSet<String>>>,
    /// The media-server connections posters can be pushed to.
    pub(crate) media_servers: Option<Arc<dyn MediaServerConnectionRepository>>,
    /// Pushes rendered posters to Plex; absent where no client is wired.
    pub(crate) plex: Option<PlexPush>,
    /// Pushes rendered posters to Jellyfin, Emby and Silo; absent where no
    /// client is wired.
    pub(crate) jellyfin: Option<JellyfinPush>,
    /// Connections whose push switch is on, reused within a pass.
    pub(super) push_targets: ConnectionCache,
    /// Whether any library has overlays enabled. Lets the image route skip
    /// the overlay lookup entirely on installs that serve no render. Starts `true` so nothing is
    /// missed before the first refresh.
    pub(super) any_library_enabled: Arc<AtomicBool>,
    /// Whether any library has the episode switch on. Lets the image route
    /// skip the episode master lookup on installs that keep none. Starts
    /// `true` for the same reason.
    pub(super) any_episodes_enabled: Arc<AtomicBool>,
    /// Whether a title of a library with overlays off may hold a countdown
    /// copy. Lets the image route look one up when no library has overlays
    /// on. Starts `true` for the same reason; set again as soon as a pass
    /// saves one.
    pub(super) any_countdown_copies: Arc<CountdownCopies>,
    /// Orders overlay file work against housekeeping purges.
    pub(crate) purge_gate: PurgeGate,
    /// Episode master files; absent where none are kept.
    pub(crate) episode_masters: Option<Arc<dyn super::episode_masters::EpisodeMasterFiles>>,
}

/// Orders overlay file work against housekeeping purges. Each page of titles
/// or episodes being brought up to date holds [`Self::file_work`] while it
/// writes files and records them; housekeeping holds [`Self::purge`] from
/// the removal of a page of marked rows until their files are gone. So a
/// master or copy written for a title is never removed by a purge that
/// decided on that title before it was written. Many file-work holders run
/// at once; a purge waits for them and excludes them.
#[derive(Clone, Default)]
pub(crate) struct PurgeGate(Arc<tokio::sync::RwLock<()>>);

/// Proof that file work is held against purges.
pub(crate) struct FileWorkGuard<'a> {
    _held: tokio::sync::RwLockReadGuard<'a, ()>,
}

/// Proof that a purge holds the gate exclusively. The functions that remove
/// a purged title's files take it, so they cannot run outside a purge.
pub(crate) struct PurgeGuard<'a> {
    _held: tokio::sync::RwLockWriteGuard<'a, ()>,
}

impl PurgeGate {
    /// Held while overlay files are written and their rows recorded.
    pub(crate) async fn file_work(&self) -> FileWorkGuard<'_> {
        FileWorkGuard {
            _held: self.0.read().await,
        }
    }

    /// Held from the removal of marked rows until their files are gone.
    pub(crate) async fn purge(&self) -> PurgeGuard<'_> {
        PurgeGuard {
            _held: self.0.write().await,
        }
    }
}

impl AppPosterOverlayServices {
    pub fn new(
        repository: Arc<dyn PosterOverlayRepository>,
        engine: Arc<dyn PosterOverlayEngine>,
    ) -> Self {
        Self {
            repository,
            engine,
            wake: Arc::new(tokio::sync::Notify::new()),
            collections_wake: Arc::new(tokio::sync::Notify::new()),
            masters_wake: Arc::new(tokio::sync::Notify::new()),
            masters_request: Arc::default(),
            masters_runs: Arc::new(tokio::sync::watch::Sender::new(0)),
            pass: Arc::new(tokio::sync::watch::Sender::new(
                PosterOverlayPassProgress::default(),
            )),
            requested_run: Arc::default(),
            pass_titles: Arc::default(),
            media_servers: None,
            plex: None,
            jellyfin: None,
            push_targets: Arc::new(Mutex::new(None)),
            any_library_enabled: Arc::new(AtomicBool::new(true)),
            any_episodes_enabled: Arc::new(AtomicBool::new(true)),
            any_countdown_copies: Arc::new(CountdownCopies::default()),
            purge_gate: PurgeGate::default(),
            episode_masters: None,
        }
    }

    /// Keep episode masters through `files` for libraries with episode
    /// overlays on.
    pub fn with_episode_masters(
        mut self,
        files: Arc<dyn super::episode_masters::EpisodeMasterFiles>,
    ) -> Self {
        self.episode_masters = Some(files);
        self
    }

    /// Push rendered posters to the Plex connections in `connections`
    /// whose push switch is on, through `client`.
    pub fn with_plex(
        mut self,
        connections: Arc<dyn MediaServerConnectionRepository>,
        client: Arc<dyn PosterOverlayPlexClient>,
    ) -> Self {
        self.media_servers = Some(connections.clone());
        self.plex = Some(PlexPush::new(connections, client));
        self
    }

    /// Push rendered posters to the Jellyfin and Emby connections in
    /// `connections` whose push switch is on, through `client`. A Jellyfin
    /// connection detected as Silo is pushed to through Silo's own API.
    pub fn with_jellyfin(
        mut self,
        connections: Arc<dyn MediaServerConnectionRepository>,
        client: Arc<dyn PosterOverlayJellyfinClient>,
    ) -> Self {
        self.media_servers = Some(connections);
        self.jellyfin = Some(JellyfinPush { client });
        self
    }

    /// When Plex work held back by a maintenance window should run.
    pub(crate) fn plex_resume_at(&self) -> Option<Instant> {
        self.plex.as_ref().and_then(PlexPush::resume_at)
    }

    /// Clear the pending resume once a pass picks the deferred work up.
    pub(crate) fn take_plex_resume_at(&self) -> Option<Instant> {
        self.plex.as_ref().and_then(PlexPush::take_resume_at)
    }

    /// Forget the cached push targets, after a switch or connection change.
    pub fn forget_push_targets(&self) {
        if let Ok(mut cache) = self.push_targets.lock() {
            *cache = None;
        }
    }

    /// Re-read whether any library has overlays or the episode switch on,
    /// and whether any title carries a countdown alone.
    pub async fn refresh_enabled_flag(&self) -> AppResult<()> {
        let libraries = self.repository.list_library_configs().await?;
        let any = libraries.iter().any(|library| library.enabled);
        let any_episodes = libraries.iter().any(|library| library.episodes_enabled);
        let read = self.any_countdown_copies.begin_read();
        let any_countdown = !self
            .repository
            .list_countdown_only_title_ids(None, None, 1)
            .await?
            .is_empty();
        self.any_library_enabled.store(any, Ordering::Relaxed);
        self.any_episodes_enabled
            .store(any_episodes, Ordering::Relaxed);
        self.any_countdown_copies.finish_read(read, any_countdown);
        Ok(())
    }

    /// Whether the image route may find an overlay or countdown copy of a
    /// title poster.
    pub(super) fn may_serve_title_copies(&self) -> bool {
        self.any_library_enabled.load(Ordering::Relaxed) || self.any_countdown_copies.may_exist()
    }

    /// Ask the worker for a library-wide pass.
    pub fn request_pass(&self) {
        self.update_pass(|pass| pass.queued = true);
        self.wake.notify_one();
    }

    /// Take the run an operator started by hand, if one waits for a pass.
    pub(crate) async fn take_requested_run(&self) -> Option<crate::JobRunHandle> {
        self.requested_run.lock().await.take()
    }

    /// Ask the worker for a pass over `title_ids` alone, such as titles
    /// whose episodes a media server scan just mapped. Requests made before
    /// the worker gets to them are merged; past [`MAX_PASS_TITLES`] they
    /// become a library-wide pass. In memory only: nothing is written.
    pub fn request_pass_for_titles(&self, title_ids: &[String]) {
        if title_ids.is_empty() {
            return;
        }
        let too_many = match self.pass_titles.lock() {
            Ok(mut titles) => {
                titles.extend(title_ids.iter().cloned());
                titles.len() > MAX_PASS_TITLES
            }
            Err(_) => true,
        };
        if too_many {
            self.request_pass();
        } else {
            self.wake.notify_one();
        }
    }

    /// Take the titles a pass was asked for, leaving none asked.
    pub(crate) fn take_pass_titles(&self) -> Vec<String> {
        self.pass_titles
            .lock()
            .map(|mut titles| std::mem::take(&mut *titles).into_iter().collect())
            .unwrap_or_default()
    }

    /// Run what the worker was woken for: a library-wide pass when one is
    /// queued, which covers any titles asked for too, or else a pass over
    /// the titles asked for. `pass` is read only when titles are run. With
    /// nothing asked it does nothing.
    pub async fn run_requested_pass<F, Fut>(
        &self,
        reconcile: impl std::future::Future<Output = ()>,
        pass: F,
    ) -> Option<PosterOverlayPassSummary>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = AppResult<OverlayPass>>,
    {
        // A pass already under way clears the queued flag when it starts, so
        // a run handed over just then still asks for its own pass.
        if self.pass_progress().queued || self.requested_run.lock().await.is_some() {
            self.take_pass_titles();
            reconcile.await;
            return None;
        }
        let titles = self.take_pass_titles();
        if titles.is_empty() {
            return None;
        }
        match pass().await {
            Ok(pass) => Some(self.process_titles_in(titles, &pass).await),
            Err(error) => {
                // Left to the next library-wide pass rather than asked again,
                // which would wake the worker straight back into the error.
                tracing::warn!(%error, titles = titles.len(), "overlay pass over titles skipped");
                None
            }
        }
    }

    /// The library-wide pass in progress or queued, if any.
    pub fn pass_progress(&self) -> PosterOverlayPassProgress {
        self.pass.borrow().clone()
    }

    /// Follow the library-wide pass: the receiver wakes when it changes.
    pub(crate) fn subscribe_pass(&self) -> tokio::sync::watch::Receiver<PosterOverlayPassProgress> {
        self.pass.subscribe()
    }

    fn update_pass(&self, change: impl FnOnce(&mut PosterOverlayPassProgress)) {
        self.pass.send_if_modified(|pass| {
            let before = pass.clone();
            change(pass);
            *pass != before
        });
    }

    /// The overlaid poster for an image-route variant. The title's current
    /// overlay is read once: `answer_current` is given its ETag first, and
    /// when it answers (a matching revalidation) the image is not read.
    ///
    /// `presented_url` is the poster address an image token was issued for:
    /// the overlay is served for it only while the title still presents that
    /// poster, so a token for an earlier poster never gets a newer overlay.
    pub async fn image_or_answer<A: Send>(
        &self,
        title_id: &str,
        variant: &str,
        presented_url: Option<&str>,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<PosterOverlayImageRead<A>> {
        if !self.may_serve_title_copies() {
            return Ok(PosterOverlayImageRead::Original);
        }
        let Some(variant) = PosterOverlayVariant::from_route(variant) else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let Some(output_hash) = self
            .repository
            .active_output_hash(title_id, presented_url)
            .await?
        else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let etag = format!("overlay:{output_hash}");
        if let Some(answer) = answer_current(&etag) {
            return Ok(PosterOverlayImageRead::Answered(answer));
        }
        Ok(match self.engine.read_output(title_id, variant).await? {
            Some(bytes) => PosterOverlayImageRead::Image(PosterOverlayImage {
                bytes,
                content_type: crate::ImageFormat::Avif.content_type(),
                etag,
            }),
            None => PosterOverlayImageRead::Original,
        })
    }

    /// Process titles page by page, as `pass` says. Idempotent: a title
    /// whose `input_hash` is unchanged is not re-rendered. Failures are
    /// recorded on the title's state and the previous output keeps being
    /// served.
    pub async fn process_titles_in(
        &self,
        title_ids: Vec<String>,
        pass: &OverlayPass,
    ) -> PosterOverlayPassSummary {
        in_pass(async {
            let mut summary = PosterOverlayPassSummary::default();
            for page in title_ids.chunks(OVERLAY_PASS_PAGE) {
                summary.merge(self.process_page(page, pass, false).await.0);
            }
            summary
        })
        .await
    }

    /// The titles of one library a day's rollover moves on, page by page,
    /// as `pass` says. Only the titles a countdown concerns are visited,
    /// never every title: the dated ones, and the ones whose served copies,
    /// pushed copy, countdown-only state or season and episode badges still
    /// show one, and the ones with an episode overlay that still shows one.
    /// Otherwise nothing is restored or unpresented: a
    /// [`Self::reconcile_in`] does that.
    pub async fn process_library_titles(
        &self,
        library_id: &str,
        pass: &OverlayPass,
    ) -> AppResult<PosterOverlayPassSummary> {
        in_pass(self.process_library_rollover(library_id, pass)).await
    }

    async fn process_library_rollover(
        &self,
        library_id: &str,
        pass: &OverlayPass,
    ) -> AppResult<PosterOverlayPassSummary> {
        let library = self
            .repository
            .list_library_configs()
            .await?
            .into_iter()
            .find(|library| library.library_id == library_id);
        if library
            .as_ref()
            .is_some_and(|library| library.facet.is_err())
        {
            return Ok(PosterOverlayPassSummary::default());
        }
        if !library.is_some_and(|library| library.enabled) {
            let mut summary = self
                .process_without_overlays(Some(library_id), pass)
                .await?;
            summary.merge(
                self.process_countdown_episodes(library_id, &mut HashSet::new(), pass)
                    .await?,
            );
            summary
                .items
                .merge(self.restore_item_badges(pass, Some(library_id)).await);
            return Ok(summary);
        }
        let mut summary = self
            .process_dated_titles(Some(library_id), &[], pass)
            .await?;
        // Titles whose countdown went away keep showing it until visited.
        // Each is visited once, and the dated ones were visited above.
        let mut visited = HashSet::new();
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_countdown_served_title_ids(
                    library_id,
                    after.as_deref(),
                    OVERLAY_PASS_PAGE,
                    &pass.excluded_facets,
                )
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            after = Some(last);
            summary.merge(self.process_undated(page, &mut visited, pass).await?);
        }
        summary.merge(
            self.process_countdown_episodes(library_id, &mut visited, pass)
                .await?,
        );
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_countdown_pushed_title_ids(library_id, after.as_deref(), OVERLAY_PASS_PAGE)
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            after = Some(last);
            summary.merge(self.process_undated(page, &mut visited, pass).await?);
        }
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_item_state_title_ids(Some(library_id), after.as_deref(), OVERLAY_PASS_PAGE)
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            after = Some(last);
            summary.merge(self.process_undated(page, &mut visited, pass).await?);
        }
        Ok(summary)
    }

    /// The titles `pass` dates, of `library_id` alone when given and never
    /// of `skip`, page by page, each once: the walk lists a title under the
    /// first rule that dates it.
    async fn process_dated_titles(
        &self,
        library_id: Option<&str>,
        skip: &[String],
        pass: &OverlayPass,
    ) -> AppResult<PosterOverlayPassSummary> {
        let mut summary = PosterOverlayPassSummary::default();
        let Some(dates) = &pass.deletion_dates else {
            return Ok(summary);
        };
        let mut after: Option<(String, String)> = None;
        loop {
            let page = dates
                .dated_title_ids(
                    library_id,
                    skip,
                    after
                        .as_ref()
                        .map(|(rule, id)| (rule.as_str(), id.as_str())),
                    OVERLAY_PASS_PAGE,
                )
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            let mut listed = HashSet::with_capacity(page.len());
            let title_ids = page
                .into_iter()
                .map(|(_, id)| id)
                .filter(|id| listed.insert(id.clone()))
                .collect::<Vec<_>>();
            summary.merge(self.process_page(&title_ids, pass, false).await.0);
            after = Some(last);
        }
        Ok(summary)
    }

    /// Of `page`, the titles `pass` does not date and `visited` does not
    /// hold, processed as one page and added to `visited`.
    async fn process_undated(
        &self,
        page: Vec<String>,
        visited: &mut HashSet<String>,
        pass: &OverlayPass,
    ) -> AppResult<PosterOverlayPassSummary> {
        // Any dated subject puts a title on the dated walk.
        let due = match &pass.deletion_dates {
            Some(dates) => dates.dated_titles(&page).await?,
            None => HashSet::new(),
        };
        let undated = page
            .into_iter()
            .filter(|title_id| !due.contains(title_id) && visited.insert(title_id.clone()))
            .collect::<Vec<_>>();
        if undated.is_empty() {
            return Ok(PosterOverlayPassSummary::default());
        }
        Ok(self.process_page(&undated, pass, false).await.0)
    }

    /// The undated titles of `library_id` with an episode overlay that still
    /// shows a countdown, page by page, each once: the countdown comes off.
    async fn process_countdown_episodes(
        &self,
        library_id: &str,
        visited: &mut HashSet<String>,
        pass: &OverlayPass,
    ) -> AppResult<PosterOverlayPassSummary> {
        let mut summary = PosterOverlayPassSummary::default();
        if self.episode_masters.is_none() {
            return Ok(summary);
        }
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_countdown_episode_title_ids(
                    library_id,
                    after.as_deref(),
                    OVERLAY_PASS_PAGE,
                    &pass.excluded_facets,
                )
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            after = Some(last);
            summary.merge(self.process_undated(page, visited, pass).await?);
        }
        Ok(summary)
    }

    /// Titles of libraries with overlays off that a deletion countdown
    /// concerns, of `library_id` alone when given: the countdown is drawn on
    /// the dated ones and comes off the ones whose date went away. Driven
    /// from the dated titles and the titles carrying a countdown alone,
    /// never from every title of a library.
    async fn process_without_overlays(
        &self,
        library_id: Option<&str>,
        pass: &OverlayPass,
    ) -> AppResult<PosterOverlayPassSummary> {
        let mut summary = PosterOverlayPassSummary::default();
        if pass.deletion_dates.is_some() {
            // Titles of overlay-enabled libraries get their countdown from
            // the enabled walk.
            let skip = match library_id {
                Some(_) => Vec::new(),
                None => self
                    .repository
                    .list_library_configs()
                    .await?
                    .into_iter()
                    .filter(|library| library.enabled)
                    .map(|library| library.library_id)
                    .collect(),
            };
            summary.merge(self.process_dated_titles(library_id, &skip, pass).await?);
        }
        // Titles carrying a countdown alone whose date went away; the dated
        // ones were brought up to date above.
        let undated_pass = OverlayPass {
            deletion_dates: None,
            ..pass.clone()
        };
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_countdown_only_title_ids(library_id, after.as_deref(), OVERLAY_PASS_PAGE)
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            after = Some(last);
            let undated = match &pass.deletion_dates {
                Some(dates) => {
                    let due = dates.title_deletion_dates(&page).await?;
                    page.into_iter()
                        .filter(|title_id| !due.contains_key(title_id))
                        .collect()
                }
                None => page,
            };
            if !undated.is_empty() {
                summary.merge(self.process_page(&undated, &undated_pass, false).await.0);
            }
        }
        Ok(summary)
    }

    /// The titles of the facets `pass` turns off that still carry a
    /// countdown Scryer drew, page by page: their episode overlays are drawn
    /// again without it, their stored copies come back to the plain poster
    /// or an overlay without it, and every server they were pushed to gets
    /// the originals back. Each title is listed until that is done, so a
    /// pass cut short is finished by the next; a facet already brought back
    /// lists nothing.
    async fn release_frozen_titles(
        &self,
        pass: &OverlayPass,
    ) -> AppResult<PosterOverlayPassSummary> {
        let mut summary = PosterOverlayPassSummary::default();
        if pass.excluded_facets.is_empty() {
            return Ok(summary);
        }
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_frozen_countdown_title_ids(
                    &pass.excluded_facets,
                    after.as_deref(),
                    OVERLAY_PASS_PAGE,
                )
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            after = Some(last);
            if let Some(files) = self.episode_masters.clone() {
                // No facet left out and no episode dated: the page's episode
                // overlays are drawn as they are without a countdown, before
                // their badges come off below.
                let file_work = self.purge_gate.file_work().await;
                if let Err(error) = self
                    .render_episode_overlays(
                        &files,
                        &page,
                        &super::EpisodeMasterContext::default(),
                        None,
                        Some(&file_work),
                    )
                    .await
                {
                    tracing::warn!(%error, "could not draw the episode overlays of a frozen facet");
                }
            }
            summary.merge(self.process_page(&page, pass, false).await.0);
        }
        Ok(summary)
    }

    /// One page of titles: their inputs, states and templates are read
    /// together, each title is brought up to date, the states that changed
    /// are written in one transaction, and the current posters are pushed.
    /// `track` counts each outcome into the running library-wide pass.
    async fn process_page(
        &self,
        title_ids: &[String],
        pass: &OverlayPass,
        track: bool,
    ) -> (
        PosterOverlayPassSummary,
        Vec<(String, PosterOverlayOutcome)>,
    ) {
        let file_work = self.purge_gate.file_work().await;
        let mut summary = PosterOverlayPassSummary::default();
        let excluded_facets = pass.excluded_facets.as_slice();
        let page = match self.read_page(title_ids, pass).await {
            Ok(page) => page,
            Err(error) => {
                tracing::warn!(%error, "could not read poster overlay inputs");
                let message = error.to_string();
                summary.failed += title_ids.len();
                return (
                    summary,
                    title_ids
                        .iter()
                        .map(|id| (id.clone(), PosterOverlayOutcome::Failed(message.clone())))
                        .collect(),
                );
            }
        };
        let shipped = self.engine.shipped_poster_template();
        let countdowns = &pass.countdowns;
        let template_for = |inputs: Option<&PosterOverlayInputs>| {
            page.template_for(inputs, shipped, &countdowns.for_inputs(inputs).svg)
        };
        // A poster drawn again for Scryer is kept, fitted, for the push that
        // follows, but only when some connection is pushed to.
        let keep_push_base = self
            .push_targets()
            .await
            .is_ok_and(|targets| !targets.is_empty());
        let page_render = PageRender {
            excluded_facets,
            keep_push_base,
        };
        // Built up front: a lazy map over the slice would keep the iterator
        // and its closure inside this future, which then is not `Send` for
        // every lifetime the worker needs.
        let mut renders = Vec::with_capacity(title_ids.len());
        for title_id in title_ids {
            let inputs = page.inputs.get(title_id.as_str());
            let prior = page.states.get(title_id.as_str()).cloned();
            let template_svg = template_for(inputs);
            let countdown = countdowns.for_inputs(inputs);
            renders.push(self.render_one(
                title_id,
                inputs,
                prior,
                template_svg,
                countdown,
                page_render,
            ));
        }
        let mut works = futures_util::stream::iter(renders).buffer_unordered(renders_in_flight(
            std::thread::available_parallelism().map_or(1, |n| n.get()),
        ));
        let mut saves = Vec::new();
        let mut presented = Vec::new();
        let mut current = Vec::new();
        let mut retired = Vec::new();
        let mut retired_copies = Vec::new();
        let mut held_bases = 0;
        let max_held_bases = max_held_push_bases(host_tier());
        let mut outcomes = Vec::with_capacity(title_ids.len());
        let mut last_flush = std::time::Instant::now();
        while let Some(work) = works.next().await {
            summary.record(&work.outcome);
            if track {
                self.update_pass(|pass| {
                    pass.processed += 1;
                    match work.outcome {
                        PosterOverlayOutcome::Rendered { .. } => pass.rendered += 1,
                        PosterOverlayOutcome::Failed(_) => pass.failed += 1,
                        _ => {}
                    }
                });
            }
            if work.retired {
                retired.push(work.title_id.clone());
            }
            match (work.retired_copy, work.save) {
                // Saved only once the poster URL no longer names the copy.
                (Some(version), Some(state)) => {
                    retired_copies.push((work.title_id.clone(), version, state));
                }
                (_, Some(state)) => saves.push(state),
                (_, None) => {}
            }
            if let Some(version) = work.presented {
                presented.push((work.title_id.clone(), version));
            }
            if let Some(push_key) = work.push_key {
                // Held only up to a bound; a copy past it is composed again
                // from the original.
                let base = work.push_base.filter(|_| held_bases < max_held_bases);
                held_bases += usize::from(base.is_some());
                current.push((work.title_id.clone(), push_key, work.rerendered, base));
            }
            outcomes.push((work.title_id, work.outcome));
            // Renders can take many seconds each, so finished ones are
            // recorded in batches as the page goes: a restart mid-page keeps
            // them instead of fetching and drawing them all again.
            let pending = saves.len().max(presented.len());
            if pending >= SAVE_FLUSH_TITLES
                || (pending > 0 && last_flush.elapsed() >= SAVE_FLUSH_INTERVAL)
            {
                if let Err(error) = self.repository.save_states(&saves, &presented).await {
                    tracing::warn!(%error, "could not record poster overlay renders");
                    summary.failed += pending;
                    return (summary, outcomes);
                }
                self.any_countdown_copies.note_saved(&saves);
                saves.clear();
                presented.clear();
                last_flush = std::time::Instant::now();
            }
        }
        drop(works);
        // A retired countdown copy: its poster URL goes back first, then its
        // row stops recording the copy, then the files go. Until the row is
        // saved it still names the copy, so a failure or stop in between
        // leaves a title that points at a copy still on disk, and the next
        // pass retires it again.
        let retired_copies = self
            .unpresent_retired_copies(retired_copies, &mut saves, &mut retired)
            .await;
        if (!saves.is_empty() || !presented.is_empty())
            && let Err(error) = self.repository.save_states(&saves, &presented).await
        {
            // The outputs are written; the next pass renders them again.
            tracing::warn!(%error, "could not record poster overlay renders");
            summary.failed += saves.len().max(presented.len());
            return (summary, outcomes);
        }
        self.any_countdown_copies.note_saved(&saves);
        for title_id in &retired_copies {
            self.remove_rendered_copies(title_id).await;
        }
        if !retired.is_empty() {
            summary.push.merge(self.restore_titles(&retired).await);
        }
        let titles = current
            .iter()
            .filter_map(|(title_id, push_key, rerendered, base)| {
                let inputs = page.inputs.get(title_id.as_str())?;
                Some(PushTitle {
                    inputs,
                    change_key: push_key,
                    rerendered: *rerendered,
                    template_svg: template_for(Some(inputs)),
                    countdown_svg: &countdowns.for_inputs(Some(inputs)).svg,
                    base: base.as_ref(),
                })
            })
            .collect::<Vec<_>>();
        summary.push.merge(self.push_page(&titles).await);
        // The episode overlays of the titles a countdown concerns, before
        // their badges: a library-wide pass leaves them to the master loop.
        if !track && let Some(files) = self.episode_masters.clone() {
            let context = super::EpisodeMasterContext::of(pass);
            if let Err(error) = self
                .render_episode_overlays(
                    &files,
                    title_ids,
                    &context,
                    page.dates.as_deref().map(Vec::as_slice),
                    Some(&file_work),
                )
                .await
            {
                tracing::warn!(%error, "could not draw the episode overlays of a page");
            }
        }
        summary.items.merge(
            self.item_badge_page(
                title_ids,
                &page.inputs,
                page.dates.as_deref().map(Vec::as_slice),
                pass,
            )
            .await,
        );
        (summary, outcomes)
    }

    pub(super) async fn read_page(
        &self,
        title_ids: &[String],
        pass: &OverlayPass,
    ) -> AppResult<PageInputs> {
        let mut inputs = self
            .repository
            .load_inputs_many(title_ids)
            .await?
            .into_iter()
            .map(|inputs| (inputs.title_id.clone(), inputs))
            .collect::<HashMap<_, _>>();
        let mut page_dates = None;
        if let Some(dates) = &pass.deletion_dates {
            // One read for the whole page, shared with its season and
            // episode badges. A title whose library has overlays off still
            // shows its countdown.
            let dated = inputs.keys().cloned().collect::<Vec<_>>();
            if !dated.is_empty() {
                let read = dates.page_deletion_dates(&dated).await?;
                page_dates = read.rows;
                let now = pass.now.unwrap_or_else(Utc::now);
                for (title_id, due_at) in read.titles {
                    if let Some(inputs) = inputs.get_mut(&title_id) {
                        inputs.countdown = Some(OverlayCountdown::until(due_at, now));
                    }
                }
            }
        }
        let states = self
            .repository
            .get_states(title_ids)
            .await?
            .into_iter()
            .map(|state| (state.title_id.clone(), state))
            .collect::<HashMap<_, _>>();
        // Only the templates this page draws with: a library that chooses
        // none draws the default poster template.
        let template_ids = inputs
            .values()
            .filter(|inputs| inputs.overlay_enabled)
            .map(|inputs| {
                inputs
                    .template_id
                    .clone()
                    .unwrap_or_else(|| super::DEFAULT_POSTER_TEMPLATE_ID.to_string())
            })
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let templates = if template_ids.is_empty() {
            HashMap::new()
        } else {
            self.repository.get_template_svgs(&template_ids).await?
        };
        Ok(PageInputs {
            inputs,
            states,
            templates,
            dates: page_dates,
        })
    }

    async fn render_one(
        &self,
        title_id: &str,
        inputs: Option<&PosterOverlayInputs>,
        prior: Option<PosterOverlayState>,
        template_svg: &str,
        countdown: &Countdown,
        page: PageRender<'_>,
    ) -> TitleWork {
        match self
            .render_title(
                title_id,
                inputs,
                prior.clone(),
                template_svg,
                countdown,
                page,
            )
            .await
        {
            Ok(work) => work,
            Err(error) => {
                let message = error.to_string();
                tracing::warn!(title_id, error = %message, "poster overlay render failed");
                // A row that already records this failure is not written
                // again, so a title failing the same way each pass writes once.
                let save = match prior {
                    Some(state) if state.last_error.as_deref() == Some(message.as_str()) => None,
                    prior => {
                        let mut state = prior.unwrap_or_else(|| PosterOverlayState {
                            title_id: title_id.to_string(),
                            ..PosterOverlayState::default()
                        });
                        state.last_error = Some(message.clone());
                        Some(state)
                    }
                };
                TitleWork {
                    save,
                    ..TitleWork::new(title_id, PosterOverlayOutcome::Failed(message))
                }
            }
        }
    }

    async fn render_title(
        &self,
        title_id: &str,
        inputs: Option<&PosterOverlayInputs>,
        prior: Option<PosterOverlayState>,
        template_svg: &str,
        countdown: &Countdown,
        page: PageRender<'_>,
    ) -> AppResult<TitleWork> {
        let engine = &self.engine;
        let Some(inputs) = inputs else {
            // The title is gone; its state row went with it by cascade. Only
            // its rendered outputs and master remain to clear.
            engine.remove_outputs(title_id).await?;
            engine.remove_master(title_id).await?;
            return Ok(TitleWork::new(title_id, PosterOverlayOutcome::Removed));
        };
        if inputs.facet_unreadable {
            // Nothing is known of what the title is: nothing is drawn or
            // pushed for it, and what it shows stays as it is.
            return Ok(TitleWork::new(title_id, PosterOverlayOutcome::Skipped));
        }
        let frozen = inputs
            .facet
            .as_ref()
            .is_some_and(|facet| page.excluded_facets.contains(facet));
        if !frozen {
            return self
                .draw_title(
                    title_id,
                    inputs,
                    prior,
                    template_svg,
                    countdown,
                    page.keep_push_base,
                )
                .await;
        }
        // A facet turned off for the instance shows no countdown and is
        // pushed nothing: every server it was pushed to gets the original
        // back. A countdown Scryer drew comes off once, as for a date that
        // went away: a countdown-only copy is retired, and an overlay that
        // shows one is drawn again without it. Anything else Scryer drew
        // stays as it is.
        let carries_countdown = prior.as_ref().is_some_and(|state| {
            state.countdown_only
                || (state.output_hash.is_some()
                    && state
                        .input_hash
                        .as_deref()
                        .and_then(change_key_countdown)
                        .is_some())
        });
        if !carries_countdown {
            return Ok(TitleWork {
                retired: true,
                ..TitleWork::new(title_id, PosterOverlayOutcome::Skipped)
            });
        }
        let undated = PosterOverlayInputs {
            countdown: None,
            ..inputs.clone()
        };
        let mut work = self
            .draw_title(title_id, &undated, prior, template_svg, countdown, false)
            .await?;
        work.push_key = None;
        work.push_base = None;
        work.retired = true;
        Ok(work)
    }

    /// Bring one title's copies up to date as its inputs say.
    async fn draw_title(
        &self,
        title_id: &str,
        inputs: &PosterOverlayInputs,
        prior: Option<PosterOverlayState>,
        template_svg: &str,
        countdown: &Countdown,
        keep_push_base: bool,
    ) -> AppResult<TitleWork> {
        let engine = &self.engine;
        // With overlays off a dated title is drawn with its countdown alone,
        // the copy Scryer serves as well as the pushed one. Once it has no
        // date it goes back to its stored poster: its copy is no longer
        // served and is removed, and nothing is pushed.
        let countdown_only = !inputs.overlay_enabled;
        if countdown_only && inputs.countdown.is_none() {
            return Ok(match prior.filter(|state| state.countdown_only) {
                Some(mut state) => {
                    state.countdown_only = false;
                    let retired_copy = state
                        .output_hash
                        .take()
                        .map(|output_hash| presented_version(&output_hash).to_string());
                    if retired_copy.is_some() {
                        state.input_hash = None;
                        state.template_version = None;
                        state.fields_json = None;
                        state.rendered_at = None;
                    }
                    TitleWork {
                        save: Some(state),
                        retired: true,
                        retired_copy,
                        ..TitleWork::new(title_id, PosterOverlayOutcome::Skipped)
                    }
                }
                None => TitleWork::new(title_id, PosterOverlayOutcome::Skipped),
            });
        }
        let (Some(source_url), Some(source_identity)) = (
            inputs.poster_source_url.as_deref(),
            inputs.source_identity(),
        ) else {
            return Ok(TitleWork::new(title_id, PosterOverlayOutcome::NoArtwork));
        };
        let mut state = prior.unwrap_or_else(|| PosterOverlayState {
            title_id: title_id.to_string(),
            ..PosterOverlayState::default()
        });
        let flag_changed = state.countdown_only != countdown_only;
        state.countdown_only = countdown_only;
        let version = template_version(template_svg);
        let fields = inputs.fields().for_template(template_svg);
        // Scryer's own copies are the pushed copy's twins: drawn from the same
        // values, the countdown included, and keyed alike, so a new day or a
        // date that comes or goes draws them again.
        let served_fields = fields.without_countdown();
        let same_source = state.source_identity.as_deref() == Some(source_identity.as_str());

        // The stored original is trusted while the upstream artwork is the
        // one it came from, so an unchanged title reads no file.
        if same_source && let Some(original_hash) = state.original_hash.clone() {
            let push_key = push_change_key(
                &input_hash(&original_hash, &version, &served_fields),
                inputs.countdown,
                &countdown.version,
            );
            if state.output_hash.is_some() && state.input_hash.as_deref() == Some(push_key.as_str())
            {
                let cleared = state.last_error.take().is_some();
                let save = (cleared || flag_changed).then_some(state);
                return Ok(TitleWork {
                    save,
                    push_key: Some(push_key),
                    ..TitleWork::new(title_id, PosterOverlayOutcome::Unchanged)
                });
            }
        }

        // A stored original is used only while it carries no marker.
        let stored = if same_source {
            engine
                .read_original(title_id)
                .await?
                .filter(|bytes| !engine.has_marker(bytes))
        } else {
            None
        };
        let original = match stored {
            Some(bytes) => bytes,
            None => {
                let fetched =
                    super::pass_memo::fetch_source(source_url, engine.fetch_source(source_url))
                        .await?;
                if engine.has_marker(&fetched) {
                    return Err(AppError::Validation(
                        "the upstream poster already carries a Scryer overlay marker and cannot be used as an original"
                            .into(),
                    ));
                }
                let stored = engine.store_original(title_id, fetched).await?;
                state.original_path = Some(stored.path);
                state.source_identity = Some(source_identity);
                stored.master
            }
        };
        let original_hash = source_digest(&original);
        state.original_hash = Some(original_hash.clone());
        let push_key = push_change_key(
            &input_hash(&original_hash, &version, &served_fields),
            inputs.countdown,
            &countdown.version,
        );
        if state.output_hash.is_some() && state.input_hash.as_deref() == Some(push_key.as_str()) {
            state.last_error = None;
            return Ok(TitleWork {
                save: Some(state),
                push_key: Some(push_key),
                ..TitleWork::new(title_id, PosterOverlayOutcome::Unchanged)
            });
        }

        let values = fields.template_values();
        // Stored for display only; never compared as text.
        let fields_json = scryer_codec::json::to_string(&values).ok();
        let mut rendered = engine
            .render(PosterOverlayRenderRequest {
                original,
                template_svg: template_svg.to_string(),
                countdown_svg: countdown.svg.clone(),
                values,
                keep_push_base,
            })
            .await?;
        engine
            .write_outputs(title_id, std::mem::take(&mut rendered.variants))
            .await?;

        state.input_hash = Some(push_key.clone());
        state.output_hash = Some(rendered.output_hash.clone());
        state.template_version = Some(version);
        state.fields_json = fields_json;
        state.rendered_at = Some(Utc::now());
        state.last_error = None;
        Ok(TitleWork {
            save: Some(state),
            presented: Some(presented_version(&rendered.output_hash).to_string()),
            push_key: Some(push_key),
            push_base: rendered.push_base,
            rerendered: true,
            ..TitleWork::new(
                title_id,
                PosterOverlayOutcome::Rendered {
                    output_hash: rendered.output_hash,
                },
            )
        })
    }

    /// Library-wide pass: every title in an enabled library is brought up to
    /// date, titles whose library was disabled get their original poster URL
    /// back, and media servers get their originals back where a poster
    /// should no longer be an overlay. Titles of the pass's excluded facets
    /// get their originals back on media servers and lose a countdown
    /// Scryer drew; their own overlays stay as they are.
    pub async fn reconcile_in(&self, pass: &OverlayPass) -> AppResult<PosterOverlayPassSummary> {
        in_pass(self.reconcile_pass(pass)).await
    }

    async fn reconcile_pass(&self, pass: &OverlayPass) -> AppResult<PosterOverlayPassSummary> {
        let excluded_facets = pass.excluded_facets.as_slice();
        let repository = &self.repository;
        // A request made from here on asks for another pass after this one.
        self.update_pass(|pass| pass.queued = false);
        let total = usize::try_from(repository.status_counts().await?.enabled_titles).unwrap_or(0);
        let _running = RunningPass::start(self, total);
        let mut summary = PosterOverlayPassSummary::default();
        let mut after: Option<String> = None;
        // Titles added while the pass runs, such as by a library scan, raise
        // the total so progress never shows finished while pages remain.
        let mut listed = 0usize;
        loop {
            let page = repository
                .list_enabled_title_ids(after.as_deref(), OVERLAY_PASS_PAGE, excluded_facets)
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            listed += page.len();
            if listed > total {
                self.update_pass(|progress| progress.total = progress.total.max(listed));
            }
            summary.merge(self.process_page(&page, pass, true).await.0);
            after = Some(last);
        }
        summary.merge(self.process_without_overlays(None, pass).await?);
        summary.merge(self.release_frozen_titles(pass).await?);

        let mut after: Option<String> = None;
        loop {
            let page = repository
                .list_titles_to_unpresent(after.as_deref(), OVERLAY_PASS_PAGE)
                .await?;
            let Some((last, _)) = page.last().cloned() else {
                break;
            };
            let titles = page
                .into_iter()
                .map(|(title_id, output_hash)| {
                    let version = presented_version(&output_hash).to_string();
                    (title_id, version)
                })
                .collect::<Vec<_>>();
            repository
                .restore_presented_poster_versions(&titles)
                .await?;
            after = Some(last);
        }

        // Masters are fetched by their own loop, so the network never holds
        // up poster work. Missing masters are asked for by the events that
        // give an episode its file, by a library's episode switch turning
        // on and by a rebuild; a pass only retries failures that are due,
        // through their index.
        self.request_episode_masters(super::EpisodeMasterScope::DueRetries);
        // Episode overlays are checked against their masters, fields and
        // template, and drawn again where any changed, by the same loop.
        self.request_episode_masters(super::EpisodeMasterScope::Renders);
        // Master files left without a master (an episode, title or library
        // deleted, a removal that failed), and the masters of episodes left
        // with no file linked whose cleanup was dropped, go in one sweep of
        // every title directory, after that request's fetches have saved
        // their rows.
        self.request_episode_master_cleanup(super::EpisodeMasterCleanup::Sweep);

        summary
            .push
            .merge(self.restore_inactive_posters(excluded_facets).await);
        summary
            .items
            .merge(self.restore_item_badges(pass, None).await);

        if summary.rendered + summary.failed > 0 {
            tracing::info!(
                rendered = summary.rendered,
                unchanged = summary.unchanged,
                failed = summary.failed,
                "poster overlay reconcile finished"
            );
        }
        let push = summary.push;
        if !push.is_quiet() {
            tracing::info!(
                pushed = push.pushed,
                restored = push.restored,
                changed_on_server = push.changed_on_server,
                deferred_for_maintenance = push.deferred,
                failed = push.failed,
                "poster overlay push finished"
            );
        }
        let items = summary.items;
        if !items.is_quiet() {
            tracing::info!(
                badged = items.badged,
                restored = items.restored,
                changed_on_server = items.changed,
                unsupported = items.unsupported,
                deferred_for_maintenance = items.deferred,
                failed = items.failed,
                "season and episode badges finished"
            );
        }
        if summary.no_artwork > 0 {
            tracing::warn!(
                titles = summary.no_artwork,
                "poster overlays skipped titles with no poster artwork to draw on"
            );
        }
        Ok(summary)
    }

    /// The template `template_id`, refused when it does not exist or is
    /// not of `shape`.
    pub(crate) async fn template_of_shape(
        &self,
        template_id: &str,
        shape: OverlayTemplateShape,
    ) -> AppResult<PosterOverlayTemplate> {
        let template = self
            .repository
            .get_template(template_id)
            .await?
            .ok_or_else(|| template_not_found(template_id))?;
        if template.shape != shape {
            return Err(shape_mismatch(&template, shape));
        }
        Ok(template)
    }

    /// The SVG `shape`'s default template ships with: `None` for episodes
    /// where no episode overlay is drawn.
    pub(crate) fn shipped_template(&self, shape: OverlayTemplateShape) -> Option<&'static str> {
        match shape {
            OverlayTemplateShape::Poster => Some(self.engine.shipped_poster_template()),
            OverlayTemplateShape::Episode => self
                .episode_masters
                .as_ref()
                .and_then(|files| files.overlay_template()),
        }
    }

    /// Store each default template as it ships when it is missing: once,
    /// when the overlay worker starts. One read of both; nothing is written
    /// when they exist. Returns how many were stored.
    pub async fn ensure_default_templates(&self) -> AppResult<usize> {
        let ids = OverlayTemplateShape::ALL.map(|shape| shape.default_template_id().to_string());
        let stored = self.repository.get_template_drawings(&ids).await?;
        let now = Utc::now();
        let mut written = 0;
        for shape in OverlayTemplateShape::ALL {
            let id = shape.default_template_id();
            if stored.contains_key(id) {
                continue;
            }
            let Some(shipped) = self.shipped_template(shape) else {
                continue;
            };
            self.repository
                .save_template(&PosterOverlayTemplate {
                    id: id.to_string(),
                    name: shape.default_template_name().to_string(),
                    svg: shipped.to_string(),
                    content_hash: template_digest(shipped),
                    shape,
                    countdown_style: super::DEFAULT_COUNTDOWN_STYLE,
                    created_at: now,
                    updated_at: now,
                })
                .await?;
            written += 1;
        }
        Ok(written)
    }

    /// An episode template drawn for the editor. On a ready episode master
    /// from the library when one exists, the template comes back alone on
    /// a transparent layer, with the master fitted to the preview for the
    /// browser to show under it, unless the browser already shows that
    /// episode's still. Otherwise it is drawn on a neutral landscape
    /// placeholder. Nothing is written.
    pub(crate) async fn preview_episode_template(
        &self,
        svg: &str,
        fields: OverlayFields,
        choice: &PosterOverlayPreviewChoice,
    ) -> AppResult<PosterOverlayPreview> {
        let facet = choice
            .facet
            .as_deref()
            .map(str::trim)
            .filter(|facet| !facet.is_empty());
        if let Some(facet) = facet
            && !crate::facet_definition_by_id(facet).is_some_and(|facet| facet.has_episodes)
        {
            return Err(AppError::validation_refused(
                reasons::OverlayReason::PreviewFacetUnknown,
                format!("an episode preview facet must be series or anime, not \"{facet}\""),
            ));
        }
        let values = fields.template_values();
        let countdown_svg = self
            .countdown_of_style(OverlayTemplateShape::Episode, choice.countdown_style)
            .await?;
        let mut chosen = None;
        if let Some(files) = self.episode_masters.as_ref() {
            for candidate in self
                .repository
                .preview_episode_masters(
                    facet,
                    choice.title_id.as_deref(),
                    PREVIEW_BACKGROUND_CANDIDATES,
                )
                .await?
            {
                if let Some(master) = files
                    .read_master(
                        &candidate.title_id,
                        &candidate.episode_id,
                        super::EpisodeMasterVariant::Master,
                    )
                    .await?
                {
                    chosen = Some((candidate, master));
                    break;
                }
            }
        }
        let Some((episode, master)) = chosen else {
            let image = self
                .engine
                .render_preview(PosterOverlayPreviewRequest {
                    background: None,
                    layer_only: false,
                    template_svg: svg.to_string(),
                    countdown_svg,
                    values,
                    shape: OverlayTemplateShape::Episode,
                })
                .await?;
            return Ok(PosterOverlayPreview {
                image,
                poster: None,
                still: None,
            });
        };
        let still_shown =
            choice.still_shown && choice.title_id.as_deref() == Some(episode.episode_id.as_str());
        let still = match still_shown {
            true => None,
            false => Some(self.engine.render_preview_still(master).await?),
        };
        let image = self
            .engine
            .render_preview(PosterOverlayPreviewRequest {
                background: None,
                layer_only: true,
                template_svg: svg.to_string(),
                countdown_svg,
                values,
                shape: OverlayTemplateShape::Episode,
            })
            .await?;
        Ok(PosterOverlayPreview {
            image,
            poster: Some(PosterOverlayPreviewPoster {
                title_id: episode.episode_id,
                name: episode.name,
                poster_url: None,
            }),
            still,
        })
    }

    /// Disable poster and episode overlays in every library and point every
    /// poster back at its plain image. Turning a library off marks its
    /// titles' masters and rendered copies, and its episode masters with
    /// their copies, which housekeeping removes later; turning it back on
    /// first keeps and reuses them. Returns how
    /// many titles had an overlay to revert.
    pub async fn revert_all(&self) -> AppResult<usize> {
        let repository = &self.repository;
        // Disable first so a concurrent pass cannot render behind the revert.
        for library in repository.list_library_configs().await? {
            if library.enabled || library.episodes_enabled {
                repository
                    .set_library_config(&PosterOverlayLibraryUpdate {
                        library_id: &library.library_id,
                        enabled: false,
                        episodes_enabled: false,
                        template_id: library.template_id.as_deref(),
                        episode_template_id: None,
                    })
                    .await?;
            }
        }
        self.refresh_enabled_flag().await?;
        let mut reverted = 0;
        let mut after: Option<String> = None;
        loop {
            let page = repository
                .list_states(after.as_deref(), OVERLAY_PASS_PAGE)
                .await?;
            let Some(last) = page.last().map(|state| state.title_id.clone()) else {
                break;
            };
            // A countdown copy of a library already off stays: it is what
            // its media servers are shown.
            let presented = page
                .iter()
                .filter(|state| !serves_countdown_alone(state))
                .filter_map(|state| {
                    let output_hash = state.output_hash.as_deref()?;
                    Some((
                        state.title_id.clone(),
                        presented_version(output_hash).to_string(),
                    ))
                })
                .collect::<Vec<_>>();
            repository
                .restore_presented_poster_versions(&presented)
                .await?;
            reverted += page
                .iter()
                .filter(|state| {
                    !serves_countdown_alone(state)
                        && (!state.countdown_only || state.output_hash.is_some())
                })
                .count();
            after = Some(last);
        }
        if reverted > 0 {
            tracing::info!(reverted, "reverted poster overlays to originals");
        }
        Ok(reverted)
    }

    /// Housekeeping: remove the masters and rendered copies of titles
    /// marked when their library's overlays were turned off, once nothing
    /// needs them. Each page's rows are deleted in one transaction, and only
    /// then are the files of exactly the titles it returned removed. A file
    /// that cannot be removed stays and is logged. Returns how many titles
    /// were purged. With nothing marked it reads one empty page and writes
    /// nothing.
    pub async fn purge_marked_posters(&self) -> AppResult<usize> {
        let mut purged = 0;
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_purgeable_title_ids(after.as_deref(), OVERLAY_PASS_PAGE)
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            let purge = self.purge_gate.purge().await;
            let removed = self.repository.purge_marked_states(&page).await?;
            for title_id in &removed {
                self.remove_purged_files(&purge, title_id, true).await;
            }
            purged += removed.len();
            after = Some(last);
        }
        purged += self.clear_marked_countdown_copies().await?;
        if purged > 0 {
            tracing::info!(purged, "removed poster overlay files no longer in use");
        }
        Ok(purged)
    }

    /// Housekeeping: a marked countdown title keeps its row and master,
    /// since its countdown is drawn from the master, but the overlay copies
    /// drawn before its library was turned off are no longer served. Each
    /// page's overlay fields are cleared in one transaction, and only then
    /// are the copies of exactly the titles it returned removed. Returns how
    /// many titles were cleared.
    async fn clear_marked_countdown_copies(&self) -> AppResult<usize> {
        let mut cleared = 0;
        let mut after: Option<String> = None;
        loop {
            let page = self
                .repository
                .list_marked_countdown_overlays(after.as_deref(), OVERLAY_PASS_PAGE)
                .await?;
            let Some(last) = page.last().cloned() else {
                break;
            };
            let purge = self.purge_gate.purge().await;
            let done = self
                .repository
                .clear_marked_countdown_overlays(&page)
                .await?;
            for title_id in &done {
                self.remove_purged_files(&purge, title_id, false).await;
            }
            cleared += done.len();
            after = Some(last);
        }
        Ok(cleared)
    }

    /// Remove the files of a title whose rows a purge just removed; only
    /// callable under that purge's hold.
    async fn remove_purged_files(
        &self,
        _purge: &PurgeGuard<'_>,
        title_id: &str,
        with_master: bool,
    ) {
        self.remove_rendered_copies(title_id).await;
        if with_master && let Err(error) = self.engine.remove_master(title_id).await {
            tracing::warn!(%error, title_id, "could not remove a poster master");
        }
    }

    /// The countdown copies of titles in libraries with overlays off whose
    /// date went away: their poster URLs go back to the plain poster in one
    /// write, and only then are their rows queued in `saves`. Returns the
    /// titles whose copies may go once those rows are saved. When the URLs
    /// cannot be put back, the rows, the copies and the server's copy stay
    /// as they are (the titles leave `retired`), and the next pass tries
    /// again.
    async fn unpresent_retired_copies(
        &self,
        retired_copies: Vec<(String, String, PosterOverlayState)>,
        saves: &mut Vec<PosterOverlayState>,
        retired: &mut Vec<String>,
    ) -> Vec<String> {
        if retired_copies.is_empty() {
            return Vec::new();
        }
        let versions = retired_copies
            .iter()
            .map(|(title_id, version, _)| (title_id.clone(), version.clone()))
            .collect::<Vec<_>>();
        if let Err(error) = self
            .repository
            .restore_presented_poster_versions(&versions)
            .await
        {
            tracing::warn!(%error, "could not put plain posters back after a countdown");
            let kept = versions
                .iter()
                .map(|(title_id, _)| title_id.as_str())
                .collect::<HashSet<_>>();
            retired.retain(|title_id| !kept.contains(title_id.as_str()));
            return Vec::new();
        }
        retired_copies
            .into_iter()
            .map(|(title_id, _, state)| {
                saves.push(state);
                title_id
            })
            .collect()
    }

    /// Remove the copies drawn for Scryer of `title_id`: only the names the
    /// engine builds in its own output folder.
    async fn remove_rendered_copies(&self, title_id: &str) {
        if let Err(error) = self.engine.remove_outputs(title_id).await {
            tracing::warn!(%error, title_id, "could not remove rendered poster copies");
        }
    }
}

/// What one page reads before its titles are processed.
/// What every title of one page is rendered with.
#[derive(Clone, Copy)]
struct PageRender<'a> {
    /// The facets turned off for the instance.
    excluded_facets: &'a [MediaFacet],
    /// Whether a poster drawn again is kept, fitted, for the push that
    /// follows.
    keep_push_base: bool,
}

pub(super) struct PageInputs {
    pub(super) inputs: HashMap<String, PosterOverlayInputs>,
    pub(super) states: HashMap<String, PosterOverlayState>,
    /// Stored templates by id, read only when a library uses one.
    templates: HashMap<String, String>,
    /// Every dated subject of the page's titles, when the dates source
    /// gives them.
    dates: Option<Arc<Vec<crate::ports::LifecyclePosterDeletionDateRow>>>,
}

impl PageInputs {
    /// The template a title is drawn with: its library's, or the default
    /// poster template, as `shipped` until it is stored. A title whose
    /// library has overlays off is pushed with `countdown` alone.
    pub(super) fn template_for<'a>(
        &'a self,
        inputs: Option<&PosterOverlayInputs>,
        shipped: &'a str,
        countdown: &'a str,
    ) -> &'a str {
        match inputs {
            Some(inputs) if !inputs.overlay_enabled => countdown,
            _ => inputs
                .and_then(|inputs| inputs.template_id.as_deref())
                .and_then(|id| self.templates.get(id))
                .or_else(|| self.templates.get(super::DEFAULT_POSTER_TEMPLATE_ID))
                .map_or(shipped, String::as_str),
        }
    }
}

/// What processing one title produced.
struct TitleWork {
    title_id: String,
    outcome: PosterOverlayOutcome,
    /// The state to write, when it changed.
    save: Option<PosterOverlayState>,
    /// The overlay version the title's poster URL now carries.
    presented: Option<String>,
    /// The change key of the poster to push, when the title has one.
    push_key: Option<String>,
    /// The overlay just drawn for Scryer, fitted for pushing, when the
    /// pushed copy can be made from it.
    push_base: Option<PushPixels>,
    rerendered: bool,
    /// The title's countdown came off in a library with overlays off.
    retired: bool,
    /// The presented version of the countdown copy a retired title was
    /// served: its poster URL goes back to the plain poster, then the copy
    /// is removed.
    retired_copy: Option<String>,
}

impl TitleWork {
    fn new(title_id: &str, outcome: PosterOverlayOutcome) -> Self {
        Self {
            title_id: title_id.to_string(),
            outcome,
            save: None,
            presented: None,
            push_key: None,
            push_base: None,
            rerendered: false,
            retired: false,
            retired_copy: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PosterOverlayOutcome {
    Rendered {
        output_hash: String,
    },
    Unchanged,
    /// The title's library does not have overlays enabled, or its facet is
    /// turned off or cannot be read.
    Skipped,
    /// The title has no poster artwork to draw on yet.
    NoArtwork,
    /// The title no longer exists; its outputs were removed.
    Removed,
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct PosterOverlayImage {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
    pub etag: String,
}

/// What the image route serves for a poster.
#[derive(Clone, Debug)]
pub enum PosterOverlayImageRead<A> {
    /// No overlay: serve the stored or proxied original.
    Original,
    /// The caller answered from the current overlay's ETag.
    Answered(A),
    /// The overlaid poster.
    Image(PosterOverlayImage),
}

#[derive(Clone, Debug)]
pub struct PosterOverlayOverview {
    pub settings: PosterOverlaySettings,
    pub libraries: Vec<PosterOverlayLibraryConfig>,
    pub templates: Vec<PosterOverlayTemplate>,
    pub counts: PosterOverlayStatusCounts,
    /// Every built-in countdown style with its SVG, the default first.
    pub countdown_styles: Vec<(PosterCountdownStyle, &'static str)>,
    pub pass: PosterOverlayPassProgress,
}

/// Which parts of the overview a request reads. Every part by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PosterOverlayOverviewParts {
    pub settings: bool,
    pub libraries: bool,
    pub templates: OverviewTemplates,
    pub counts: bool,
}

impl Default for PosterOverlayOverviewParts {
    fn default() -> Self {
        Self {
            settings: true,
            libraries: true,
            templates: OverviewTemplates::WithSvg,
            counts: true,
        }
    }
}

/// How much of each template the overview reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverviewTemplates {
    None,
    /// Everything but the SVG, which is left empty.
    Summaries,
    WithSvg,
}

/// A media-server connection as the poster push settings show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterPushTarget {
    pub connection_id: String,
    pub display_name: String,
    pub provider: MediaServerProvider,
    /// A Jellyfin connection detected as Silo, pushed to through Silo's API.
    pub silo: bool,
    /// The connection's push switch.
    pub enabled: bool,
    /// Scryer can push to it now: the connection is on and holds a
    /// credential, and a Plex connection has a server selected.
    pub available: bool,
    pub counts: PosterPushConnectionCounts,
    /// Season and episode badge totals, one entry per kind with records.
    pub items: Vec<ItemBadgeCounts>,
}

/// A saved template drawn small for the template lists.
#[derive(Debug)]
pub struct PosterOverlayTemplateThumbnail {
    pub template_id: String,
    /// The template's content hash when it was drawn.
    pub content_hash: String,
    /// A lossy WebP, or why this template could not be drawn.
    pub image: AppResult<Vec<u8>>,
}

/// A template rendered for the editor.
#[derive(Clone, Debug)]
pub struct PosterOverlayPreview {
    /// A JPEG of the template drawn on a poster, or, when the poster carries
    /// a `poster_url`, a transparent PNG of the template alone.
    pub image: Vec<u8>,
    /// The library title drawn on, or for an episode template the episode;
    /// `None` for the neutral placeholder.
    pub poster: Option<PosterOverlayPreviewPoster>,
    /// For an episode template drawn as a layer: the episode's still fitted
    /// to the preview, a lossy WebP to show under `image`. `None` when the
    /// browser already shows it, or `image` is the whole preview.
    pub still: Option<Vec<u8>>,
}

/// Which library poster a preview is drawn on.
#[derive(Clone, Debug, Default)]
pub struct PosterOverlayPreviewChoice {
    /// `movie`, `series` or `anime`; any title when absent.
    pub facet: Option<String>,
    /// Keep drawing on this title, so the poster does not change between
    /// edits. A random one from `facet` is used when absent or unusable.
    /// For an episode template, the episode.
    pub title_id: Option<String>,
    /// Portrait poster or landscape episode preview.
    pub shape: OverlayTemplateShape,
    /// The countdown the draft template draws; when absent, the default
    /// template's of its shape.
    pub countdown_style: Option<PosterCountdownStyle>,
    /// The browser already shows the still of the episode in `title_id`
    /// from an earlier preview, so only the template layer is sent.
    pub still_shown: bool,
}

/// The title whose poster an image-proxy source stands for, if any. Only
/// title posters carry overlays: movie entities, requests, people and
/// backgrounds are proxied unchanged.
pub fn overlay_title_for_proxy_source(source: &ImageProxySourceRecord) -> Option<&str> {
    (source.owner_type == Some(ImageProxyOwnerType::Title)
        && source.image_kind == ImageProxyKind::Poster)
        .then_some(source.owner_id.as_deref())
        .flatten()
        .filter(|title_id| !title_id.is_empty())
}

/// The episode whose still an image-proxy source stands for, if any. Only
/// episode stills are served from episode masters.
pub fn master_episode_for_proxy_source(source: &ImageProxySourceRecord) -> Option<&str> {
    (source.owner_type == Some(ImageProxyOwnerType::Episode)
        && source.image_kind == ImageProxyKind::EpisodeStill)
        .then_some(source.owner_id.as_deref())
        .flatten()
        .filter(|episode_id| !episode_id.is_empty())
}

/// Whether a library of this facet can switch episode overlays on: only
/// facets with episodes can.
pub fn episode_overlays_offered(facet: &MediaFacet) -> bool {
    crate::facet_definition(facet).has_episodes
}

/// The refusal for a template chosen where a template of `wanted` shape
/// belongs, or saved as a shape it does not have.
fn shape_mismatch(template: &PosterOverlayTemplate, wanted: OverlayTemplateShape) -> AppError {
    AppError::validation_refused(
        reasons::OverlayReason::TemplateShapeMismatch,
        format!(
            "overlay template {} is a {} template, not a {} template",
            template.name,
            template.shape.as_str(),
            wanted.as_str()
        ),
    )
}

/// A library-wide pass as the settings page shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PosterOverlayPassProgress {
    /// A pass was requested and has not started yet.
    pub queued: bool,
    pub running: bool,
    /// Titles the running pass covers.
    pub total: usize,
    /// Of those, titles checked so far.
    pub processed: usize,
    /// Of those, titles re-rendered so far.
    pub rendered: usize,
    pub failed: usize,
}

/// Marks a pass as running for as long as it lives, so a pass that ends
/// early on an error is not reported as still running.
struct RunningPass<'a>(&'a AppPosterOverlayServices);

impl<'a> RunningPass<'a> {
    fn start(services: &'a AppPosterOverlayServices, total: usize) -> Self {
        services.update_pass(|pass| {
            *pass = PosterOverlayPassProgress {
                queued: pass.queued,
                running: true,
                total,
                ..PosterOverlayPassProgress::default()
            };
        });
        Self(services)
    }
}

impl Drop for RunningPass<'_> {
    fn drop(&mut self) {
        self.0.update_pass(|pass| pass.running = false);
    }
}

/// Titles checked for a stored original to use as the preview background.
const PREVIEW_BACKGROUND_CANDIDATES: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PosterOverlayPassSummary {
    pub rendered: usize,
    pub unchanged: usize,
    pub skipped: usize,
    pub no_artwork: usize,
    pub failed: usize,
    /// What the pass did on media servers.
    pub push: PosterPushCounts,
    /// What the pass did to season and episode badges.
    pub items: ItemBadgePassCounts,
}

impl PosterOverlayPassSummary {
    pub(crate) fn merge(&mut self, other: Self) {
        self.rendered += other.rendered;
        self.unchanged += other.unchanged;
        self.skipped += other.skipped;
        self.no_artwork += other.no_artwork;
        self.failed += other.failed;
        self.push.merge(other.push);
        self.items.merge(other.items);
    }

    fn record(&mut self, outcome: &PosterOverlayOutcome) {
        match outcome {
            PosterOverlayOutcome::Rendered { .. } => self.rendered += 1,
            PosterOverlayOutcome::Unchanged => self.unchanged += 1,
            PosterOverlayOutcome::Skipped | PosterOverlayOutcome::Removed => self.skipped += 1,
            PosterOverlayOutcome::NoArtwork => self.no_artwork += 1,
            PosterOverlayOutcome::Failed(_) => self.failed += 1,
        }
    }
}

impl AppUseCase {
    pub(crate) fn poster_overlays(&self) -> Option<&AppPosterOverlayServices> {
        self.services.poster_overlays.as_ref()
    }

    pub(super) fn require_poster_overlays(&self) -> AppResult<&AppPosterOverlayServices> {
        self.poster_overlays().ok_or_else(|| {
            AppError::validation_refused(
                reasons::OverlayReason::Unavailable,
                "overlays are not available",
            )
        })
    }

    /// Facets turned off for the instance, whose titles overlay passes leave
    /// alone. Read once per pass.
    pub(crate) async fn overlay_excluded_facets(&self) -> AppResult<Vec<MediaFacet>> {
        Ok(self.disabled_facets().await?.to_vec())
    }

    // ── Queries and mutations ──────────────────────────────────────────────

    /// The overview, reading only the `parts` asked for; a part left out
    /// keeps its default value.
    pub async fn poster_overlay_overview(
        &self,
        actor: &User,
        parts: PosterOverlayOverviewParts,
    ) -> AppResult<PosterOverlayOverview> {
        self.require_library_settings_read_permission(actor).await?;
        let overlays = self.require_poster_overlays()?;
        let repository = &overlays.repository;
        Ok(PosterOverlayOverview {
            settings: match parts.settings {
                true => repository.get_settings().await?,
                false => PosterOverlaySettings::default(),
            },
            libraries: match parts.libraries {
                true => repository.list_library_configs().await?,
                false => Vec::new(),
            },
            templates: match parts.templates {
                OverviewTemplates::None => Vec::new(),
                OverviewTemplates::Summaries => repository.list_template_summaries().await?,
                OverviewTemplates::WithSvg => repository.list_templates().await?,
            },
            counts: match parts.counts {
                true => repository.status_counts().await?,
                false => PosterOverlayStatusCounts::default(),
            },
            countdown_styles: PosterCountdownStyle::ALL
                .into_iter()
                .map(|style| (style, overlays.engine.countdown_style_template(style)))
                .collect(),
            pass: overlays.pass_progress(),
        })
    }

    /// One template with its SVG, for the editor. `None` when it does not
    /// exist.
    pub async fn poster_overlay_template(
        &self,
        actor: &User,
        template_id: &str,
    ) -> AppResult<Option<PosterOverlayTemplate>> {
        self.require_library_settings_read_permission(actor).await?;
        self.require_poster_overlays()?
            .repository
            .get_template(template_id)
            .await
    }

    /// The SVG `shape`'s default template ships with, which starting it
    /// again restores, with [`super::DEFAULT_COUNTDOWN_STYLE`]. Reads no
    /// database. `None` for episodes where no episode overlay is drawn.
    pub async fn poster_overlay_shipped_template(
        &self,
        actor: &User,
        shape: OverlayTemplateShape,
    ) -> AppResult<Option<&'static str>> {
        self.require_library_settings_read_permission(actor).await?;
        Ok(self.require_poster_overlays()?.shipped_template(shape))
    }

    /// The library-wide pass in progress or queued. Reads no database, so
    /// the settings page can poll it during a rebuild.
    pub async fn poster_overlay_pass(&self, actor: &User) -> AppResult<PosterOverlayPassProgress> {
        self.require_library_settings_read_permission(actor).await?;
        Ok(self.require_poster_overlays()?.pass_progress())
    }

    /// Every media-server connection with its poster push switch and totals.
    pub async fn poster_push_targets(&self, actor: &User) -> AppResult<Vec<PosterPushTarget>> {
        self.require_library_settings_read_permission(actor).await?;
        let overlays = self.require_poster_overlays()?;
        let Some(media_servers) = overlays.media_servers.as_ref() else {
            return Ok(Vec::new());
        };
        let switches = overlays
            .repository
            .list_push_connections()
            .await?
            .into_iter()
            .map(|switch| (switch.connection_id, switch.enabled))
            .collect::<HashMap<_, _>>();
        let mut counts = overlays
            .repository
            .push_counts()
            .await?
            .into_iter()
            .map(|counts| (counts.connection_id.clone(), counts))
            .collect::<HashMap<_, _>>();
        let mut items: HashMap<String, Vec<ItemBadgeCounts>> = HashMap::new();
        for row in overlays.repository.item_badge_counts().await? {
            items
                .entry(row.connection_id.clone())
                .or_default()
                .push(row);
        }
        Ok(media_servers
            .list(None)
            .await?
            .into_iter()
            .map(|connection| PosterPushTarget {
                enabled: switches.get(&connection.id).copied().unwrap_or(false),
                available: overlays.can_push_to(&connection),
                silo: connection.is_silo(),
                counts: counts.remove(&connection.id).unwrap_or_else(|| {
                    PosterPushConnectionCounts {
                        connection_id: connection.id.clone(),
                        ..PosterPushConnectionCounts::default()
                    }
                }),
                items: items.remove(&connection.id).unwrap_or_default(),
                connection_id: connection.id,
                display_name: connection.display_name,
                provider: connection.provider,
            })
            .collect())
    }

    /// Turn poster push on or off for one media-server connection. Turning
    /// it on uploads every overlay; turning it off puts the originals back.
    /// Either way a pass does the work.
    pub async fn set_poster_push_connection(
        &self,
        actor: &User,
        connection_id: &str,
        enabled: bool,
    ) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let overlays = self.require_poster_overlays()?;
        let connection = match overlays.media_servers.as_ref() {
            Some(media_servers) => media_servers.get_by_id(connection_id).await?,
            None => None,
        }
        .ok_or_else(|| AppError::NotFoundReason {
            message: format!("media server connection {connection_id}"),
            reason: reasons::OverlayReason::PushConnectionNotFound.code(),
        })?;
        let supported = match connection.provider {
            MediaServerProvider::Plex => overlays.plex.is_some(),
            MediaServerProvider::Jellyfin | MediaServerProvider::Emby => {
                overlays.jellyfin.is_some()
            }
        };
        if !supported {
            return Err(AppError::validation_refused(
                reasons::OverlayReason::PushProviderUnsupported,
                format!(
                    "posters cannot be pushed to {} here",
                    connection.display_name
                ),
            ));
        }
        overlays
            .repository
            .set_push_connection(&connection.id, enabled)
            .await?;
        overlays.forget_push_targets();
        overlays.request_pass();
        Ok(())
    }

    /// Set a library's poster switch and template, and its episode switch
    /// when `episodes_enabled` is given (`None` keeps it). Episode overlays
    /// are offered only for series and anime libraries, and cannot be
    /// switched on while the instance has the library's facet turned off.
    /// Switching either off marks the library's posters or episode masters,
    /// with their copies, for removal at the next housekeeping run;
    /// switching it back on first clears the mark and reuses them.
    pub async fn set_poster_overlay_library(
        &self,
        actor: &User,
        library_id: &str,
        enabled: bool,
        episodes_enabled: Option<bool>,
        template_id: Option<&str>,
        episode_template_id: Option<Option<&str>>,
    ) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let overlays = self.require_poster_overlays()?;
        let libraries = overlays.repository.list_library_configs().await?;
        let Some(library) = libraries
            .iter()
            .find(|library| library.library_id == library_id)
        else {
            return Err(AppError::NotFoundReason {
                message: format!("library {library_id}"),
                reason: reasons::OverlayReason::LibraryNotFound.code(),
            });
        };
        // A facet turned off for the instance is frozen: its overlays can be
        // switched off, but not on.
        if enabled && !library.enabled {
            // Nothing is done for a library whose facet cannot be read.
            let Ok(facet) = &library.facet else {
                return Err(AppError::NotFoundReason {
                    message: format!("library {library_id}"),
                    reason: reasons::OverlayReason::LibraryNotFound.code(),
                });
            };
            self.ensure_facet_enabled(facet, "poster overlays").await?;
        }
        let episodes_enabled = episodes_enabled.unwrap_or(library.episodes_enabled);
        if episodes_enabled && !library.episodes_enabled {
            let facet = library
                .facet
                .as_ref()
                .ok()
                .filter(|facet| episode_overlays_offered(facet))
                .ok_or_else(|| {
                    AppError::validation_refused(
                        reasons::OverlayReason::EpisodeOverlaysFacetUnsupported,
                        format!(
                            "episode overlays are offered only for series and anime libraries, not {}",
                            library.library_name
                        ),
                    )
                })?;
            self.ensure_facet_enabled(facet, "episode overlays").await?;
        }
        // A default template is chosen by choosing none, so a library row
        // never names one.
        let template_id = template_id.filter(|id| *id != super::DEFAULT_POSTER_TEMPLATE_ID);
        if let Some(template_id) = template_id {
            overlays
                .template_of_shape(template_id, OverlayTemplateShape::Poster)
                .await?;
        }
        let episode_template_id = episode_template_id
            .map(|chosen| chosen.filter(|id| *id != super::DEFAULT_EPISODE_TEMPLATE_ID))
            .filter(|chosen| *chosen != library.episode_template_id.as_deref());
        if let Some(Some(chosen)) = episode_template_id {
            if !library.facet.as_ref().is_ok_and(episode_overlays_offered) {
                return Err(AppError::validation_refused(
                    reasons::OverlayReason::EpisodeOverlaysFacetUnsupported,
                    format!(
                        "episode templates are offered only for series and anime libraries, not {}",
                        library.library_name
                    ),
                ));
            }
            overlays
                .template_of_shape(chosen, OverlayTemplateShape::Episode)
                .await?;
        }
        let episodes_switched_on = episodes_enabled && !library.episodes_enabled;
        overlays
            .repository
            .set_library_config(&PosterOverlayLibraryUpdate {
                library_id,
                enabled,
                episodes_enabled,
                template_id,
                episode_template_id,
            })
            .await?;
        overlays.refresh_enabled_flag().await?;
        overlays.request_pass();
        if episodes_switched_on {
            overlays.request_episode_masters(super::EpisodeMasterScope::Library(library_id));
        } else if episode_template_id.is_some() && episodes_enabled {
            // The library's episode overlays are drawn again with the
            // template chosen.
            overlays.request_episode_masters(super::EpisodeMasterScope::Renders);
        }
        Ok(())
    }

    /// Update the reconcile interval and whether posters show lifecycle
    /// deletion dates (`None` keeps it). Turning dates on or off announces
    /// it once, so badges appear or come off without waiting for a pass.
    pub async fn update_poster_overlay_settings(
        &self,
        actor: &User,
        reconcile_interval_seconds: u64,
        show_deletion_dates: Option<bool>,
    ) -> AppResult<PosterOverlaySettings> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let overlays = self.require_poster_overlays()?;
        if reconcile_interval_seconds < MIN_OVERLAY_RECONCILE_INTERVAL_SECONDS {
            return Err(AppError::validation_refused(
                reasons::OverlayReason::ReconcileIntervalTooShort,
                format!(
                    "overlay reconcile interval must be at least {MIN_OVERLAY_RECONCILE_INTERVAL_SECONDS} seconds"
                ),
            ));
        }
        let before = overlays.repository.get_settings().await?;
        let shown_before = before.show_deletion_dates;
        let settings = PosterOverlaySettings {
            reconcile_interval_seconds,
            show_deletion_dates: show_deletion_dates.unwrap_or(shown_before),
        };
        overlays.repository.save_settings(&settings).await?;
        if settings.show_deletion_dates != shown_before {
            self.announce_every_lifecycle_deletion_date_changed(actor)
                .await;
        }
        Ok(settings)
    }

    /// Create a template of `shape` (a poster template when `None`), or
    /// replace one when `template_id` is given; a template keeps its shape.
    /// Posters, or episode images, drawn with it are drawn again.
    pub async fn save_poster_overlay_template(
        &self,
        actor: &User,
        template_id: Option<&str>,
        name: &str,
        svg: &str,
        shape: Option<OverlayTemplateShape>,
        countdown_style: Option<PosterCountdownStyle>,
    ) -> AppResult<PosterOverlayTemplate> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let overlays = self.require_poster_overlays()?;
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::validation_refused(
                reasons::OverlayReason::TemplateNameEmpty,
                "template name must not be empty",
            ));
        }
        overlays.engine.validate_template(svg)?;
        let now = Utc::now();
        let existing = match template_id {
            Some(id) => Some(
                overlays
                    .repository
                    .get_template(id)
                    .await?
                    .ok_or_else(|| template_not_found(id))?,
            ),
            None => None,
        };
        let shape = match (&existing, shape) {
            (Some(existing), Some(shape)) if existing.shape != shape => {
                return Err(shape_mismatch(existing, shape));
            }
            (Some(existing), _) => existing.shape,
            (None, shape) => shape.unwrap_or_default(),
        };
        let template = PosterOverlayTemplate {
            id: existing
                .as_ref()
                .map(|template| template.id.clone())
                .unwrap_or_else(|| Id::new().0),
            name: name.to_string(),
            svg: svg.to_string(),
            content_hash: template_digest(svg),
            shape,
            countdown_style: countdown_style
                .or(existing.as_ref().map(|template| template.countdown_style))
                .unwrap_or(super::DEFAULT_COUNTDOWN_STYLE),
            created_at: existing
                .as_ref()
                .map(|template| template.created_at)
                .unwrap_or(now),
            updated_at: now,
        };
        overlays.repository.save_template(&template).await?;
        match shape {
            OverlayTemplateShape::Poster => overlays.request_pass(),
            // Episode overlays drawn with it are drawn again; their pushes
            // follow from that pass.
            OverlayTemplateShape::Episode => {
                overlays.request_episode_masters(super::EpisodeMasterScope::Renders);
            }
        }
        // A new countdown changes the keys of the dated copies drawn with
        // it: posters, seasons, episodes and libraries with overlays off.
        if existing
            .as_ref()
            .is_some_and(|existing| existing.countdown_style != template.countdown_style)
            && overlays
                .repository
                .get_settings()
                .await?
                .show_deletion_dates
        {
            self.announce_every_lifecycle_deletion_date_changed(actor)
                .await;
        }
        Ok(template)
    }

    pub async fn delete_poster_overlay_template(
        &self,
        actor: &User,
        template_id: &str,
    ) -> AppResult<bool> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let overlays = self.require_poster_overlays()?;
        if OverlayTemplateShape::of_default_template(template_id).is_some() {
            return Err(AppError::validation_refused(
                reasons::OverlayReason::TemplateDefaultUndeletable,
                "a default template cannot be deleted",
            ));
        }
        let shape = overlays
            .repository
            .get_template(template_id)
            .await?
            .map(|template| template.shape);
        let deleted = overlays.repository.delete_template(template_id).await?;
        match shape {
            // Libraries that used it draw the default poster template.
            Some(OverlayTemplateShape::Poster) if deleted => {
                overlays.request_pass();
            }
            // Libraries that used it draw the default episode template.
            Some(OverlayTemplateShape::Episode) if deleted => {
                overlays.request_episode_masters(super::EpisodeMasterScope::Renders);
            }
            _ => {}
        }
        Ok(deleted)
    }

    /// Checks a template without saving it.
    pub async fn validate_poster_overlay_template(&self, actor: &User, svg: &str) -> AppResult<()> {
        self.require_library_settings_read_permission(actor).await?;
        self.require_poster_overlays()?
            .engine
            .validate_template(svg)
    }

    /// Render a draft template with sample values, for the editor. Draws on
    /// a stored original from the library when one exists so contrast can
    /// be judged. Otherwise it returns the template alone with a title whose
    /// poster Scryer serves, for the browser to lay it over. Nothing is
    /// written.
    pub async fn preview_poster_overlay_template(
        &self,
        actor: &User,
        svg: &str,
        sample: &OverlaySampleValues,
        choice: &PosterOverlayPreviewChoice,
    ) -> AppResult<PosterOverlayPreview> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let overlays = self.require_poster_overlays()?;
        overlays.engine.validate_template(svg)?;
        let fields = with_sample_video(OverlayFields::from_sample(sample)?);
        if choice.shape == OverlayTemplateShape::Episode {
            return overlays.preview_episode_template(svg, fields, choice).await;
        }

        let facet = choice
            .facet
            .as_deref()
            .map(str::trim)
            .filter(|facet| !facet.is_empty());
        if let Some(facet) = facet
            && crate::facet_definition_by_id(facet).is_none()
        {
            return Err(AppError::validation_refused(
                reasons::OverlayReason::PreviewFacetUnknown,
                format!("preview facet must be movie, series or anime, not \"{facet}\""),
            ));
        }
        let mut background = None;
        let mut poster = None;
        for candidate in overlays
            .repository
            .preview_posters(
                facet,
                choice.title_id.as_deref(),
                PREVIEW_BACKGROUND_CANDIDATES,
            )
            .await?
        {
            if let Some(original) = overlays.engine.read_original(&candidate.title_id).await? {
                background = Some(original);
                poster = Some(candidate);
                break;
            }
        }
        // No stored original of this kind: the template alone, for the
        // browser to show over a title poster Scryer already serves.
        if poster.is_none() {
            poster = overlays
                .repository
                .preview_library_posters(facet, choice.title_id.as_deref(), 1)
                .await?
                .into_iter()
                .next();
        }
        let layer_only = poster
            .as_ref()
            .is_some_and(|poster| poster.poster_url.is_some());
        // Ratings and title facts come from the title behind the preview, so
        // a badge shows real values; the placeholder poster gets sample ones.
        let (ratings, title_facts) = match &poster {
            Some(poster) => overlays
                .repository
                .load_inputs(&poster.title_id)
                .await?
                .map(|inputs| (inputs.ratings, inputs.title_facts))
                .unwrap_or_default(),
            None => (sample_ratings(), sample_title_facts()),
        };
        let values = fields
            .with_ratings(&ratings)
            .with_title_facts(&title_facts)
            .template_values();
        let countdown_svg = overlays
            .countdown_of_style(OverlayTemplateShape::Poster, choice.countdown_style)
            .await?;
        let image = overlays
            .engine
            .render_preview(PosterOverlayPreviewRequest {
                background,
                layer_only,
                template_svg: svg.to_string(),
                countdown_svg,
                values,
                shape: OverlayTemplateShape::Poster,
            })
            .await?;
        Ok(PosterOverlayPreview {
            image,
            poster,
            still: None,
        })
    }

    /// Every saved template drawn small on the neutral placeholder with
    /// `sample`, for the template lists. One read of the templates and one
    /// blocking render task for all of them; nothing is written.
    pub async fn poster_overlay_template_thumbnails(
        &self,
        actor: &User,
        sample: &OverlaySampleValues,
    ) -> AppResult<Vec<PosterOverlayTemplateThumbnail>> {
        self.require_library_settings_read_permission(actor).await?;
        let overlays = self.require_poster_overlays()?;
        let templates = overlays.repository.list_templates().await?;
        if templates.is_empty() {
            return Ok(Vec::new());
        }
        let fields = with_sample_video(OverlayFields::from_sample(sample)?);
        // As the editor draws them on the placeholder: sample ratings and
        // title facts on a poster, none on an episode.
        let episode_values = fields.template_values();
        let poster_values = fields
            .with_ratings(&sample_ratings())
            .with_title_facts(&sample_title_facts())
            .template_values();
        let requests = templates
            .iter()
            .map(|template| PosterOverlayThumbnailRequest {
                template_svg: template.svg.clone(),
                shape: template.shape,
                countdown_style: template.countdown_style,
                values: match template.shape {
                    OverlayTemplateShape::Poster => poster_values.clone(),
                    OverlayTemplateShape::Episode => episode_values.clone(),
                },
            })
            .collect();
        let images = overlays.engine.render_thumbnails(requests).await?;
        Ok(templates
            .into_iter()
            .zip(images)
            .map(|(template, image)| PosterOverlayTemplateThumbnail {
                template_id: template.id,
                content_hash: template.content_hash,
                image,
            })
            .collect())
    }

    /// Queue a library-wide pass. Unchanged posters are skipped by hash.
    /// Every episode master still missing is fetched too.
    pub async fn request_poster_overlay_rebuild(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let overlays = self.require_poster_overlays()?;
        overlays.request_pass();
        overlays.request_episode_masters(super::EpisodeMasterScope::All);
        Ok(())
    }

    /// Start the library-wide pass as `actor`'s own job run. The worker owns
    /// every pass, so the run is recorded here and handed to it: two passes
    /// never render the same posters at once. Callers check the permission.
    pub(crate) async fn start_manual_overlay_pass(&self, actor: &User) -> AppResult<crate::JobRun> {
        let overlays = self.require_poster_overlays()?;
        let mut requested = overlays.requested_run.lock().await;
        self.ensure_job_can_start(crate::JobKey::PosterOverlayReconcile, None)
            .await?;
        let handle = self
            .register_job_run(
                crate::JobRunRegistration::new(
                    crate::JobKey::PosterOverlayReconcile,
                    crate::JobTriggerSource::Manual,
                    crate::domain_events::DomainEventActor::from(actor),
                )
                .owner(Some(actor.id.clone())),
            )
            .await?;
        let run = self.registered_run_payload(&handle).await;
        *requested = Some(handle);
        overlays.request_pass();
        Ok(run)
    }

    /// Disable overlays everywhere and serve every original again. Masters
    /// and rendered copies are marked for housekeeping, not removed.
    pub async fn revert_all_poster_overlays(&self, actor: &User) -> AppResult<usize> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let overlays = self.require_poster_overlays()?;
        let reverted = overlays.revert_all().await?;
        // Every library is disabled now, so every poster pushed to a media
        // server gets its original back, and so does every season and
        // episode image, except where a lifecycle rule shows a date.
        let pass = self.overlay_pass().await?;
        overlays
            .restore_inactive_posters(&pass.excluded_facets)
            .await;
        overlays.restore_item_badges(&pass, None).await;
        // Dated titles now show their countdown alone.
        if pass.deletion_dates.is_some() {
            overlays.request_pass();
        }
        Ok(reverted)
    }

    /// The overlaid poster for the title image route. The overlay's ETag is
    /// read once and offered to `answer_current`, so a matching revalidation
    /// is answered without reading the image.
    pub async fn poster_overlay_image<A: Send>(
        &self,
        title_id: &str,
        variant: &str,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<PosterOverlayImageRead<A>> {
        match self.poster_overlays() {
            Some(overlays) => {
                overlays
                    .image_or_answer(title_id, variant, None, answer_current)
                    .await
            }
            None => Ok(PosterOverlayImageRead::Original),
        }
    }

    /// The overlaid poster or episode master behind a `/images/media/{token}`
    /// URL. Title posters and episode stills reach the client through the
    /// image proxy, keyed by a token that records the owner. When that title
    /// has an overlay, or that episode a master in a library with the
    /// episode switch on, it is served in place of the proxied original. As
    /// on the title route, a matching revalidation is answered from the ETag
    /// without reading the image.
    pub async fn poster_overlay_image_for_media_token<A: Send>(
        &self,
        token: &str,
        variant: &str,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<PosterOverlayImageRead<A>> {
        let Some(overlays) = self.poster_overlays() else {
            return Ok(PosterOverlayImageRead::Original);
        };
        // Installs without overlays never pay for the token lookup.
        let posters = overlays.may_serve_title_copies();
        let episodes = overlays.episode_masters.is_some()
            && overlays.any_episodes_enabled.load(Ordering::Relaxed);
        if !posters && !episodes {
            return Ok(PosterOverlayImageRead::Original);
        }
        let Some(source) = self
            .image_proxy_repository()
            .get_image_proxy_source(token)
            .await?
        else {
            return Ok(PosterOverlayImageRead::Original);
        };
        if let Some(title_id) = overlay_title_for_proxy_source(&source).filter(|_| posters) {
            // A token without an address cannot be tied to a poster.
            let Some(presented_url) = source.upstream_url.as_deref() else {
                return Ok(PosterOverlayImageRead::Original);
            };
            return overlays
                .image_or_answer(title_id, variant, Some(presented_url), answer_current)
                .await;
        }
        if let Some(episode_id) = master_episode_for_proxy_source(&source).filter(|_| episodes) {
            return overlays
                .episode_master_image_or_answer(episode_id, variant, answer_current)
                .await;
        }
        Ok(PosterOverlayImageRead::Original)
    }

    pub async fn reconcile_poster_overlays(&self) -> AppResult<PosterOverlayPassSummary> {
        let overlays = self.require_poster_overlays()?;
        let pass = self.overlay_pass().await?;
        overlays.reconcile_in(&pass).await
    }

    /// What every overlay pass reads once before it starts: the facets
    /// turned off for the instance, whether countdowns are drawn, and each
    /// template's countdown. Countdowns are drawn when the overlay settings
    /// show dates and lifecycle is on; otherwise no date is read. The
    /// settings are read once for both.
    pub(crate) async fn overlay_pass(&self) -> AppResult<OverlayPass> {
        let overlays = self.require_poster_overlays()?;
        let disabled_facets = self.disabled_facets().await?;
        let excluded_facets = disabled_facets.to_vec();
        let settings = overlays.repository.get_settings().await?;
        let shows_dates = self
            .settings_show_lifecycle_deletion_dates(&settings)
            .await?;
        let countdowns = overlays.countdowns().await?;
        let (deletion_dates, item_badges) = if shows_dates {
            let candidates = self.services.customization.lifecycle_evaluation.clone();
            (
                Some(Arc::new(LifecycleTitleDeletionDates {
                    candidates: candidates.clone(),
                    excluded_facets: disabled_facets,
                }) as Arc<dyn PosterOverlayDeletionDates>),
                ItemBadges::On(Arc::new(LifecycleItemBadges {
                    candidates,
                    media_servers: self.services.integrations.media_server_connections.clone(),
                })),
            )
        } else {
            (None, ItemBadges::Off)
        };
        Ok(OverlayPass {
            excluded_facets,
            deletion_dates,
            now: None,
            item_badges,
            countdowns,
        })
    }
}

use crate::lifecycle_rules::poster_badges::LifecycleItemBadges;

fn template_not_found(template_id: &str) -> AppError {
    AppError::NotFoundReason {
        message: format!("overlay template {template_id}"),
        reason: reasons::OverlayReason::TemplateNotFound.code(),
    }
}

/// Title facts for previewing on the placeholder poster.
fn sample_title_facts() -> super::OverlayTitleFacts {
    let mut facts = super::OverlayTitleFacts {
        network: super::OverlayName::from_name("HBO"),
        studio: super::OverlayName::from_name("A24"),
        original_language: super::overlay_code("en"),
        country: super::overlay_code("us"),
        ..super::OverlayTitleFacts::default()
    };
    for (country, certification) in [
        ("US", "R"),
        ("GB", "15"),
        ("CA", "14A"),
        ("AU", "MA15+"),
        ("NZ", "R16"),
        ("DE", "16"),
        ("FR", "12"),
        ("NL", "16"),
        ("ES", "16"),
        ("IT", "14"),
        ("BR", "16"),
        ("JP", "PG12"),
        ("KR", "15"),
    ] {
        facts.add_certification(country, certification);
    }
    facts.add_user_tag("favorite");
    facts.add_list("Top 250");
    facts
}

/// Video facts a preview sample does not set, filled with common ones so a
/// badge showing them can be judged.
fn with_sample_video(mut fields: OverlayFields) -> OverlayFields {
    fields.bit_depth = fields.bit_depth.or(Some(10));
    fields.frame_rate = fields
        .frame_rate
        .or(Some(super::OverlayFrameRate::Fps23976));
    fields.aspect_ratio = fields
        .aspect_ratio
        .or(Some(super::OverlayAspectRatio::Ratio239));
    fields
}

/// Scores for previewing a ratings badge when no library poster is available.
fn sample_ratings() -> Vec<crate::TitleExternalRating> {
    [
        ("imdb", 7.8),
        ("rottentomatoes", 91.0),
        ("popcornmeter", 86.0),
        ("metacritic", 74.0),
        ("metacriticuser", 7.9),
        ("letterboxd", 3.9),
        ("tmdb", 7.6),
        ("trakt", 80.0),
        ("mdblist", 82.0),
    ]
    .into_iter()
    .map(|(source, value)| crate::TitleExternalRating {
        source: source.to_string(),
        value: Some(value),
        score: None,
        normalized: 0.0,
        votes: None,
        url: String::new(),
    })
    .collect()
}

/// Whether a countdown copy may exist, for the image route. A pass notes
/// each one it saves; a refresh from the store lowers the flag only when no
/// copy was noted while it read, so a copy saved during the read keeps it
/// raised.
pub(super) struct CountdownCopies {
    may_exist: AtomicBool,
    noted: std::sync::atomic::AtomicU64,
}

impl Default for CountdownCopies {
    fn default() -> Self {
        Self {
            may_exist: AtomicBool::new(true),
            noted: std::sync::atomic::AtomicU64::new(0),
        }
    }
}

impl CountdownCopies {
    pub(super) fn may_exist(&self) -> bool {
        self.may_exist.load(Ordering::SeqCst)
    }

    /// After `states` are saved: raise the flag if one is a countdown copy.
    pub(super) fn note_saved(&self, states: &[PosterOverlayState]) {
        if states.iter().any(serves_countdown_alone) {
            self.noted.fetch_add(1, Ordering::SeqCst);
            self.may_exist.store(true, Ordering::SeqCst);
        }
    }

    /// Before the store is read: the mark [`Self::finish_read`] compares.
    pub(super) fn begin_read(&self) -> u64 {
        self.noted.load(Ordering::SeqCst)
    }

    /// Set the flag from the store's answer, keeping it raised when a copy
    /// was noted since `mark`.
    pub(super) fn finish_read(&self, mark: u64, found: bool) {
        self.may_exist.store(found, Ordering::SeqCst);
        if !found && self.noted.load(Ordering::SeqCst) != mark {
            self.may_exist.store(true, Ordering::SeqCst);
        }
    }
}

/// Whether a title's stored copy is the countdown drawn alone for a library
/// whose overlays are off: the copy its media servers are shown.
fn serves_countdown_alone(state: &PosterOverlayState) -> bool {
    state.countdown_only
        && state.output_hash.is_some()
        && state
            .input_hash
            .as_deref()
            .and_then(change_key_countdown)
            .is_some()
}

pub(crate) fn presented_version(output_hash: &str) -> &str {
    let end = output_hash
        .char_indices()
        .nth(PRESENTED_VERSION_LEN)
        .map_or(output_hash.len(), |(index, _)| index);
    &output_hash[..end]
}

/// Title deletion dates from the lifecycle candidates, read the way
/// [`AppUseCase::lifecycle_deletion_dates_for_titles`] reads them once the
/// pass has checked the gates.
struct LifecycleTitleDeletionDates {
    candidates: Arc<dyn crate::ports::LifecycleEvaluationRepository>,
    /// Facets turned off for the instance: the dated walk leaves them out,
    /// so a frozen facet's titles are not visited each day.
    excluded_facets: Vec<MediaFacet>,
}

#[async_trait::async_trait]
impl PosterOverlayDeletionDates for LifecycleTitleDeletionDates {
    async fn title_deletion_dates(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, chrono::DateTime<Utc>>> {
        self.candidates
            .list_poster_title_deletion_dates(title_ids)
            .await
    }

    async fn page_deletion_dates(&self, title_ids: &[String]) -> AppResult<PageDeletionDates> {
        let rows = self
            .candidates
            .list_poster_deletion_dates(title_ids)
            .await?;
        Ok(PageDeletionDates {
            titles: earliest_title_dates(
                rows.iter()
                    .filter(|row| row.subject_kind == "title")
                    .cloned(),
            ),
            rows: Some(Arc::new(rows)),
        })
    }

    async fn dated_titles(&self, title_ids: &[String]) -> AppResult<HashSet<String>> {
        self.candidates.list_poster_dated_titles(title_ids).await
    }

    async fn dated_title_ids(
        &self,
        library_id: Option<&str>,
        skip_libraries: &[String],
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> AppResult<Vec<(String, String)>> {
        self.candidates
            .list_poster_dated_title_ids(
                library_id,
                skip_libraries,
                &self.excluded_facets,
                after,
                limit,
            )
            .await
    }
}

/// The earliest title-level date of each title; season and episode rows
/// badge other posters.
pub(crate) fn earliest_title_dates(
    rows: impl IntoIterator<Item = crate::ports::LifecyclePosterDeletionDateRow>,
) -> HashMap<String, chrono::DateTime<Utc>> {
    let mut earliest: HashMap<String, chrono::DateTime<Utc>> = HashMap::new();
    for row in rows {
        if row.subject_kind != "title" {
            continue;
        }
        earliest
            .entry(row.title_id)
            .and_modify(|due| *due = (*due).min(row.due_at))
            .or_insert(row.due_at);
    }
    earliest
}
