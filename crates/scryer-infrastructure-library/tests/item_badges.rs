//! Countdown badges on season posters and episode title cards, end to end
//! against a real SQLite datastore and the real renderer, with media servers
//! held in memory: the original is captured before the first upload and
//! never replaced by Scryer's own upload, an unchanged badge makes no call,
//! a new day redraws, a lost date or a push switched off puts the original
//! back whatever the server shows, and an image changed on the server while
//! the date holds is left alone.

#![cfg(feature = "image-processing")]
// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
#[path = "../src/test_jpeg.rs"]
#[allow(dead_code)]
mod test_jpeg;

use image::{ImageFormat, Rgb, RgbImage};
use scryer_application::MediaServerConnectionRepository;
use scryer_application::overlays::{
    AppPosterOverlayServices, Countdowns, EpisodeMasterCandidate, EpisodeMasterDueRetry,
    EpisodeMasterFetch, EpisodeMasterLibraryCounts, EpisodeMasterScope, EpisodeMasterServed,
    EpisodeOverlayCandidate, EpisodeOverlayRender, EpisodePreviewMaster, ItemArtwork,
    ItemArtworkKind, ItemArtworkRead, ItemArtworkState, ItemArtworkUpload, ItemBadgeCounts,
    ItemBadgeDate, ItemBadgePlan, ItemBadgeSource, ItemBadgeTarget, ItemBadges, LogoChoice,
    OverlayCountdown, OverlayMediaFacts, OverlayPass, PageDeletionDates, PlexCollectionList,
    PlexCollectionMember, PlexCollectionMemberSummary, PlexCollectionTitle, PlexMaintenanceWindow,
    PlexMovieVersion, PlexPosterItem, PlexPosterUpload, PosterOverlayDeletionDates,
    PosterOverlayInputs, PosterOverlayJellyfinClient, PosterOverlayLibraryConfig,
    PosterOverlayLibraryUpdate, PosterOverlayPlexClient, PosterOverlayPreviewPoster,
    PosterOverlayRepository, PosterOverlaySettings, PosterOverlayState, PosterOverlayStatusCounts,
    PosterOverlayTemplate, PosterPushConnection, PosterPushConnectionCounts, PosterPushState,
    PushImageFormat, pushed_bytes_digest, reasons, source_digest,
};
use scryer_application::{AppError, AppResult};
use scryer_domain::{
    AppPermissionMask, MediaFacet, MediaServerConnection, MediaServerPlaybackEntityKind,
    MediaServerPlaybackItem, MediaServerProvider,
};
use scryer_infrastructure_datastore::SqliteServices;
use scryer_infrastructure_library::overlays::{
    COUNTDOWN_LANDSCAPE_TEMPLATE, COUNTDOWN_TEMPLATE, EpisodeMasterEngine, OverlayEngine,
    OverlaySourceFetch, PosterOverlayStore, has_marker,
};
use scryer_infrastructure_sql::runtime::{SqlArg, SqlRuntime, StoreDatastore};

/// A library's poster and episode switches, keeping its episode template.
fn library_switches(
    library_id: &str,
    enabled: bool,
    episodes_enabled: bool,
) -> PosterOverlayLibraryUpdate<'_> {
    PosterOverlayLibraryUpdate {
        library_id,
        enabled,
        episodes_enabled,
        template_id: None,
        episode_template_id: None,
    }
}

const TITLE: &str = "title-1";
const LIBRARY: &str = "library-1";
const JELLYFIN: &str = "jellyfin-1";
const SILO: &str = "silo-1";
const PLEX: &str = "plex-1";

struct NoFetch;

#[async_trait]
impl OverlaySourceFetch for NoFetch {
    async fn fetch(&self, _source_url: &str) -> AppResult<Vec<u8>> {
        Err(AppError::NotFound("no title artwork in this test".into()))
    }
}

/// A synthetic season poster or title card.
fn art(shade: u8, width: u32, height: u32) -> Vec<u8> {
    let image = RgbImage::from_fn(width, height, |x, y| {
        Rgb([shade, (x % 256) as u8, (y % 256) as u8])
    });
    test_jpeg::rgb(&image, test_jpeg::QUALITY)
}

fn season_art(shade: u8) -> Vec<u8> {
    art(shade, 400, 600)
}

fn card_art(shade: u8) -> Vec<u8> {
    art(shade, 640, 360)
}

async fn exec(datastore: &StoreDatastore, sql: &str, args: Vec<SqlArg>) {
    SqlRuntime::execute_write(datastore, "item_badge_fixture", sql, args)
        .await
        .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
}

/// A series library with overlays on and the given titles in it.
async fn seed(datastore: &StoreDatastore, titles: &[&str]) {
    let now = Utc::now();
    exec(
        datastore,
        "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
         VALUES ({}, 'series', 'Badge Fixture', 'badge-fixture', {}, {})",
        vec![
            SqlArg::Text(LIBRARY.into()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO library_roots (id, library_id, path, normalized_path, created_at, updated_at)
         VALUES ('root-1', {}, '/badge-fixture', '/badge-fixture', {}, {})",
        vec![
            SqlArg::Text(LIBRARY.into()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;
    for title in titles {
        exec(
            datastore,
            "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             VALUES ({}, {}, 'series', {}, {}, 'root-1')",
            vec![
                SqlArg::Text((*title).into()),
                SqlArg::Text(format!("Fixture {title}")),
                SqlArg::Timestamp(now),
                SqlArg::Text(LIBRARY.into()),
            ],
        )
        .await;
    }
}

fn connection(id: &str) -> MediaServerConnection {
    MediaServerConnection {
        id: id.into(),
        provider: if id == PLEX {
            MediaServerProvider::Plex
        } else {
            MediaServerProvider::Jellyfin
        },
        display_name: id.into(),
        base_url: format!("http://{id}.local:8096"),
        external_url: None,
        enabled: true,
        login_enabled: false,
        linking_enabled: false,
        auto_add_enabled: false,
        default_app_permissions: AppPermissionMask::default(),
        default_library_grants: Vec::new(),
        machine_id: None,
        api_key: Some("key".into()),
        emby_server_id: None,
        emby_connect_enabled: false,
        silo_api_url: (id == SILO).then(|| "http://silo.local:8090".into()),
        silo_server_id: (id == SILO).then(|| "silo-server".into()),
        path_mappings: Vec::new(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

async fn insert_connection(datastore: &StoreDatastore, id: &str) {
    let now = Utc::now();
    exec(
        datastore,
        "INSERT INTO media_server_connections (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ({}, {}, {}, {}, {}, {})",
        vec![
            SqlArg::Text(id.into()),
            SqlArg::Text(if id == PLEX { "plex" } else { "jellyfin" }.into()),
            SqlArg::Text(id.into()),
            SqlArg::Text(format!("http://{id}.local:8096")),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;
}

/// The connections, and the episode items their catalog scans mapped.
struct Connections(Vec<MediaServerConnection>, Vec<MediaServerPlaybackItem>);

#[async_trait]
impl MediaServerConnectionRepository for Connections {
    async fn list(
        &self,
        _provider: Option<MediaServerProvider>,
    ) -> AppResult<Vec<MediaServerConnection>> {
        Ok(self.0.clone())
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<MediaServerConnection>> {
        Ok(self.0.iter().find(|c| c.id == id).cloned())
    }
    async fn create(&self, connection: MediaServerConnection) -> AppResult<MediaServerConnection> {
        Ok(connection)
    }
    async fn update(&self, connection: MediaServerConnection) -> AppResult<MediaServerConnection> {
        Ok(connection)
    }
    async fn list_playback_items_for_entities(
        &self,
        entities: &[(MediaServerPlaybackEntityKind, String)],
    ) -> AppResult<Vec<MediaServerPlaybackItem>> {
        // No title item is mapped: only season and episode images are in play.
        Ok(self
            .1
            .iter()
            .filter(|item| {
                entities
                    .iter()
                    .any(|(kind, id)| item.entity_kind == *kind && item.entity_id == *id)
            })
            .cloned()
            .collect())
    }
    async fn replace_playback_items_for_connection(
        &self,
        _connection_id: &str,
        _items: Vec<MediaServerPlaybackItem>,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn delete(&self, _id: &str) -> AppResult<()> {
        Ok(())
    }
    async fn has_external_accounts(&self, _id: &str) -> AppResult<bool> {
        Ok(false)
    }
    async fn has_notification_channels(&self, _id: &str) -> AppResult<bool> {
        Ok(false)
    }
}

/// One season or episode image on the fake server. The tag follows every
/// change of the image, as Jellyfin's does.
#[derive(Clone, Default)]
struct FakeImage {
    bytes: Option<Vec<u8>>,
    version: u32,
    unsupported: bool,
    too_large: bool,
}

/// Jellyfin and Silo season and episode images held in memory, recording
/// every call.
struct FakeServer {
    items: Mutex<HashMap<String, FakeImage>>,
    /// Where the engine keeps captured originals, to check that one is on
    /// disk before any badge is uploaded.
    originals: PathBuf,
    fail_uploads: AtomicBool,
    tag_reads: AtomicUsize,
    image_reads: AtomicUsize,
    uploads: AtomicUsize,
    silo_calls: AtomicUsize,
    /// Badge uploads that found no captured original on disk.
    uncaptured_uploads: AtomicUsize,
}

impl FakeServer {
    fn new(data_dir: &Path) -> Self {
        Self {
            items: Mutex::default(),
            originals: data_dir.join("overlays").join("item-originals"),
            fail_uploads: AtomicBool::new(false),
            tag_reads: AtomicUsize::new(0),
            image_reads: AtomicUsize::new(0),
            uploads: AtomicUsize::new(0),
            silo_calls: AtomicUsize::new(0),
            uncaptured_uploads: AtomicUsize::new(0),
        }
    }

    fn show(&self, item_id: &str, bytes: Option<Vec<u8>>) {
        let mut items = self.items.lock().unwrap();
        let item = items.entry(item_id.into()).or_default();
        item.bytes = bytes;
        item.version += 1;
    }

    fn set(&self, item_id: &str, update: impl FnOnce(&mut FakeImage)) {
        update(
            self.items
                .lock()
                .unwrap()
                .entry(item_id.into())
                .or_default(),
        );
    }

    fn shown(&self, item_id: &str) -> Option<Vec<u8>> {
        self.items.lock().unwrap()[item_id].bytes.clone()
    }

    fn calls(&self) -> (usize, usize, usize) {
        (
            self.tag_reads.load(Ordering::SeqCst),
            self.image_reads.load(Ordering::SeqCst),
            self.uploads.load(Ordering::SeqCst),
        )
    }

    fn tag(item: &FakeImage) -> Option<String> {
        item.bytes.as_ref().map(|_| format!("tag-{}", item.version))
    }

    /// Whether any captured original for `entity_id` is on disk.
    fn captured(&self, entity_id: &str) -> bool {
        ["season", "episode"].iter().any(|kind| {
            [JELLYFIN, SILO].iter().any(|conn| {
                self.originals
                    .join(conn)
                    .join(kind)
                    .join(entity_id)
                    .is_file()
            })
        })
    }
}

#[async_trait]
impl PosterOverlayJellyfinClient for FakeServer {
    async fn primary_tags(
        &self,
        _connection: &MediaServerConnection,
        item_ids: &[String],
    ) -> AppResult<HashMap<String, Option<String>>> {
        self.tag_reads.fetch_add(1, Ordering::SeqCst);
        let items = self.items.lock().unwrap();
        Ok(item_ids
            .iter()
            .filter_map(|id| Some((id.clone(), Self::tag(items.get(id)?))))
            .collect())
    }

    async fn upload_primary(
        &self,
        _connection: &MediaServerConnection,
        _item_id: &str,
        _image: Vec<u8>,
    ) -> AppResult<()> {
        panic!("no title poster is pushed in these tests");
    }

    async fn silo_existing(
        &self,
        _connection: &MediaServerConnection,
        _content_ids: &[String],
    ) -> AppResult<HashSet<String>> {
        self.silo_calls.fetch_add(1, Ordering::SeqCst);
        Ok(HashSet::new())
    }

    async fn silo_poster_thumbhash(
        &self,
        _connection: &MediaServerConnection,
        _content_id: &str,
    ) -> AppResult<Option<Option<String>>> {
        self.silo_calls.fetch_add(1, Ordering::SeqCst);
        Ok(None)
    }

    async fn silo_upload_poster(
        &self,
        _connection: &MediaServerConnection,
        _content_id: &str,
        _image: Vec<u8>,
    ) -> AppResult<Option<String>> {
        self.silo_calls.fetch_add(1, Ordering::SeqCst);
        Ok(None)
    }

    async fn read_primary_artwork(
        &self,
        _connection: &MediaServerConnection,
        item_id: &str,
        _tag: Option<&str>,
    ) -> AppResult<ItemArtworkRead> {
        self.image_reads.fetch_add(1, Ordering::SeqCst);
        let items = self.items.lock().unwrap();
        let Some(item) = items.get(item_id) else {
            return Ok(ItemArtworkRead::Missing);
        };
        Ok(if item.unsupported {
            ItemArtworkRead::Unsupported
        } else if item.too_large {
            ItemArtworkRead::TooLarge
        } else {
            match &item.bytes {
                Some(bytes) => ItemArtworkRead::Found(ItemArtwork {
                    bytes: bytes.clone(),
                    tag: Self::tag(item),
                }),
                None => ItemArtworkRead::Missing,
            }
        })
    }

    async fn upload_primary_artwork(
        &self,
        _connection: &MediaServerConnection,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        self.uploads.fetch_add(1, Ordering::SeqCst);
        if self.fail_uploads.load(Ordering::SeqCst) {
            return Err(AppError::Repository("connection refused".into()));
        }
        if has_marker(&image) && !self.captured(item_id.trim_start_matches("jf-")) {
            self.uncaptured_uploads.fetch_add(1, Ordering::SeqCst);
        }
        let mut items = self.items.lock().unwrap();
        let Some(item) = items.get_mut(item_id) else {
            return Ok(ItemArtworkUpload::NotFound);
        };
        item.bytes = Some(image);
        item.version += 1;
        Ok(ItemArtworkUpload::Stored {
            tag: None,
            locked: false,
        })
    }

    async fn silo_read_item_artwork(
        &self,
        _connection: &MediaServerConnection,
        _kind: ItemArtworkKind,
        _content_id: &str,
    ) -> AppResult<ItemArtworkRead> {
        self.silo_calls.fetch_add(1, Ordering::SeqCst);
        Ok(ItemArtworkRead::Unsupported)
    }

    async fn silo_upload_item_artwork(
        &self,
        _connection: &MediaServerConnection,
        _kind: ItemArtworkKind,
        _content_id: &str,
        _image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        self.silo_calls.fetch_add(1, Ordering::SeqCst);
        Ok(ItemArtworkUpload::Unsupported)
    }
}

/// One Plex season or episode item: its image, a thumb path that changes
/// whenever the image does, and whether the field is locked.
#[derive(Clone, Default)]
struct FakePlexImage {
    bytes: Vec<u8>,
    version: u32,
    locked: bool,
}

/// Plex season and episode images held in memory.
#[derive(Default)]
struct FakePlex {
    items: Mutex<HashMap<String, FakePlexImage>>,
    uploads: AtomicUsize,
    /// Unlocking a field fails; locking still works.
    unlock_fails: AtomicBool,
    /// Unlock calls made, failed ones included.
    unlock_calls: AtomicUsize,
    /// Uploads are refused as too large.
    uploads_too_large: AtomicBool,
}

impl FakePlex {
    fn show(&self, rating_key: &str, bytes: Vec<u8>) {
        let mut items = self.items.lock().unwrap();
        let item = items.entry(rating_key.into()).or_default();
        item.bytes = bytes;
        item.version += 1;
    }

    fn shown(&self, rating_key: &str) -> FakePlexImage {
        self.items.lock().unwrap()[rating_key].clone()
    }

    fn item_of(rating_key: &str, image: &FakePlexImage) -> PlexPosterItem {
        PlexPosterItem {
            rating_key: rating_key.into(),
            item_type: "season".into(),
            section_id: "1".into(),
            thumb: Some(format!(
                "/library/metadata/{rating_key}/thumb/{}",
                image.version
            )),
            thumb_locked: image.locked,
        }
    }
}

#[async_trait]
impl PosterOverlayPlexClient for FakePlex {
    async fn item(
        &self,
        _connection: &MediaServerConnection,
        rating_key: &str,
    ) -> AppResult<Option<PlexPosterItem>> {
        let items = self.items.lock().unwrap();
        Ok(items
            .get(rating_key)
            .map(|image| Self::item_of(rating_key, image)))
    }

    async fn find_movie_versions(
        &self,
        _connection: &MediaServerConnection,
        _title: &str,
        _tmdb_id: &str,
    ) -> AppResult<Vec<PlexMovieVersion>> {
        Ok(Vec::new())
    }

    async fn current_poster(
        &self,
        _connection: &MediaServerConnection,
        _item: &PlexPosterItem,
    ) -> AppResult<Option<Vec<u8>>> {
        panic!("no title poster is read in these tests");
    }

    async fn upload_poster(
        &self,
        _connection: &MediaServerConnection,
        _item: &PlexPosterItem,
        _image: Vec<u8>,
    ) -> AppResult<PlexPosterUpload> {
        panic!("no title poster is pushed in these tests");
    }

    async fn read_item_artwork(
        &self,
        _connection: &MediaServerConnection,
        _kind: ItemArtworkKind,
        item: &PlexPosterItem,
    ) -> AppResult<ItemArtworkRead> {
        let items = self.items.lock().unwrap();
        Ok(match items.get(&item.rating_key) {
            Some(image) => ItemArtworkRead::Found(ItemArtwork {
                bytes: image.bytes.clone(),
                tag: Self::item_of(&item.rating_key, image).thumb,
            }),
            None => ItemArtworkRead::Missing,
        })
    }

    async fn upload_item_artwork(
        &self,
        _connection: &MediaServerConnection,
        _kind: ItemArtworkKind,
        item: &PlexPosterItem,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        self.uploads.fetch_add(1, Ordering::SeqCst);
        if self.uploads_too_large.load(Ordering::SeqCst) {
            return Ok(ItemArtworkUpload::TooLarge);
        }
        let mut items = self.items.lock().unwrap();
        let Some(shown) = items.get_mut(&item.rating_key) else {
            return Ok(ItemArtworkUpload::NotFound);
        };
        shown.bytes = image;
        shown.version += 1;
        Ok(ItemArtworkUpload::Stored {
            tag: Self::item_of(&item.rating_key, shown).thumb,
            locked: shown.locked,
        })
    }

    async fn maintenance_window(
        &self,
        _connection: &MediaServerConnection,
    ) -> AppResult<Option<PlexMaintenanceWindow>> {
        Ok(None)
    }

    async fn set_poster_locked(
        &self,
        _connection: &MediaServerConnection,
        item: &PlexPosterItem,
        locked: bool,
    ) -> AppResult<()> {
        if !locked {
            self.unlock_calls.fetch_add(1, Ordering::SeqCst);
            if self.unlock_fails.load(Ordering::SeqCst) {
                return Err(AppError::Repository(
                    "Plex could not unlock the image".into(),
                ));
            }
        }
        if let Some(shown) = self.items.lock().unwrap().get_mut(&item.rating_key) {
            shown.locked = locked;
        }
        Ok(())
    }
}

/// Season and episode dates as the test sets them, recording every read.
#[derive(Default)]
struct ScriptedItems {
    plan: Mutex<ItemBadgePlan>,
    reads: Mutex<Vec<Vec<String>>>,
}

impl ScriptedItems {
    fn set(&self, plan: ItemBadgePlan) {
        *self.plan.lock().unwrap() = plan;
    }
}

#[async_trait]
impl ItemBadgeSource for ScriptedItems {
    async fn item_badges(
        &self,
        title_ids: &[String],
        _now: DateTime<Utc>,
    ) -> AppResult<ItemBadgePlan> {
        self.reads.lock().unwrap().push(title_ids.to_vec());
        let plan = self.plan.lock().unwrap().clone();
        Ok(ItemBadgePlan {
            targets: plan
                .targets
                .into_iter()
                .filter(|t| title_ids.contains(&t.title_id))
                .collect(),
            dated: plan
                .dated
                .into_iter()
                .filter(|d| title_ids.contains(&d.title_id))
                .collect(),
        })
    }
}

/// A pass as production builds one when no rule shows dates: no facet left
/// out, no countdown dates, season and episode badges off, and the built-in
/// countdown.
fn undated_pass() -> OverlayPass {
    OverlayPass {
        excluded_facets: Vec::new(),
        deletion_dates: None,
        now: None,
        item_badges: ItemBadges::Off,
        countdowns: Countdowns::new(
            COUNTDOWN_TEMPLATE,
            std::iter::empty(),
            COUNTDOWN_LANDSCAPE_TEMPLATE,
            std::iter::empty(),
        ),
    }
}

fn countdown(days_left: u32) -> OverlayCountdown {
    OverlayCountdown {
        date: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap() + chrono::Days::new(days_left.into()),
        days_left,
    }
}

/// A dated item on the Jellyfin connection; `jf-<entity>` is its server item.
fn target(
    title_id: &str,
    kind: ItemArtworkKind,
    entity_id: &str,
    days_left: u32,
) -> ItemBadgeTarget {
    ItemBadgeTarget {
        connection_id: JELLYFIN.into(),
        kind,
        entity_id: entity_id.into(),
        title_id: title_id.into(),
        provider_item_id: Some(format!("jf-{entity_id}")),
        countdown: Some(countdown(days_left)),
        state_key: format!("{entity_id}:{days_left}"),
        master: None,
    }
}

fn plan(targets: Vec<ItemBadgeTarget>) -> ItemBadgePlan {
    ItemBadgePlan {
        dated: targets
            .iter()
            .map(|t| ItemBadgeDate {
                title_id: t.title_id.clone(),
                kind: t.kind,
                entity_id: t.entity_id.clone(),
                season_number: None,
                countdown: t.countdown.expect("dated target"),
                state_key: t.state_key.clone(),
            })
            .collect(),
        targets,
    }
}

/// The store, counting the season and episode record reads a pass makes
/// and the records it writes.
struct CountingStore {
    inner: Arc<PosterOverlayStore>,
    item_reads: Mutex<Vec<Vec<String>>>,
    item_saves: AtomicUsize,
    /// Season and episode record writes asked for, failed ones included.
    item_writes: AtomicUsize,
    /// Writes, counted from 0, that commit nothing, as when the
    /// transaction fails or Scryer stops before it.
    failing_item_writes: Mutex<HashSet<usize>>,
}

#[async_trait]
impl PosterOverlayRepository for CountingStore {
    async fn get_settings(&self) -> AppResult<PosterOverlaySettings> {
        self.inner.get_settings().await
    }
    async fn save_settings(&self, settings: &PosterOverlaySettings) -> AppResult<()> {
        self.inner.save_settings(settings).await
    }
    async fn list_library_configs(&self) -> AppResult<Vec<PosterOverlayLibraryConfig>> {
        self.inner.list_library_configs().await
    }
    async fn set_library_config(&self, update: &PosterOverlayLibraryUpdate<'_>) -> AppResult<()> {
        self.inner.set_library_config(update).await
    }
    async fn list_templates(&self) -> AppResult<Vec<PosterOverlayTemplate>> {
        self.inner.list_templates().await
    }
    async fn list_template_countdown_styles(
        &self,
    ) -> AppResult<
        Vec<(
            String,
            scryer_application::overlays::OverlayTemplateShape,
            scryer_application::overlays::PosterCountdownStyle,
        )>,
    > {
        self.inner.list_template_countdown_styles().await
    }
    async fn get_template(&self, template_id: &str) -> AppResult<Option<PosterOverlayTemplate>> {
        self.inner.get_template(template_id).await
    }
    async fn save_template(&self, template: &PosterOverlayTemplate) -> AppResult<()> {
        self.inner.save_template(template).await
    }
    async fn delete_template(&self, template_id: &str) -> AppResult<bool> {
        self.inner.delete_template(template_id).await
    }
    async fn load_inputs_many(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayInputs>> {
        self.inner.load_inputs_many(title_ids).await
    }
    async fn has_unreadable_facets(&self) -> AppResult<bool> {
        self.inner.has_unreadable_facets().await
    }

    async fn list_enabled_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        self.inner
            .list_enabled_title_ids(after_title_id, limit, excluded_facets)
            .await
    }
    async fn list_states(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayState>> {
        self.inner.list_states(after_title_id, limit).await
    }
    async fn list_titles_to_unpresent(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<(String, String)>> {
        self.inner
            .list_titles_to_unpresent(after_title_id, limit)
            .await
    }
    async fn preview_posters(
        &self,
        facet: Option<&str>,
        title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayPreviewPoster>> {
        self.inner.preview_posters(facet, title_id, limit).await
    }
    async fn get_states(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayState>> {
        self.inner.get_states(title_ids).await
    }
    async fn save_states(
        &self,
        states: &[PosterOverlayState],
        presented: &[(String, String)],
    ) -> AppResult<()> {
        self.inner.save_states(states, presented).await
    }
    async fn delete_states(&self, title_ids: &[String]) -> AppResult<()> {
        self.inner.delete_states(title_ids).await
    }
    async fn status_counts(&self) -> AppResult<PosterOverlayStatusCounts> {
        self.inner.status_counts().await
    }
    async fn count_library_titles(&self, library_id: &str) -> AppResult<u64> {
        self.inner.count_library_titles(library_id).await
    }
    async fn count_library_episodes_with_file(&self, library_id: &str) -> AppResult<u64> {
        self.inner
            .count_library_episodes_with_file(library_id)
            .await
    }
    async fn list_push_connections(&self) -> AppResult<Vec<PosterPushConnection>> {
        self.inner.list_push_connections().await
    }
    async fn set_push_connection(&self, connection_id: &str, enabled: bool) -> AppResult<()> {
        self.inner.set_push_connection(connection_id, enabled).await
    }
    async fn set_push_format(&self, connection_id: &str, format: PushImageFormat) -> AppResult<()> {
        self.inner.set_push_format(connection_id, format).await
    }
    async fn push_counts(&self) -> AppResult<Vec<PosterPushConnectionCounts>> {
        self.inner.push_counts().await
    }
    async fn list_push_states_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PosterPushState>> {
        self.inner.list_push_states_for_titles(title_ids).await
    }
    async fn write_push_states(
        &self,
        saved: &[PosterPushState],
        deleted: &[(String, String, String)],
    ) -> AppResult<()> {
        self.inner.write_push_states(saved, deleted).await
    }
    async fn list_inactive_push_states(
        &self,
        after: Option<(&str, &str, &str)>,
        limit: usize,
        frozen_facets: &[MediaFacet],
    ) -> AppResult<Vec<PosterPushState>> {
        self.inner
            .list_inactive_push_states(after, limit, frozen_facets)
            .await
    }
    async fn list_push_states_for_connection(
        &self,
        connection_id: &str,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> AppResult<Vec<PosterPushState>> {
        self.inner
            .list_push_states_for_connection(connection_id, after, limit)
            .await
    }
    async fn active_output_hash(
        &self,
        title_id: &str,
        presented_url: Option<&str>,
    ) -> AppResult<Option<String>> {
        self.inner.active_output_hash(title_id, presented_url).await
    }
    async fn restore_presented_poster_versions(
        &self,
        titles: &[(String, String)],
    ) -> AppResult<()> {
        self.inner.restore_presented_poster_versions(titles).await
    }
    async fn list_item_states_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<ItemArtworkState>> {
        self.item_reads.lock().unwrap().push(title_ids.to_vec());
        self.inner.list_item_states_for_titles(title_ids).await
    }
    async fn write_item_states(
        &self,
        saved: &[ItemArtworkState],
        deleted: &[(String, ItemArtworkKind, String)],
    ) -> AppResult<()> {
        let write = self.item_writes.fetch_add(1, Ordering::SeqCst);
        if self.failing_item_writes.lock().unwrap().contains(&write) {
            return Err(AppError::Repository(
                "the season and episode records were not written".into(),
            ));
        }
        self.item_saves.fetch_add(saved.len(), Ordering::SeqCst);
        self.inner.write_item_states(saved, deleted).await
    }
    async fn list_item_state_title_ids(
        &self,
        library_id: Option<&str>,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        self.inner
            .list_item_state_title_ids(library_id, after_title_id, limit)
            .await
    }
    async fn list_countdown_only_title_ids(
        &self,
        library_id: Option<&str>,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        self.inner
            .list_countdown_only_title_ids(library_id, after_title_id, limit)
            .await
    }
    async fn list_countdown_served_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        self.inner
            .list_countdown_served_title_ids(library_id, after_title_id, limit, excluded_facets)
            .await
    }
    async fn list_countdown_episode_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        self.inner
            .list_countdown_episode_title_ids(library_id, after_title_id, limit, excluded_facets)
            .await
    }
    async fn list_frozen_countdown_title_ids(
        &self,
        frozen_facets: &[MediaFacet],
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        self.inner
            .list_frozen_countdown_title_ids(frozen_facets, after_title_id, limit)
            .await
    }
    async fn list_countdown_pushed_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        self.inner
            .list_countdown_pushed_title_ids(library_id, after_title_id, limit)
            .await
    }
    async fn list_item_states_for_connection(
        &self,
        connection_id: &str,
        after: Option<(ItemArtworkKind, &str)>,
        limit: usize,
    ) -> AppResult<Vec<ItemArtworkState>> {
        self.inner
            .list_item_states_for_connection(connection_id, after, limit)
            .await
    }
    async fn item_badge_counts(&self) -> AppResult<Vec<ItemBadgeCounts>> {
        self.inner.item_badge_counts().await
    }
    async fn list_template_summaries(&self) -> AppResult<Vec<PosterOverlayTemplate>> {
        unimplemented!("not read by item badge passes")
    }
    async fn get_template_svgs(
        &self,
        template_ids: &[String],
    ) -> AppResult<HashMap<String, String>> {
        self.inner.get_template_svgs(template_ids).await
    }
    async fn get_template_drawings(
        &self,
        template_ids: &[String],
    ) -> AppResult<HashMap<String, scryer_application::overlays::StoredTemplateDrawing>> {
        self.inner.get_template_drawings(template_ids).await
    }
    async fn load_inputs(&self, _title_id: &str) -> AppResult<Option<PosterOverlayInputs>> {
        unimplemented!("not read by item badge passes")
    }
    async fn load_badge_inputs_many(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PosterOverlayInputs>> {
        self.load_inputs_many(title_ids).await
    }
    async fn preview_library_posters(
        &self,
        _facet: Option<&str>,
        _title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<PosterOverlayPreviewPoster>> {
        unimplemented!("not read by item badge passes")
    }
    async fn preview_episode_masters(
        &self,
        _facet: Option<&str>,
        _episode_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<EpisodePreviewMaster>> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_purgeable_title_ids(
        &self,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        unimplemented!("not read by item badge passes")
    }
    async fn purge_marked_states(&self, _title_ids: &[String]) -> AppResult<Vec<String>> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_marked_countdown_overlays(
        &self,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        unimplemented!("not read by item badge passes")
    }
    async fn clear_marked_countdown_overlays(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<String>> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_episode_master_title_ids(
        &self,
        _after_title_id: Option<&str>,
        _limit: usize,
        _excluded_facets: &[MediaFacet],
        _library_id: Option<&str>,
    ) -> AppResult<Vec<String>> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_due_episode_master_retries(
        &self,
        _after: Option<&(DateTime<Utc>, String)>,
        _excluded_facets: &[MediaFacet],
        _now: DateTime<Utc>,
        _limit: usize,
    ) -> AppResult<Vec<EpisodeMasterDueRetry>> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_episode_master_candidates(
        &self,
        _title_ids: &[String],
        _excluded_facets: &[MediaFacet],
        _now: DateTime<Utc>,
        _limit: usize,
    ) -> AppResult<Vec<EpisodeMasterCandidate>> {
        unimplemented!("not read by item badge passes")
    }
    async fn save_episode_master_fetches(&self, _fetches: &[EpisodeMasterFetch]) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
    async fn ready_episode_masters(
        &self,
        _episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeMasterServed>> {
        unimplemented!("not read by item badge passes")
    }
    async fn episode_master_counts(&self) -> AppResult<Vec<EpisodeMasterLibraryCounts>> {
        unimplemented!("not read by item badge passes")
    }
    async fn episode_master_failure_reasons(&self) -> AppResult<Vec<(String, String, i64)>> {
        unimplemented!("not read by item badge passes")
    }
    async fn remove_episode_masters_without_file(
        &self,
        _title_ids: &[String],
        _excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<(String, String)>> {
        unimplemented!("not read by item badge passes")
    }
    async fn episode_master_titles_ignoring_case(
        &self,
        _episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_episode_overlay_candidates(
        &self,
        _title_ids: &[String],
        _excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<EpisodeOverlayCandidate>> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_episode_overlay_title_ids(
        &self,
        _library_id: Option<&str>,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        unimplemented!("not read by item badge passes")
    }
    async fn load_episode_media_facts_for_titles(
        &self,
        _title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<OverlayMediaFacts>>> {
        unimplemented!("not read by item badge passes")
    }
    async fn save_episode_overlay_renders(
        &self,
        _renders: &[EpisodeOverlayRender],
    ) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_purgeable_episode_masters(
        &self,
        _after_episode_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        unimplemented!("not read by item badge passes")
    }
    async fn purge_marked_episode_masters(
        &self,
        _episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_plex_collection_lists(&self) -> AppResult<Vec<PlexCollectionList>> {
        unimplemented!("not read by item badge passes")
    }
    async fn set_plex_collection_list(
        &self,
        _subscription_id: &str,
        _enabled: bool,
    ) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_plex_collection_members_for_connections(
        &self,
        _connection_ids: &[String],
    ) -> AppResult<Vec<PlexCollectionMember>> {
        unimplemented!("not read by item badge passes")
    }
    async fn plex_collection_member_summaries(
        &self,
        _subscription_ids: &[String],
    ) -> AppResult<HashMap<String, PlexCollectionMemberSummary>> {
        unimplemented!("not read by item badge passes")
    }
    async fn write_plex_collection_members(
        &self,
        _saved: &[PlexCollectionMember],
        _deleted: &[(String, String, String)],
    ) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
    async fn set_plex_collection_poster(
        &self,
        _subscription_id: &str,
        _enabled: bool,
        _background: Option<&str>,
        _text: Option<&str>,
        _logo: LogoChoice,
    ) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
    async fn set_plex_collection_list_position(
        &self,
        _subscription_id: &str,
        _position: Option<i64>,
    ) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
    async fn set_plex_collection_list_positions(
        &self,
        _positions: &[(String, i64)],
    ) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_plex_collection_slots(&self) -> AppResult<Vec<(String, i64)>> {
        unimplemented!("not read by item badge passes")
    }
    async fn replace_plex_collection_slots(&self, _slots: &[(String, i64)]) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
    async fn list_plex_collection_titles(&self) -> AppResult<Vec<PlexCollectionTitle>> {
        unimplemented!("not read by item badge passes")
    }
    async fn write_plex_collection_titles(
        &self,
        _saved: &[PlexCollectionTitle],
        _deleted: &[(String, String, String)],
    ) -> AppResult<()> {
        unimplemented!("not read by item badge passes")
    }
}

struct Harness {
    _dir: tempfile::TempDir,
    data_dir: PathBuf,
    datastore: StoreDatastore,
    store: Arc<PosterOverlayStore>,
    counting: Arc<CountingStore>,
    overlays: AppPosterOverlayServices,
    server: Arc<FakeServer>,
    plex: Arc<FakePlex>,
    source: Arc<ScriptedItems>,
}

impl Harness {
    async fn new(titles: &[&str]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let data_dir = dir.path().to_path_buf();
        let services = SqliteServices::new(data_dir.join("scryer.db").to_string_lossy())
            .await
            .expect("sqlite services");
        let datastore = services.datastore();
        seed(&datastore, titles).await;
        insert_connection(&datastore, JELLYFIN).await;
        insert_connection(&datastore, SILO).await;
        insert_connection(&datastore, PLEX).await;
        let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
        let counting = Arc::new(CountingStore {
            inner: store.clone(),
            item_reads: Mutex::default(),
            item_saves: AtomicUsize::default(),
            item_writes: AtomicUsize::default(),
            failing_item_writes: Mutex::default(),
        });
        let server = Arc::new(FakeServer::new(&data_dir));
        let plex = Arc::new(FakePlex::default());
        let connections = Arc::new(Connections(
            vec![connection(JELLYFIN), connection(SILO), connection(PLEX)],
            Vec::new(),
        ));
        let overlays = AppPosterOverlayServices::new(
            counting.clone(),
            Arc::new(OverlayEngine::new(&data_dir, Arc::new(NoFetch)).unwrap()),
        )
        .with_jellyfin(connections.clone(), server.clone())
        .with_plex(connections, plex.clone());
        store
            .set_library_config(&library_switches(LIBRARY, true, false))
            .await
            .unwrap();
        let harness = Self {
            _dir: dir,
            data_dir,
            datastore,
            store,
            counting,
            overlays,
            server,
            plex,
            source: Arc::new(ScriptedItems::default()),
        };
        harness.set_push(JELLYFIN, true).await;
        harness
    }

    async fn set_push(&self, connection_id: &str, enabled: bool) {
        self.store
            .set_push_connection(connection_id, enabled)
            .await
            .unwrap();
        self.overlays.forget_push_targets();
    }

    fn pass(&self) -> OverlayPass {
        OverlayPass {
            item_badges: ItemBadges::On(self.source.clone()),
            ..undated_pass()
        }
    }

    /// One pass over `titles`; what it did to season and episode badges.
    async fn run(&self, titles: &[&str]) -> scryer_application::overlays::ItemBadgePassCounts {
        self.overlays
            .process_titles_in(titles.iter().map(|t| t.to_string()).collect(), &self.pass())
            .await
            .items
    }

    async fn rows(&self) -> Vec<ItemArtworkState> {
        let mut rows = self
            .store
            .list_item_states_for_connection(JELLYFIN, None, 100)
            .await
            .unwrap();
        rows.extend(
            self.store
                .list_item_states_for_connection(SILO, None, 100)
                .await
                .unwrap(),
        );
        rows
    }

    /// The `from_now`th season and episode record write from now, counted
    /// from 0, commits nothing.
    fn fail_item_write(&self, from_now: usize) {
        let write = self.counting.item_writes.load(Ordering::SeqCst) + from_now;
        self.counting
            .failing_item_writes
            .lock()
            .unwrap()
            .insert(write);
    }

    async fn plex_row(&self, entity_id: &str) -> Option<ItemArtworkState> {
        self.store
            .list_item_states_for_connection(PLEX, None, 100)
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.entity_id == entity_id)
    }

    fn plex_original(&self, entity_id: &str) -> Option<Vec<u8>> {
        std::fs::read(
            self.data_dir
                .join("overlays")
                .join("item-originals")
                .join(PLEX)
                .join("season")
                .join(entity_id),
        )
        .ok()
    }

    async fn row(&self, entity_id: &str) -> Option<ItemArtworkState> {
        self.rows()
            .await
            .into_iter()
            .find(|row| row.entity_id == entity_id)
    }

    fn original(&self, kind: &str, entity_id: &str) -> Option<Vec<u8>> {
        std::fs::read(
            self.data_dir
                .join("overlays")
                .join("item-originals")
                .join(JELLYFIN)
                .join(kind)
                .join(entity_id),
        )
        .ok()
    }
}

#[tokio::test]
async fn captures_the_original_first_then_skips_until_the_day_changes() {
    let titles = [TITLE, "title-2", "title-3"];
    let h = Harness::new(&titles).await;
    let theirs = season_art(40);
    h.server.show("jf-season-1", Some(theirs.clone()));
    h.server.show("jf-episode-1", Some(card_art(60)));
    h.source.set(plan(vec![
        target(TITLE, ItemArtworkKind::Season, "season-1", 3),
        target("title-2", ItemArtworkKind::Episode, "episode-1", 3),
    ]));

    // First pass: each original is on disk before its badge is uploaded.
    let counts = h.run(&titles).await;
    assert_eq!(counts.badged, 2, "{counts:?}");
    assert_eq!(h.server.uncaptured_uploads.load(Ordering::SeqCst), 0);
    assert_eq!(h.original("season", "season-1"), Some(theirs.clone()));
    assert!(h.original("episode", "episode-1").is_some());
    let shown = h.server.shown("jf-season-1").unwrap();
    assert!(has_marker(&shown));
    let card = test_jpeg::load(&h.server.shown("jf-episode-1").unwrap()).unwrap();
    assert!(card.width() > card.height(), "a title card stays landscape");
    let row = h.row("season-1").await.unwrap();
    assert!(row.has_original() && row.is_badged());
    assert_eq!(row.pushed_tag.as_deref(), Some("tag-2"));

    // One record read and one date read for the whole page.
    let reads = h.counting.item_reads.lock().unwrap().clone();
    assert_eq!(reads.len(), 1);
    let mut read = reads[0].clone();
    read.sort();
    assert_eq!(read, titles.map(String::from));
    assert_eq!(h.source.reads.lock().unwrap().len(), 1);

    // Unchanged state key: no remote call at all.
    let before = h.server.calls();
    let counts = h.run(&titles).await;
    assert_eq!((counts.unchanged, counts.badged), (2, 0), "{counts:?}");
    assert_eq!(h.server.calls(), before);

    // A day later: redrawn over the kept original, which is not read again
    // and not replaced by the badge.
    h.source.set(plan(vec![
        target(TITLE, ItemArtworkKind::Season, "season-1", 2),
        target("title-2", ItemArtworkKind::Episode, "episode-1", 2),
    ]));
    let (_, reads_before, uploads_before) = h.server.calls();
    let counts = h.run(&titles).await;
    assert_eq!(counts.badged, 2, "{counts:?}");
    let (_, reads_after, uploads_after) = h.server.calls();
    assert_eq!(reads_after, reads_before, "our own tag: no image read");
    assert_eq!(uploads_after, uploads_before + 2);
    assert_ne!(h.server.shown("jf-season-1").unwrap(), shown);
    assert_eq!(h.original("season", "season-1"), Some(theirs));
}

#[tokio::test]
async fn never_captures_its_own_upload() {
    let h = Harness::new(&[TITLE]).await;
    let theirs = season_art(40);
    h.server.show("jf-season-1", Some(theirs.clone()));
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-1",
        3,
    )]));
    h.run(&[TITLE]).await;

    // The server re-tags Scryer's badge (a metadata refresh): the image is
    // read, recognised by its marker, and the kept original is drawn on.
    h.server.set("jf-season-1", |item| item.version += 1);
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-1",
        2,
    )]));
    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.badged, counts.changed), (1, 0), "{counts:?}");
    assert_eq!(h.original("season", "season-1"), Some(theirs.clone()));

    // The record is lost while the server shows the badge: the badge is not
    // taken for an original, nothing is uploaded, and the kept file stays.
    h.store
        .write_item_states(
            &[],
            &[(JELLYFIN.into(), ItemArtworkKind::Season, "season-1".into())],
        )
        .await
        .unwrap();
    let uploads = h.server.calls().2;
    let counts = h.run(&[TITLE]).await;
    assert_eq!(counts.skipped, 1, "{counts:?}");
    assert_eq!(h.server.calls().2, uploads);
    assert_eq!(h.original("season", "season-1"), Some(theirs));
    assert_eq!(
        h.row("season-1").await.unwrap().skip_reason.as_deref(),
        Some(reasons::OverlayReason::ItemOriginalUnavailable.code())
    );
}

#[tokio::test]
async fn items_without_a_usable_image_get_no_badge() {
    let h = Harness::new(&[TITLE]).await;
    h.server.show("jf-season-missing", None);
    h.server.show("jf-season-unsupported", Some(season_art(1)));
    h.server
        .set("jf-season-unsupported", |item| item.unsupported = true);
    h.server.show("jf-season-large", Some(season_art(2)));
    h.server
        .set("jf-season-large", |item| item.too_large = true);
    h.server.show("jf-episode-1", Some(card_art(3)));
    // The episode's capture cannot be written: a file stands where its
    // folder would be.
    let blocked = h
        .data_dir
        .join("overlays")
        .join("item-originals")
        .join(JELLYFIN);
    std::fs::create_dir_all(&blocked).unwrap();
    std::fs::write(blocked.join("episode"), b"not a folder").unwrap();
    h.source.set(plan(vec![
        target(TITLE, ItemArtworkKind::Season, "season-missing", 3),
        target(TITLE, ItemArtworkKind::Season, "season-unsupported", 3),
        target(TITLE, ItemArtworkKind::Season, "season-large", 3),
        target(TITLE, ItemArtworkKind::Episode, "episode-1", 3),
    ]));

    let counts = h.run(&[TITLE]).await;
    assert_eq!(
        (
            counts.badged,
            counts.skipped,
            counts.unsupported,
            counts.failed
        ),
        (0, 2, 1, 1),
        "{counts:?}"
    );
    assert_eq!(h.server.calls().2, 0, "nothing uploaded");
    assert!(!has_marker(&h.server.shown("jf-episode-1").unwrap()));
    let reason = |row: Option<ItemArtworkState>| row.unwrap().skip_reason;
    assert_eq!(
        reason(h.row("season-missing").await).as_deref(),
        Some(reasons::OverlayReason::ItemArtworkMissing.code())
    );
    assert_eq!(
        reason(h.row("season-unsupported").await).as_deref(),
        Some(reasons::OverlayReason::ItemArtworkUnsupported.code())
    );
    assert_eq!(
        reason(h.row("season-large").await).as_deref(),
        Some(reasons::OverlayReason::ItemArtworkTooLarge.code())
    );
    let episode = h.row("episode-1").await.unwrap();
    assert!(episode.last_error.is_some() && !episode.has_original());

    // Unchanged: the skipped items are counted again without a call, and
    // the episode, which never changed on the server, loses its record.
    h.source.set(plan(vec![
        target(TITLE, ItemArtworkKind::Season, "season-missing", 3),
        target(TITLE, ItemArtworkKind::Season, "season-unsupported", 3),
        target(TITLE, ItemArtworkKind::Season, "season-large", 3),
    ]));
    let before = h.server.calls();
    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.skipped, counts.unsupported), (2, 1), "{counts:?}");
    assert_eq!(h.server.calls(), before, "no call");
    assert!(h.row("episode-1").await.is_none());
}

#[tokio::test]
async fn an_item_failing_the_same_way_is_written_once() {
    let h = Harness::new(&[TITLE]).await;
    h.server.show("jf-episode-1", Some(card_art(3)));
    // The capture cannot be written: a file stands where its folder would be.
    let blocked = h
        .data_dir
        .join("overlays")
        .join("item-originals")
        .join(JELLYFIN);
    std::fs::create_dir_all(&blocked).unwrap();
    std::fs::write(blocked.join("episode"), b"not a folder").unwrap();
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Episode,
        "episode-1",
        3,
    )]));
    let saved = || h.counting.item_saves.load(Ordering::SeqCst);

    assert_eq!(h.run(&[TITLE]).await.failed, 1);
    let first = h.row("episode-1").await.unwrap();
    assert!(first.last_error.is_some());
    assert_eq!(saved(), 1);

    // Tried again and failing the same way: nothing is written.
    assert_eq!(h.run(&[TITLE]).await.failed, 1);
    assert_eq!(saved(), 1);
    assert_eq!(h.row("episode-1").await.unwrap(), first);

    // Failing another way: the capture is written now, before the upload,
    // and the refused upload once after it.
    std::fs::remove_file(blocked.join("episode")).unwrap();
    h.server.fail_uploads.store(true, Ordering::SeqCst);
    assert_eq!(h.run(&[TITLE]).await.failed, 1);
    assert_eq!(saved(), 3);
    let second = h.row("episode-1").await.unwrap();
    assert_ne!(second.last_error, first.last_error);
    assert!(second.last_error.is_some() && second.has_original());
    assert_eq!(h.run(&[TITLE]).await.failed, 1);
    assert_eq!(saved(), 3);
    assert_eq!(h.row("episode-1").await.unwrap(), second);

    // Recovered: badged, and written once.
    h.server.fail_uploads.store(false, Ordering::SeqCst);
    assert_eq!(h.run(&[TITLE]).await.badged, 1);
    assert_eq!(saved(), 4);
    assert!(h.row("episode-1").await.unwrap().last_error.is_none());
}

#[tokio::test]
async fn a_lost_date_restores_the_original_and_a_failed_restore_keeps_everything() {
    let h = Harness::new(&[TITLE]).await;
    let first = season_art(40);
    let second = season_art(80);
    h.server.show("jf-season-1", Some(first.clone()));
    h.server.show("jf-season-2", Some(second.clone()));
    h.source.set(plan(vec![
        target(TITLE, ItemArtworkKind::Season, "season-1", 3),
        target(TITLE, ItemArtworkKind::Season, "season-2", 3),
    ]));
    assert_eq!(h.run(&[TITLE]).await.badged, 2);

    // Season 2 loses its date while the server refuses uploads: the
    // badge, the record and the captured file all stay.
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-1",
        3,
    )]));
    h.server.fail_uploads.store(true, Ordering::SeqCst);
    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.failed, counts.restored), (1, 0), "{counts:?}");
    assert!(has_marker(&h.server.shown("jf-season-2").unwrap()));
    let row = h.row("season-2").await.unwrap();
    assert!(row.last_error.is_some() && row.has_original());
    assert_eq!(h.original("season", "season-2"), Some(second.clone()));

    // The server is back: the original is shown again, then the record and
    // the file go.
    h.server.fail_uploads.store(false, Ordering::SeqCst);
    let counts = h.run(&[TITLE]).await;
    assert_eq!(counts.restored, 1, "{counts:?}");
    assert_eq!(h.server.shown("jf-season-2"), Some(second));
    assert!(h.row("season-2").await.is_none());
    assert!(h.original("season", "season-2").is_none());
    // Season 1 is untouched.
    assert!(has_marker(&h.server.shown("jf-season-1").unwrap()));
    assert_eq!(h.original("season", "season-1"), Some(first));
}

#[tokio::test]
async fn a_stop_after_the_uploads_leaves_a_row_that_restores_the_original() {
    let h = Harness::new(&[TITLE]).await;
    let theirs = season_art(40);
    h.server.show("jf-season-1", Some(theirs.clone()));
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-1",
        3,
    )]));

    // The page's last write commits nothing, as when Scryer stops after the
    // upload went out.
    h.fail_item_write(1);
    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.badged, counts.failed), (1, 1), "{counts:?}");
    let shown = h.server.shown("jf-season-1").unwrap();
    assert!(has_marker(&shown));
    assert_eq!(h.server.uncaptured_uploads.load(Ordering::SeqCst), 0);
    // The capture was recorded before the upload, with the bytes sent.
    let row = h.row("season-1").await.unwrap();
    assert!(row.has_original() && !row.is_badged() && row.last_error.is_none());
    assert_eq!(row.original_digest, Some(source_digest(&theirs)));
    assert_eq!(row.pushed_bytes_digest, Some(pushed_bytes_digest(&shown)));
    assert_eq!(h.original("season", "season-1"), Some(theirs.clone()));

    // The next pass knows the badge as Scryer's and draws it again from the
    // kept original: the same image, uploaded once, and nothing recaptured.
    let uploads = h.server.calls().2;
    let counts = h.run(&[TITLE]).await;
    assert_eq!(
        (counts.badged, counts.skipped, counts.failed),
        (1, 0, 0),
        "{counts:?}"
    );
    assert_eq!(h.server.calls().2, uploads + 1);
    assert_eq!(h.server.shown("jf-season-1"), Some(shown));
    assert_eq!(h.original("season", "season-1"), Some(theirs.clone()));
    let row = h.row("season-1").await.unwrap();
    assert!(row.has_original() && row.is_badged());

    // The date goes: the original is put back, then the row and the file go.
    h.source.set(ItemBadgePlan::default());
    let counts = h.run(&[TITLE]).await;
    assert_eq!(counts.restored, 1, "{counts:?}");
    assert_eq!(h.server.shown("jf-season-1"), Some(theirs));
    assert!(h.row("season-1").await.is_none());
    assert!(h.original("season", "season-1").is_none());
}

#[tokio::test]
async fn a_capture_that_cannot_be_recorded_uploads_nothing_of_the_page() {
    let h = Harness::new(&[TITLE]).await;
    let first = season_art(40);
    let second = season_art(80);
    h.server.show("jf-season-1", Some(first.clone()));
    h.server.show("jf-season-2", Some(second.clone()));
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-2",
        3,
    )]));
    assert_eq!(h.run(&[TITLE]).await.badged, 1);
    let badged = h.server.shown("jf-season-2").unwrap();

    // Season 1 is captured and season 2 is due a redraw, but the capture's
    // row cannot be written: neither is uploaded.
    h.source.set(plan(vec![
        target(TITLE, ItemArtworkKind::Season, "season-1", 2),
        target(TITLE, ItemArtworkKind::Season, "season-2", 2),
    ]));
    h.fail_item_write(0);
    let uploads = h.server.calls().2;
    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.badged, counts.failed), (0, 2), "{counts:?}");
    assert_eq!(h.server.calls().2, uploads);
    assert_eq!(h.server.shown("jf-season-1"), Some(first.clone()));
    assert_eq!(h.server.shown("jf-season-2"), Some(badged));
    // The page's last write records the capture, its failure, and that no
    // bytes were sent.
    let row = h.row("season-1").await.unwrap();
    assert!(row.has_original() && row.last_error.is_some());
    assert!(row.pushed_bytes_digest.is_none() && !row.is_badged());
    assert_eq!(h.original("season", "season-1"), Some(first.clone()));

    // The next pass badges both, season 1 from the copy kept.
    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.badged, counts.failed), (2, 0), "{counts:?}");
    assert!(has_marker(&h.server.shown("jf-season-1").unwrap()));
    assert_eq!(h.original("season", "season-1"), Some(first));
    assert!(h.row("season-1").await.unwrap().is_badged());
}

#[tokio::test]
async fn a_restore_whose_plex_unlock_failed_is_unlocked_on_the_next_pass() {
    let h = Harness::new(&[TITLE]).await;
    h.set_push(JELLYFIN, false).await;
    h.set_push(PLEX, true).await;
    let theirs = season_art(40);
    h.plex.show("px-season-1", theirs.clone());
    let dated = ItemBadgeTarget {
        connection_id: PLEX.into(),
        provider_item_id: Some("px-season-1".into()),
        ..target(TITLE, ItemArtworkKind::Season, "season-1", 3)
    };
    h.source.set(plan(vec![dated]));
    assert_eq!(h.run(&[TITLE]).await.badged, 1);
    let shown = h.plex.shown("px-season-1");
    assert!(has_marker(&shown.bytes) && shown.locked);

    // The date goes while Plex refuses the unlock: the original is back, the
    // field stays locked, and the row and the kept file stay.
    h.plex.unlock_fails.store(true, Ordering::SeqCst);
    h.source.set(ItemBadgePlan::default());
    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.restored, counts.failed), (0, 1), "{counts:?}");
    let shown = h.plex.shown("px-season-1");
    assert_eq!(shown.bytes, theirs);
    assert!(shown.locked);
    assert_eq!(h.plex.uploads.load(Ordering::SeqCst), 2);
    let row = h.plex_row("season-1").await.unwrap();
    assert!(row.is_badged() && row.has_original() && row.last_error.is_some());
    assert_eq!(h.plex_original("season-1"), Some(theirs.clone()));

    // The next pass sends the original again, without reading what is
    // shown, and finishes the restore with the unlock.
    h.plex.unlock_fails.store(false, Ordering::SeqCst);
    let counts = h.run(&[TITLE]).await;
    assert_eq!(
        (counts.restored, counts.changed, counts.failed),
        (1, 0, 0),
        "{counts:?}"
    );
    let shown = h.plex.shown("px-season-1");
    assert_eq!(shown.bytes, theirs);
    assert!(!shown.locked);
    assert_eq!(h.plex.uploads.load(Ordering::SeqCst), 3);
    assert_eq!(h.plex.unlock_calls.load(Ordering::SeqCst), 2);
    assert!(h.plex_row("season-1").await.is_none());
    assert!(h.plex_original("season-1").is_none());
}

#[tokio::test]
async fn a_lost_date_after_a_refused_upload_sends_nothing() {
    let h = Harness::new(&[TITLE]).await;
    h.set_push(JELLYFIN, false).await;
    h.set_push(PLEX, true).await;
    let theirs = season_art(40);
    h.plex.show("px-season-1", theirs.clone());
    let dated = ItemBadgeTarget {
        connection_id: PLEX.into(),
        provider_item_id: Some("px-season-1".into()),
        ..target(TITLE, ItemArtworkKind::Season, "season-1", 3)
    };

    // The capture is recorded, then Plex refuses the badge: nothing of
    // Scryer's reaches the server.
    h.plex.uploads_too_large.store(true, Ordering::SeqCst);
    h.source.set(plan(vec![dated]));
    assert_eq!(h.run(&[TITLE]).await.failed, 1);
    let row = h.plex_row("season-1").await.unwrap();
    assert!(row.has_original() && !row.is_badged());
    assert!(row.pushed_bytes_digest.is_none());
    assert_eq!(h.plex_original("season-1"), Some(theirs.clone()));
    let shown = h.plex.shown("px-season-1");
    assert_eq!(shown.bytes, theirs);
    assert!(!shown.locked);

    // The date goes: no upload and no unlock; the row and the capture go.
    h.plex.uploads_too_large.store(false, Ordering::SeqCst);
    let uploads = h.plex.uploads.load(Ordering::SeqCst);
    h.source.set(ItemBadgePlan::default());
    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.restored, counts.failed), (0, 0), "{counts:?}");
    assert_eq!(h.plex.uploads.load(Ordering::SeqCst), uploads);
    assert_eq!(h.plex.unlock_calls.load(Ordering::SeqCst), 0);
    assert_eq!(h.plex.shown("px-season-1").bytes, theirs);
    assert!(h.plex_row("season-1").await.is_none());
    assert!(h.plex_original("season-1").is_none());
}

#[tokio::test]
async fn an_image_changed_on_the_server_is_left_alone() {
    let h = Harness::new(&[TITLE]).await;
    h.server.show("jf-season-1", Some(season_art(40)));
    h.server.show("jf-season-2", Some(season_art(50)));
    h.source.set(plan(vec![
        target(TITLE, ItemArtworkKind::Season, "season-1", 3),
        target(TITLE, ItemArtworkKind::Season, "season-2", 3),
    ]));
    h.run(&[TITLE]).await;

    // Someone picks new images for both seasons.
    let picked_1 = season_art(90);
    let picked_2 = season_art(95);
    h.server.show("jf-season-1", Some(picked_1.clone()));
    h.server.show("jf-season-2", Some(picked_2.clone()));
    let uploads = h.server.calls().2;

    // Season 1 is due a redraw and is not uploaded. Season 2 loses its
    // date, and its original goes back over the image picked: removing a
    // badge always restores what was captured.
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-1",
        2,
    )]));
    let counts = h.run(&[TITLE]).await;
    assert_eq!(
        (counts.changed, counts.restored, counts.badged),
        (1, 1, 0),
        "{counts:?}"
    );
    assert_eq!(h.server.calls().2, uploads + 1);
    assert_eq!(h.server.shown("jf-season-1"), Some(picked_1.clone()));
    assert_eq!(h.server.shown("jf-season-2"), Some(season_art(50)));
    assert!(h.original("season", "season-1").is_none());
    assert!(h.original("season", "season-2").is_none());
    let row = h.row("season-1").await.unwrap();
    assert!(row.changed_on_server && !row.has_original());
    assert!(h.row("season-2").await.is_none());
    let uploads = uploads + 1;

    // Later days leave season 1 alone too.
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-1",
        1,
    )]));
    let counts = h.run(&[TITLE]).await;
    assert_eq!(counts.changed, 1, "{counts:?}");
    assert_eq!(h.server.calls().2, uploads);
    assert_eq!(h.server.shown("jf-season-1"), Some(picked_1));
}

#[tokio::test]
async fn a_lost_date_puts_the_original_back_over_any_image_without_reading_it() {
    let h = Harness::new(&[TITLE]).await;
    let originals = [
        season_art(40),
        season_art(50),
        season_art(60),
        season_art(70),
    ];
    let seasons = ["season-1", "season-2", "season-3", "season-4"];
    for (season, original) in seasons.iter().zip(&originals) {
        h.server
            .show(&format!("jf-{season}"), Some(original.clone()));
    }
    h.source.set(plan(
        seasons
            .iter()
            .map(|season| target(TITLE, ItemArtworkKind::Season, season, 3))
            .collect(),
    ));
    assert_eq!(h.run(&[TITLE]).await.badged, 4);

    // Each season then shows something Scryer did not put there: another
    // image, no image, one too large to read, and one in a format Scryer
    // cannot read.
    h.server.show("jf-season-1", Some(season_art(90)));
    h.server.show("jf-season-2", None);
    h.server.set("jf-season-3", |item| item.too_large = true);
    h.server.set("jf-season-4", |item| item.unsupported = true);
    let (_, reads, uploads) = h.server.calls();

    h.source.set(ItemBadgePlan::default());
    let counts = h.run(&[TITLE]).await;
    assert_eq!(
        (counts.restored, counts.changed, counts.failed),
        (4, 0, 0),
        "{counts:?}"
    );
    let (_, reads_after, uploads_after) = h.server.calls();
    assert_eq!(reads_after, reads, "a restore reads no image");
    assert_eq!(uploads_after, uploads + 4);
    for (season, original) in seasons.iter().zip(&originals) {
        assert_eq!(
            h.server.shown(&format!("jf-{season}")).as_ref(),
            Some(original)
        );
        assert!(h.row(season).await.is_none());
        assert!(h.original("season", season).is_none());
    }
}

#[tokio::test]
async fn a_lost_date_on_an_item_gone_from_the_server_forgets_the_row() {
    let h = Harness::new(&[TITLE]).await;
    let theirs = season_art(40);
    h.server.show("jf-season-1", Some(theirs.clone()));
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-1",
        3,
    )]));
    assert_eq!(h.run(&[TITLE]).await.badged, 1);

    // The item is deleted on the server, then the date goes: nothing is
    // uploaded, the row goes and the captured file is not removed.
    h.server.items.lock().unwrap().remove("jf-season-1");
    let uploads = h.server.calls().2;
    h.source.set(ItemBadgePlan::default());
    let counts = h.run(&[TITLE]).await;
    assert_eq!(
        (counts.restored, counts.changed, counts.failed),
        (0, 0, 0),
        "{counts:?}"
    );
    assert_eq!(h.server.calls().2, uploads);
    assert!(h.row("season-1").await.is_none());
    assert_eq!(h.original("season", "season-1"), Some(theirs));
}

#[tokio::test]
async fn turning_push_off_restores_every_original() {
    let h = Harness::new(&[TITLE]).await;
    let theirs = card_art(40);
    h.server.show("jf-episode-1", Some(theirs.clone()));
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Episode,
        "episode-1",
        3,
    )]));
    h.run(&[TITLE]).await;
    assert!(has_marker(&h.server.shown("jf-episode-1").unwrap()));

    h.set_push(JELLYFIN, false).await;
    let summary = h.overlays.reconcile_in(&h.pass()).await.unwrap();
    assert_eq!(summary.items.restored, 1, "{:?}", summary.items);
    assert_eq!(h.server.shown("jf-episode-1"), Some(theirs));
    assert!(h.rows().await.is_empty());
    assert!(h.original("episode", "episode-1").is_none());

    // Idle: nothing left to do.
    let calls = h.server.calls();
    let summary = h.overlays.reconcile_in(&h.pass()).await.unwrap();
    assert!(summary.items.is_quiet(), "{:?}", summary.items);
    assert_eq!(h.server.calls(), calls);
}

#[tokio::test]
async fn a_turned_off_facet_gets_every_original_back_and_no_new_badge() {
    let h = Harness::new(&[TITLE]).await;
    let theirs = card_art(40);
    h.server.show("jf-episode-1", Some(theirs.clone()));
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Episode,
        "episode-1",
        3,
    )]));
    h.run(&[TITLE]).await;
    assert!(has_marker(&h.server.shown("jf-episode-1").unwrap()));

    // The facet goes off while the episode is still dated: its original
    // goes back, and the badge is not drawn again.
    let frozen = OverlayPass {
        excluded_facets: vec![MediaFacet::Series],
        ..h.pass()
    };
    let summary = h.overlays.reconcile_in(&frozen).await.unwrap();
    assert_eq!(
        (summary.items.restored, summary.items.badged),
        (1, 0),
        "{:?}",
        summary.items
    );
    assert_eq!(h.server.shown("jf-episode-1"), Some(theirs));
    assert!(h.rows().await.is_empty());
    assert!(h.original("episode", "episode-1").is_none());

    // Nothing more while it stays off.
    let calls = h.server.calls();
    let summary = h.overlays.reconcile_in(&frozen).await.unwrap();
    assert!(summary.items.is_quiet(), "{:?}", summary.items);
    assert_eq!(h.server.calls(), calls);

    // Back on: the badge is drawn again.
    let summary = h.overlays.reconcile_in(&h.pass()).await.unwrap();
    assert_eq!(summary.items.badged, 1, "{:?}", summary.items);
    assert!(has_marker(&h.server.shown("jf-episode-1").unwrap()));
}

#[tokio::test]
async fn a_title_whose_facet_cannot_be_read_keeps_its_badge_and_gets_no_new_one() {
    for table in ["titles", "libraries"] {
        let h = Harness::new(&[TITLE]).await;
        h.server.show("jf-episode-1", Some(card_art(40)));
        h.source.set(plan(vec![target(
            TITLE,
            ItemArtworkKind::Episode,
            "episode-1",
            3,
        )]));
        h.run(&[TITLE]).await;
        let badged = h.server.shown("jf-episode-1");
        assert!(has_marker(badged.as_ref().unwrap()));
        let rows = format!("{:?}", h.rows().await);
        let calls = h.server.calls();

        // The date moves, then goes away, while the facet cannot be read:
        // neither pass reaches the server or writes a row.
        exec(
            &h.datastore,
            &format!("UPDATE {table} SET facet = 'synthetic-facet'"),
            vec![],
        )
        .await;
        for next in [
            plan(vec![target(
                TITLE,
                ItemArtworkKind::Episode,
                "episode-1",
                2,
            )]),
            plan(vec![]),
        ] {
            h.source.set(next);
            let direct = h.run(&[TITLE]).await;
            assert!(direct.is_quiet(), "{table}: {direct:?}");
            let summary = h.overlays.reconcile_in(&h.pass()).await.unwrap();
            assert!(summary.items.is_quiet(), "{table}: {:?}", summary.items);
        }
        assert_eq!(h.server.calls(), calls, "{table}");
        assert_eq!(h.server.shown("jf-episode-1"), badged, "{table}");
        assert_eq!(format!("{:?}", h.rows().await), rows, "{table}");
        assert!(h.original("episode", "episode-1").is_some(), "{table}");
    }
}

#[tokio::test]
async fn a_silo_episode_is_counted_as_unsupported_without_a_call() {
    let h = Harness::new(&[TITLE]).await;
    h.set_push(JELLYFIN, false).await;
    h.set_push(SILO, true).await;
    h.source.set(ItemBadgePlan {
        targets: Vec::new(),
        dated: vec![ItemBadgeDate {
            title_id: TITLE.into(),
            kind: ItemArtworkKind::Episode,
            entity_id: "episode-1".into(),
            season_number: Some(1),
            countdown: countdown(3),
            state_key: "episode-1:3".into(),
        }],
    });

    let counts = h.run(&[TITLE]).await;
    assert_eq!((counts.unsupported, counts.failed), (1, 0), "{counts:?}");
    assert_eq!(h.server.silo_calls.load(Ordering::SeqCst), 0);
    let row = h.row("episode-1").await.unwrap();
    assert_eq!(row.connection_id, SILO);
    assert_eq!(
        row.skip_reason.as_deref(),
        Some(reasons::OverlayReason::ItemArtworkUnsupported.code())
    );
    let counts = h.store.item_badge_counts().await.unwrap();
    assert!(
        counts
            .iter()
            .any(|row| row.connection_id == SILO && row.unsupported == 1),
        "{counts:?}"
    );

    // Unchanged: counted again, still without a call.
    let counts = h.run(&[TITLE]).await;
    assert_eq!(counts.unsupported, 1, "{counts:?}");
    assert_eq!(h.server.silo_calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_unknown_stored_item_kind_fails_the_counts_instead_of_miscounting() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    insert_connection(&datastore, JELLYFIN).await;
    exec(
        &datastore,
        "INSERT INTO poster_overlay_item_state
            (connection_id, entity_kind, entity_id, title_id, updated_at)
         VALUES ({}, 'chapter', 'chapter-1', 'title-1', {})",
        vec![SqlArg::Text(JELLYFIN.into()), SqlArg::Timestamp(Utc::now())],
    )
    .await;
    let store = PosterOverlayStore::new(datastore);

    let error = store.item_badge_counts().await.unwrap_err();
    assert!(matches!(error, AppError::Repository(_)), "{error:?}");
}

#[tokio::test]
async fn removing_a_captured_original_touches_nothing_else() {
    use scryer_application::overlays::PosterOverlayEngine;

    let dir = tempfile::tempdir().unwrap();
    let engine = OverlayEngine::new(dir.path(), Arc::new(NoFetch)).unwrap();
    let season = ItemArtworkKind::Season;
    for entity in ["season-1", "season-2"] {
        engine
            .store_item_original(JELLYFIN, season, entity, season_art(9))
            .await
            .unwrap();
    }
    engine
        .store_item_original(SILO, season, "season-1", season_art(9))
        .await
        .unwrap();
    engine
        .store_item_original(JELLYFIN, ItemArtworkKind::Episode, "season-1", card_art(9))
        .await
        .unwrap();
    // A file the feature did not write, beside the captures.
    let folder = dir
        .path()
        .join("overlays")
        .join("item-originals")
        .join(JELLYFIN)
        .join("season");
    std::fs::write(folder.join("season-1.keep"), b"unrelated").unwrap();

    engine
        .remove_item_original(JELLYFIN, season, "season-1")
        .await
        .unwrap();
    assert!(
        engine
            .read_item_original(JELLYFIN, season, "season-1")
            .await
            .unwrap()
            .is_none()
    );
    for (connection, kind, entity) in [
        (JELLYFIN, season, "season-2"),
        (SILO, season, "season-1"),
        (JELLYFIN, ItemArtworkKind::Episode, "season-1"),
    ] {
        assert!(
            engine
                .read_item_original(connection, kind, entity)
                .await
                .unwrap()
                .is_some(),
            "{connection} {kind:?} {entity} kept"
        );
    }
    assert!(folder.join("season-1.keep").is_file());
    assert!(folder.is_dir(), "no folder is removed");
    // Removing again is not an error, and an id that is not a plain name is
    // refused before any path is built.
    engine
        .remove_item_original(JELLYFIN, season, "season-1")
        .await
        .unwrap();
    assert!(
        engine
            .remove_item_original(JELLYFIN, season, "../season-2")
            .await
            .is_err()
    );
    assert!(folder.join("season-2").is_file());
}

/// Titles with a dated season or episode, as the lifecycle walk gives
/// them; none has a date of its own. Every title is in [`LIBRARY`].
#[derive(Default)]
struct DatedTitles(Mutex<Vec<String>>);

#[async_trait]
impl PosterOverlayDeletionDates for DatedTitles {
    async fn title_deletion_dates(
        &self,
        _title_ids: &[String],
    ) -> AppResult<HashMap<String, DateTime<Utc>>> {
        Ok(HashMap::new())
    }

    async fn page_deletion_dates(&self, _title_ids: &[String]) -> AppResult<PageDeletionDates> {
        Ok(PageDeletionDates::default())
    }

    /// No title is dated for a page read: the dated seasons and episodes
    /// reach the pass only through the walk.
    async fn dated_titles(&self, _title_ids: &[String]) -> AppResult<HashSet<String>> {
        Ok(HashSet::new())
    }

    async fn dated_title_ids(
        &self,
        library_id: Option<&str>,
        skip_libraries: &[String],
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> AppResult<Vec<(String, String)>> {
        if library_id.is_some_and(|id| id != LIBRARY)
            || skip_libraries.iter().any(|id| id == LIBRARY)
        {
            return Ok(Vec::new());
        }
        let mut ids = self
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|id| after.is_none_or(|(_, after)| id.as_str() > after))
            .cloned()
            .collect::<Vec<_>>();
        ids.sort();
        ids.truncate(limit);
        Ok(ids
            .into_iter()
            .map(|id| ("rule-1".to_string(), id))
            .collect())
    }
}

#[tokio::test]
async fn seasons_and_episodes_are_badged_in_a_library_with_overlays_off() {
    let h = Harness::new(&[TITLE, "title-2"]).await;
    h.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    let season = season_art(40);
    let episode = card_art(60);
    h.server.show("jf-season-1", Some(season.clone()));
    h.server.show("jf-episode-1", Some(episode.clone()));
    h.source.set(plan(vec![
        target(TITLE, ItemArtworkKind::Season, "season-1", 3),
        target("title-2", ItemArtworkKind::Episode, "episode-1", 3),
    ]));
    let dated = Arc::new(DatedTitles::default());
    *dated.0.lock().unwrap() = vec![TITLE.into(), "title-2".into()];
    let pass = OverlayPass {
        deletion_dates: Some(dated.clone()),
        ..h.pass()
    };

    // A library pass finds the dated titles without walking the library.
    let summary = h
        .overlays
        .process_library_titles(LIBRARY, &pass)
        .await
        .unwrap();
    assert_eq!(summary.items.badged, 2, "{:?}", summary.items);
    assert!(has_marker(&h.server.shown("jf-season-1").unwrap()));
    assert!(has_marker(&h.server.shown("jf-episode-1").unwrap()));
    assert_eq!(h.original("season", "season-1"), Some(season.clone()));

    // A full pass keeps them and makes no call.
    let calls = h.server.calls();
    let summary = h.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(
        (summary.items.badged, summary.items.restored),
        (0, 0),
        "{:?}",
        summary.items
    );
    assert_eq!(h.server.calls().2, calls.2, "no upload");

    // The episode's date goes: its title is no longer dated, and the card
    // comes back from its badge record alone.
    h.source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Season,
        "season-1",
        3,
    )]));
    *dated.0.lock().unwrap() = vec![TITLE.into()];
    let summary = h.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(summary.items.restored, 1, "{:?}", summary.items);
    assert_eq!(h.server.shown("jf-episode-1"), Some(episode));
    assert!(has_marker(&h.server.shown("jf-season-1").unwrap()));

    // No rule shows dates any more: everything comes back.
    let off = undated_pass();
    let summary = h.overlays.reconcile_in(&off).await.unwrap();
    assert_eq!(summary.items.restored, 1, "{:?}", summary.items);
    assert_eq!(h.server.shown("jf-season-1"), Some(season));
    assert!(h.rows().await.is_empty());
    assert!(h.original("season", "season-1").is_none());
}

#[tokio::test]
async fn a_library_with_overlays_off_and_no_dates_makes_no_call() {
    let h = Harness::new(&[TITLE]).await;
    h.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    h.server.show("jf-season-1", Some(season_art(40)));
    let pass = OverlayPass {
        deletion_dates: Some(Arc::new(DatedTitles::default())),
        ..h.pass()
    };
    let summary = h.overlays.reconcile_in(&pass).await.unwrap();
    assert!(summary.items.is_quiet(), "{:?}", summary.items);
    assert_eq!(h.server.calls(), (0, 0, 0));
    assert!(h.rows().await.is_empty());
    assert!(h.source.reads.lock().unwrap().is_empty(), "no date read");
    assert!(
        h.counting.item_reads.lock().unwrap().is_empty(),
        "no record read"
    );
}

/// Serves one synthetic still for every episode.
struct StillFetch(Vec<u8>);

#[async_trait]
impl OverlaySourceFetch for StillFetch {
    async fn fetch(&self, _source_url: &str) -> AppResult<Vec<u8>> {
        Ok(self.0.clone())
    }
}

/// `episode-1` of `TITLE`, with a still and a primary 2160p file, so its
/// overlay carries a badge.
async fn seed_episode(datastore: &StoreDatastore) {
    let now = Utc::now();
    exec(
        datastore,
        "INSERT INTO episodes (id, title_id, episode_type, image_url, created_at)
         VALUES ('episode-1', {}, 'standard', 'https://image.tmdb.org/t/p/w300/episode-1.jpg', {})",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now)],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO media_files
            (id, title_id, file_path, size_bytes, resolution, video_width, video_height, created_at)
         VALUES ('file-episode-1', {}, '/badge-fixture/episode-1.mkv', 1, '2160p', 3840, 2160, {})",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now)],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot)
         VALUES ('file-episode-1', 'episode-1', 'primary', '')",
        Vec::new(),
    )
    .await;
}

fn solid_webp(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba([255, 0, 0, 255]));
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::WebP).unwrap();
    out.into_inner()
}

/// `episode-1` in a library with episode overlays on and posters off, its
/// item mapped on a Jellyfin connection with push on that shows its own
/// card, and its master fetched and overlay drawn.
struct EpisodeFixture {
    _dir: tempfile::TempDir,
    data_dir: PathBuf,
    store: Arc<PosterOverlayStore>,
    server: Arc<FakeServer>,
    overlays: AppPosterOverlayServices,
}

async fn episode_fixture() -> EpisodeFixture {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();
    let services = SqliteServices::new(data_dir.join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore, &[TITLE]).await;
    seed_episode(&datastore).await;
    insert_connection(&datastore, JELLYFIN).await;
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    store
        .set_library_config(&library_switches(LIBRARY, false, true))
        .await
        .unwrap();
    store.set_push_connection(JELLYFIN, true).await.unwrap();
    let fetch = Arc::new(StillFetch(card_art(90)));
    let server = Arc::new(FakeServer::new(&data_dir));
    server.show("jf-episode-1", Some(card_art(60)));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(&data_dir, fetch.clone()).unwrap()),
    )
    .with_jellyfin(
        Arc::new(Connections(
            vec![connection(JELLYFIN)],
            vec![MediaServerPlaybackItem {
                connection_id: JELLYFIN.into(),
                entity_kind: MediaServerPlaybackEntityKind::Episode,
                entity_id: "episode-1".into(),
                provider_item_id: "jf-episode-1".into(),
                last_seen_at: Utc::now(),
            }],
        )),
        server.clone(),
    )
    .with_episode_masters(Arc::new(EpisodeMasterEngine::new(&data_dir, fetch)));
    overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    EpisodeFixture {
        _dir: dir,
        data_dir,
        store,
        server,
        overlays,
    }
}

#[tokio::test]
async fn a_pass_asked_for_titles_pushes_their_episode_images_without_a_library_wide_pass() {
    let EpisodeFixture {
        _dir,
        data_dir,
        store,
        server,
        overlays,
    } = episode_fixture().await;
    let overlay = std::fs::read(
        data_dir
            .join("overlays/episodes")
            .join(TITLE)
            .join("episode-1.overlay.webp"),
    )
    .unwrap();
    let reconciled = AtomicBool::new(false);
    let run = || {
        overlays.run_requested_pass(
            async { reconciled.store(true, Ordering::SeqCst) },
            || async { Ok(undated_pass()) },
        )
    };

    // Drawing the overlay asked for a library-wide pass, which the worker
    // runs first; with the connection's push switch off it pushes nothing.
    assert!(overlays.pass_progress().queued);
    store.set_push_connection(JELLYFIN, false).await.unwrap();
    overlays.forget_push_targets();
    overlays.reconcile_in(&undated_pass()).await.unwrap();
    assert!(!overlays.pass_progress().queued);
    store.set_push_connection(JELLYFIN, true).await.unwrap();
    overlays.forget_push_targets();

    // Nothing asked: no pass and no call to the server.
    assert!(run().await.is_none());
    assert_eq!(server.calls(), (0, 0, 0));

    // A scan mapped the title's episode item: its image goes out on the
    // pass asked for, and no library-wide pass runs.
    overlays.request_pass_for_titles(&[TITLE.to_string()]);
    let summary = run().await.expect("the titles asked for are run");
    assert_eq!(summary.items.badged, 1, "{:?}", summary.items);
    assert_eq!(server.shown("jf-episode-1"), Some(overlay));
    assert!(!reconciled.load(Ordering::SeqCst));

    // Taken once: the next wake finds nothing asked.
    let calls = server.calls();
    assert!(run().await.is_none());
    assert_eq!(server.calls(), calls);
    assert!(!reconciled.load(Ordering::SeqCst));

    // A library-wide pass asked for as well covers the titles: it runs
    // instead of them.
    overlays.request_pass_for_titles(&[TITLE.to_string()]);
    overlays.request_pass();
    assert!(run().await.is_none());
    assert!(reconciled.load(Ordering::SeqCst));
    assert_eq!(server.calls(), calls);
}

#[tokio::test]
async fn episode_images_are_sent_as_stored_and_dated_ones_are_drawn_from_the_master() {
    let EpisodeFixture {
        _dir,
        data_dir,
        store,
        server,
        overlays,
    } = episode_fixture().await;
    let files = data_dir.join("overlays/episodes").join(TITLE);
    let overlay = std::fs::read(files.join("episode-1.overlay.webp")).unwrap();
    let master = std::fs::read(files.join("episode-1.master.webp")).unwrap();
    assert!(has_marker(&overlay), "the stored overlay is recognised");
    assert!(!has_marker(&master));
    let run = |item_badges: ItemBadges| {
        let overlays = &overlays;
        async move {
            overlays
                .process_titles_in(
                    vec![TITLE.to_string()],
                    &OverlayPass {
                        item_badges,
                        ..undated_pass()
                    },
                )
                .await
                .items
        }
    };

    // Undated: the stored overlay goes out byte for byte.
    let counts = run(ItemBadges::Off).await;
    assert_eq!(counts.badged, 1, "{counts:?}");
    assert_eq!(server.shown("jf-episode-1"), Some(overlay.clone()));

    // Dated: drawn from the plain master, not from the overlay file, which
    // is replaced here by a solid red image to tell the two apart.
    std::fs::write(files.join("episode-1.overlay.webp"), solid_webp(640, 360)).unwrap();
    let source = Arc::new(ScriptedItems::default());
    source.set(plan(vec![target(
        TITLE,
        ItemArtworkKind::Episode,
        "episode-1",
        3,
    )]));
    let counts = run(ItemBadges::On(source)).await;
    assert_eq!(counts.badged, 1, "{counts:?}");
    let dated = server.shown("jf-episode-1").unwrap();
    assert!(has_marker(&dated));
    assert_ne!(dated, master);
    let drawn = test_jpeg::load(&dated).unwrap().to_rgb8();
    let plain = test_jpeg::load(&master).unwrap().to_rgb8();
    assert_eq!(drawn.dimensions(), plain.dimensions());
    // The middle of the card carries no badge: it is the master's.
    let (x, y) = (drawn.width() / 2, drawn.height() / 2);
    let (a, b) = (drawn.get_pixel(x, y).0, plain.get_pixel(x, y).0);
    assert!(
        a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 12),
        "{a:?} against the master's {b:?}"
    );
    let red = drawn
        .pixels()
        .filter(|p| p.0[0] > 200 && p.0[1] < 40 && p.0[2] < 40)
        .count();
    assert!(
        red < drawn.pixels().len() / 4,
        "drawn from the overlay file"
    );

    // Episode overlays off: the plain master goes back byte for byte, with
    // no marker, and the record is released.
    store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    let counts = run(ItemBadges::Off).await;
    assert_eq!(counts.restored, 1, "{counts:?}");
    assert_eq!(server.shown("jf-episode-1"), Some(master));
    assert!(
        store
            .list_item_states_for_connection(JELLYFIN, None, 10)
            .await
            .unwrap()
            .is_empty()
    );
}
