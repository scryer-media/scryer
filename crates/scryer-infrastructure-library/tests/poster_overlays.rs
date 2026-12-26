//! Poster overlays end to end against a real SQLite datastore and the real
//! renderer: render, skip when unchanged, rebuild on an upgrade, adopt new
//! upstream artwork, refuse an overlaid "original", and revert.

#![cfg(feature = "image-processing")]
// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use image::{ImageFormat, Rgb, RgbImage};
use scryer_application::MediaServerConnectionRepository;
use scryer_application::overlays::{
    AppPosterOverlayServices, Countdowns, DEFAULT_POSTER_TEMPLATE_ID, ItemArtwork, ItemArtworkRead,
    ItemBadges, OverlayPass, OverlayStreamingOriginal, PageDeletionDates, PlexMaintenanceWindow,
    PlexMovieVersion, PlexPosterItem, PlexPosterUpload, PosterCountdownStyle,
    PosterOverlayDeletionDates, PosterOverlayImage, PosterOverlayImageRead,
    PosterOverlayJellyfinClient, PosterOverlayLibraryUpdate, PosterOverlayPlexClient,
    PosterOverlayRepository, PosterOverlayTemplate, PosterPushState, PushImageFormat,
    change_key_countdown, image_content_type, overlay_title_for_proxy_source, reasons,
};
use scryer_application::{
    AppError, AppResult, ImageProxyKind, ImageProxyOwnerType, ImageProxyRegistration,
    ImageProxyRepository, TitleExternalRating, TitleRatingSummary,
};
use scryer_domain::{
    AppPermissionMask, MediaFacet, MediaServerConnection, MediaServerPlaybackEntityKind,
    MediaServerPlaybackItem, MediaServerProvider,
};
use scryer_infrastructure_datastore::postgres::PostgresServices;
use scryer_infrastructure_datastore::{MigrationMode, SqliteServices};
use scryer_infrastructure_library::images::ImageProxyStore;
use scryer_infrastructure_library::media::canonical_tags::replace_title_metadata_ratings_tx;
use scryer_infrastructure_library::overlays::{
    COUNTDOWN_LANDSCAPE_TEMPLATE, COUNTDOWN_TEMPLATE, OverlayEngine, OverlaySourceFetch,
    POSTER_SHIPPED_TEMPLATE, PosterOverlayStore, has_marker, marker_exif, marker_input_hash,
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
const ORIGINAL_POSTER_PATH: &str = "/images/titles/title-1/poster/w250?v=0123456789abcdef";

/// Serves whatever poster the test last set, counting downloads.
#[derive(Default)]
struct ScriptedFetch {
    poster: Mutex<Vec<u8>>,
    fetches: AtomicUsize,
}

impl ScriptedFetch {
    fn serve(&self, bytes: Vec<u8>) {
        *self.poster.lock().unwrap() = bytes;
    }

    fn fetches(&self) -> usize {
        self.fetches.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl OverlaySourceFetch for ScriptedFetch {
    async fn fetch(&self, _source_url: &str) -> AppResult<Vec<u8>> {
        self.fetches.fetch_add(1, Ordering::SeqCst);
        Ok(self.poster.lock().unwrap().clone())
    }
}

fn poster(shade: u8) -> Vec<u8> {
    let image = RgbImage::from_fn(400, 600, |x, y| {
        Rgb([shade, (x % 256) as u8, (y % 256) as u8])
    });
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Jpeg).unwrap();
    out.into_inner()
}

/// A JPEG poster carrying the overlay marker, as another tool's render might.
fn marked_poster(shade: u8, input_hash: &str) -> Vec<u8> {
    let image = RgbImage::from_fn(400, 600, |x, y| {
        Rgb([shade, (x % 256) as u8, (y % 256) as u8])
    });
    let mut out = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90);
    image::ImageEncoder::set_exif_metadata(&mut encoder, marker_exif(input_hash)).unwrap();
    image::ImageEncoder::write_image(
        encoder,
        image.as_raw(),
        400,
        600,
        image::ExtendedColorType::Rgb8,
    )
    .unwrap();
    out
}

async fn exec(datastore: &StoreDatastore, sql: &str, args: Vec<SqlArg>) {
    SqlRuntime::execute_write(datastore, "overlay_fixture", sql, args)
        .await
        .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
}

async fn text(datastore: &StoreDatastore, sql: &str) -> Option<String> {
    SqlRuntime::fetch_optional(datastore.read_exec(), sql, &[])
        .await
        .unwrap()
        .and_then(|row| row.opt_text("value").unwrap())
}

async fn seed(datastore: &StoreDatastore) {
    let now = Utc::now();
    exec(
        datastore,
        "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
         VALUES ({}, 'movie', 'Overlay Fixture', 'overlay-fixture', {}, {})",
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
         VALUES ('root-1', {}, '/overlay-fixture', '/overlay-fixture', {}, {})",
        vec![
            SqlArg::Text(LIBRARY.into()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id, poster_local_path)
         VALUES ({}, 'Fixture', 'movie', {}, {}, 'root-1', {})",
        vec![
            SqlArg::Text(TITLE.into()),
            SqlArg::Timestamp(now),
            SqlArg::Text(LIBRARY.into()),
            SqlArg::Text(ORIGINAL_POSTER_PATH.into()),
        ],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO title_images (id, title_id, provider, kind, source_url, source_etag,
                                   source_format, source_width, source_height, created_at, updated_at)
         VALUES ('image-1', {}, 'tmdb', 'poster', 'https://image.tmdb.org/t/p/w500/a.jpg', 'etag-1',
                 'jpeg', 500, 750, {}, {})",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now), SqlArg::Timestamp(now)],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO title_image_blobs (digest, format, width, height, bytes, created_at, updated_at)
         VALUES ('blake3:0123456789abcdef0000', 'avif', 250, 375, {}, {}, {})",
        vec![SqlArg::OptBytes(Some(vec![0])), SqlArg::Timestamp(now), SqlArg::Timestamp(now)],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO title_image_variants (id, title_image_id, variant_key, blob_digest, created_at, updated_at)
         VALUES ('variant-1', 'image-1', 'w250', 'blake3:0123456789abcdef0000', {}, {})",
        vec![SqlArg::Timestamp(now), SqlArg::Timestamp(now)],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at,
                                  video_width, video_height, audio_codec, audio_channels)
         VALUES ('file-1', {}, '/movies/Fixture/Fixture.mkv', 1, {}, 1920, 1080, 'ac3', 6)",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now)],
    )
    .await;
}

/// A pass as production builds one with nothing dated: no facet left out,
/// no countdown dates, season and episode badges off, and the built-in
/// countdown.
fn plain_pass() -> OverlayPass {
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

/// What a pass over one title did with it.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// Drawn again; the output hash Scryer now serves.
    Rendered(String),
    Unchanged,
    /// Left alone: not in an overlay library, its facet is left out, or it
    /// is gone.
    Skipped,
    NoArtwork,
    Failed,
}

/// One title's overlay state, read the way a pass reads a page of them.
#[async_trait]
trait StateOf {
    async fn state_of(
        &self,
        title_id: &str,
    ) -> AppResult<Option<scryer_application::overlays::PosterOverlayState>>;
}

#[async_trait]
impl StateOf for PosterOverlayStore {
    async fn state_of(
        &self,
        title_id: &str,
    ) -> AppResult<Option<scryer_application::overlays::PosterOverlayState>> {
        Ok(self
            .get_states(&[title_id.to_string()])
            .await?
            .into_iter()
            .next())
    }
}

/// The production entry points the tests drive, read back the way a client
/// sees them.
#[async_trait]
trait Passes {
    /// Run [`plain_pass`] over one title.
    async fn pass_title(&self, title_id: &str) -> Outcome;
    /// The overlaid poster the image route serves for `variant`, or `None`
    /// when it serves the stored original.
    async fn served_image(
        &self,
        title_id: &str,
        variant: &str,
    ) -> AppResult<Option<PosterOverlayImage>>;
}

#[async_trait]
impl Passes for AppPosterOverlayServices {
    async fn pass_title(&self, title_id: &str) -> Outcome {
        let summary = self
            .process_titles_in(vec![title_id.to_string()], &plain_pass())
            .await;
        let seen = summary.rendered
            + summary.unchanged
            + summary.skipped
            + summary.no_artwork
            + summary.failed;
        assert_eq!(seen, 1, "one title, one outcome: {summary:?}");
        if summary.rendered == 1 {
            let read = self
                .image_or_answer(title_id, "w250", None, |etag| Some(etag.to_string()))
                .await
                .unwrap();
            let PosterOverlayImageRead::Answered(etag) = read else {
                panic!("a render is served");
            };
            let hash = etag.strip_prefix("overlay:").expect("an overlay ETag");
            Outcome::Rendered(hash.to_string())
        } else if summary.unchanged == 1 {
            Outcome::Unchanged
        } else if summary.skipped == 1 {
            Outcome::Skipped
        } else if summary.no_artwork == 1 {
            Outcome::NoArtwork
        } else {
            Outcome::Failed
        }
    }

    async fn served_image(
        &self,
        title_id: &str,
        variant: &str,
    ) -> AppResult<Option<PosterOverlayImage>> {
        Ok(
            match self
                .image_or_answer(title_id, variant, None, |_| None::<()>)
                .await?
            {
                PosterOverlayImageRead::Image(image) => Some(image),
                PosterOverlayImageRead::Original | PosterOverlayImageRead::Answered(()) => None,
            },
        )
    }
}

fn rendered_hash(outcome: Outcome) -> String {
    match outcome {
        Outcome::Rendered(output_hash) => output_hash,
        other => panic!("expected a render, got {other:?}"),
    }
}

#[tokio::test]
async fn render_then_rebuild_only_when_inputs_change_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    render_then_rebuild_only_when_inputs_change(services.datastore(), dir.path()).await;
}

/// Same scenario on PostgreSQL. Opt-in like the repository's other engine
/// parity tests: `SCRYER_TEST_POSTGRES_URL` must name a server where the
/// user may create databases; the test migrates a fresh one and drops it.
#[tokio::test]
async fn render_then_rebuild_only_when_inputs_change_postgres() {
    let Some(admin_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
    else {
        eprintln!("skipping PostgreSQL poster overlay test; SCRYER_TEST_POSTGRES_URL is not set");
        return;
    };
    let database = format!("scryer_overlay_{}", uuid::Uuid::new_v4().simple());
    let admin = sqlx::PgPool::connect(&admin_url)
        .await
        .expect("postgres admin");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {database}")))
        .execute(&admin)
        .await
        .expect("create test database");
    let mut url = url::Url::parse(&admin_url).expect("postgres url");
    url.set_path(&format!("/{database}"));
    let dir = tempfile::tempdir().unwrap();
    {
        let services = PostgresServices::new_with_mode(url.as_str(), MigrationMode::Apply)
            .await
            .expect("postgres services");
        render_then_rebuild_only_when_inputs_change(services.datastore(), dir.path()).await;
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE {database} WITH (FORCE)"
    )))
    .execute(&admin)
    .await
    .expect("drop test database");
}

async fn render_then_rebuild_only_when_inputs_change(
    datastore: StoreDatastore,
    data_dir: &std::path::Path,
) {
    seed(&datastore).await;

    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    );
    let poster_path = || text(&datastore, "SELECT poster_local_path AS value FROM titles");

    // Library not enabled: nothing happens and the stored poster is served.
    assert_eq!(overlays.pass_title(TITLE).await, Outcome::Skipped);
    assert!(
        overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(fetch.fetches(), 0);

    // First render.
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    let first = rendered_hash(overlays.pass_title(TITLE).await);
    let served = overlays
        .served_image(TITLE, "w250")
        .await
        .unwrap()
        .expect("overlay served");
    assert_eq!(served.content_type, "image/avif");
    assert_eq!(image_content_type(&served.bytes), Some("image/avif"));
    assert_eq!(served.etag, format!("overlay:{first}"));
    // A revalidation is offered the same ETag and, when it answers, no image
    // is read; when it does not, the same image is served.
    match overlays
        .image_or_answer(TITLE, "w250", None, |etag| Some(etag.to_string()))
        .await
        .unwrap()
    {
        PosterOverlayImageRead::Answered(etag) => assert_eq!(etag, served.etag),
        other => panic!("expected an answer from the ETag, got {other:?}"),
    }
    match overlays
        .image_or_answer(TITLE, "w250", None, |_| None::<()>)
        .await
        .unwrap()
    {
        PosterOverlayImageRead::Image(image) => {
            assert_eq!(image.etag, served.etag);
            assert_eq!(image.bytes, served.bytes);
        }
        other => panic!("expected the overlay, got {other:?}"),
    }
    assert_eq!(
        poster_path().await.as_deref(),
        Some(format!("/images/titles/{TITLE}/poster/w250?v={}", &first[..16]).as_str())
    );
    assert_eq!(fetch.fetches(), 1);
    let state = store.state_of(TITLE).await.unwrap().unwrap();
    let first_original = state.original_hash.clone().unwrap();
    assert!(
        state
            .fields_json
            .unwrap()
            .contains("\"resolution\":\"1080p\"")
    );

    // Same inputs: no render, no download.
    assert_eq!(overlays.pass_title(TITLE).await, Outcome::Unchanged);
    assert_eq!(fetch.fetches(), 1);

    // Upgrade to a 4K Dolby Vision file: rebuilt from the stored original.
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 3840, video_height = 2160,
                video_hdr_format = 'Dolby Vision' WHERE id = 'file-1'",
        vec![],
    )
    .await;
    let upgraded = rendered_hash(overlays.pass_title(TITLE).await);
    assert_ne!(upgraded, first);
    assert_eq!(fetch.fetches(), 1, "the original is reused, not refetched");

    // New upstream artwork: the reconcile pass adopts it as the new original.
    fetch.serve(poster(200));
    exec(
        &datastore,
        "UPDATE title_images SET source_etag = 'etag-2'",
        vec![],
    )
    .await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.rendered, 1);
    assert_eq!(fetch.fetches(), 2);
    let pass = overlays.pass_progress();
    assert!(!pass.running && !pass.queued, "a finished pass is idle");
    assert_eq!((pass.total, pass.processed, pass.rendered), (1, 1, 1));
    let state = store.state_of(TITLE).await.unwrap().unwrap();
    assert_ne!(
        state.original_hash.as_deref(),
        Some(first_original.as_str())
    );

    // A metadata refresh that changes a score rebuilds the poster: ratings
    // are read with the title's other inputs.
    let ratings = TitleRatingSummary {
        rating: Some(7.8),
        rating_sources: vec!["imdb".into()],
        external_ratings: vec![TitleExternalRating {
            source: "imdb".into(),
            value: Some(7.8),
            score: None,
            normalized: 7.8,
            votes: Some(10),
            url: String::new(),
        }],
    };
    SqlRuntime::run_in_transaction(&datastore, "seed_ratings", move |tx| {
        let ratings = ratings.clone();
        Box::pin(async move { replace_title_metadata_ratings_tx(tx, TITLE, &ratings).await })
    })
    .await
    .unwrap();
    let inputs = store.load_inputs(TITLE).await.unwrap().unwrap();
    assert_eq!(inputs.ratings.len(), 1);
    assert_eq!(inputs.ratings[0].value, Some(7.8));
    assert_eq!(
        overlays.reconcile_in(&plain_pass()).await.unwrap().rendered,
        1
    );

    // Genres are read primary first, other tags left out, and a template
    // that names no genre field is not redrawn when they arrive.
    exec(
        &datastore,
        "INSERT INTO title_metadata_tags
            (title_id, tag_key, category, name, confidence, affinity_signals_json, is_adult, is_spoiler, sort_index)
         VALUES
            ('title-1', 'canonical:genre:drama', 'genre', 'Drama', NULL, '[]', 0, 0, 1),
            ('title-1', 'canonical:theme:space', 'theme', 'Space', NULL, '[]', 0, 0, 0),
            ('title-1', 'canonical:genre:science-fiction', 'genre', 'Science Fiction', NULL, '[]', 0, 0, 0)",
        vec![],
    )
    .await;
    let inputs = store.load_inputs(TITLE).await.unwrap().unwrap();
    assert_eq!(
        inputs
            .genres
            .iter()
            .map(|genre| (genre.token.as_str(), genre.name.as_str()))
            .collect::<Vec<_>>(),
        [("science-fiction", "Science Fiction"), ("drama", "Drama")]
    );

    // Title facts: columns, the operator's labels, certifications of the
    // countries a template can name, and public lists the title is on now.
    exec(
        &datastore,
        "UPDATE titles SET network = 'HBO Max', studio = 'A24', language = 'EN', country = 'us'
          WHERE id = 'title-1'",
        vec![],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO title_tag_definitions (id, label) VALUES ('tag-kids', 'kids'), ('tag-attic', 'attic')",
        vec![],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO title_tags (title_id, tag_id, position)
         VALUES ('title-1', 'tag-kids', 0), ('title-1', 'tag-attic', 1)",
        vec![],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO title_content_ratings (title_id, sort_index, country, certifications_json)
         VALUES ('title-1', 0, 'US', '[]'), ('title-1', 1, 'ZZ', '[]'), ('title-1', 2, 'DE', '[]')",
        vec![],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO title_content_certifications
            (title_id, sort_index, position, country, value, source)
         VALUES ('title-1', 0, 0, 'US', '', 'tmdb'), ('title-1', 0, 1, 'US', 'R', 'tmdb'),
                ('title-1', 0, 2, 'US', 'NC-17', 'tmdb'), ('title-1', 1, 0, 'ZZ', 'X', 'tmdb'),
                ('title-1', 2, 0, 'DE', '16', 'tmdb')",
        vec![],
    )
    .await;
    let now = SqlArg::Timestamp(Utc::now());
    exec(
        &datastore,
        "INSERT INTO users (id, username, created_at, updated_at)
         VALUES ('list-owner', 'list-owner', {}, {})",
        vec![now.clone(), now.clone()],
    )
    .await;
    for (id, scope, name) in [
        ("list-public", "public", "IMDb Top 250"),
        ("list-personal", "personal", "My Watchlist"),
        ("list-left", "public", "Trending"),
    ] {
        exec(
            &datastore,
            "INSERT INTO list_subscriptions (id, scope, owner_user_id, provider, source_type,
                                             source_origin, name, mode, interval_seconds,
                                             created_at, updated_at)
             VALUES ({}, {}, 'list-owner', 'imdb', 'chart', 'smg_chart', {}, 'add', 86400, {}, {})",
            vec![
                SqlArg::Text(id.into()),
                SqlArg::Text(scope.into()),
                SqlArg::Text(name.into()),
                now.clone(),
                now.clone(),
            ],
        )
        .await;
        exec(
            &datastore,
            "INSERT INTO list_memberships (subscription_id, item_key, kind, state, title_id,
                                           first_seen_at, last_seen_at, left_at)
             VALUES ({}, 'item-1', 'movie', 'in_library', 'title-1', {}, {}, {})",
            vec![
                SqlArg::Text(id.into()),
                now.clone(),
                now.clone(),
                if id == "list-left" {
                    now.clone()
                } else {
                    SqlArg::OptText(None)
                },
            ],
        )
        .await;
    }
    let facts = store.load_inputs(TITLE).await.unwrap().unwrap().title_facts;
    assert_eq!(facts.network.map(|name| name.name), Some("HBO Max".into()));
    assert_eq!(facts.studio.map(|name| name.token), Some("a24".into()));
    assert_eq!(facts.original_language.as_deref(), Some("en"));
    assert_eq!(facts.country.as_deref(), Some("us"));
    assert_eq!(facts.user_tags, ["kids", "attic"]);
    assert_eq!(facts.lists, ["imdb-top-250"]);
    assert_eq!(
        facts
            .content_ratings
            .iter()
            .map(|(country, rating)| (country.code(), rating.as_str()))
            .collect::<Vec<_>>(),
        [("US", "R"), ("DE", "16")]
    );
    // The series network is the most telling maker; without one, the studio
    // and then the production companies in order decide.
    assert_eq!(
        facts.streaming_original,
        Some(OverlayStreamingOriginal::Hbo)
    );
    exec(
        &datastore,
        "INSERT INTO title_production_companies (title_id, sort_index, name)
         VALUES ('title-1', 0, 'Partner Pictures'), ('title-1', 1, 'Netflix'),
                ('title-1', 2, 'Apple Studios')",
        vec![],
    )
    .await;
    exec(
        &datastore,
        "UPDATE titles SET network = NULL WHERE id = 'title-1'",
        vec![],
    )
    .await;
    let facts = store.load_inputs(TITLE).await.unwrap().unwrap().title_facts;
    assert_eq!(
        facts.streaming_original,
        Some(OverlayStreamingOriginal::Netflix)
    );
    exec(
        &datastore,
        "UPDATE titles SET network = 'HBO Max' WHERE id = 'title-1'",
        vec![],
    )
    .await;

    // The template names none of them: nothing is redrawn.
    assert_eq!(
        overlays.reconcile_in(&plain_pass()).await.unwrap().rendered,
        0
    );
    let state = store.state_of(TITLE).await.unwrap().unwrap();
    let current = state.output_hash.clone().unwrap();

    // An upstream poster carrying our marker is never taken as an original;
    // the last good overlay keeps being served.
    fetch.serve(marked_poster(90, "someone-elses-render"));
    exec(
        &datastore,
        "UPDATE title_images SET source_etag = 'etag-3'",
        vec![],
    )
    .await;
    assert!(matches!(overlays.pass_title(TITLE).await, Outcome::Failed));
    let served = overlays
        .served_image(TITLE, "original")
        .await
        .unwrap()
        .expect("still served");
    assert_eq!(served.etag, format!("overlay:{current}"));
    assert!(
        store
            .state_of(TITLE)
            .await
            .unwrap()
            .unwrap()
            .last_error
            .is_some()
    );

    // Revert: poster and episode overlays off and the stored poster URL
    // restored. The master and rendered copies stay, marked, until
    // housekeeping removes them. A library with only its episode switch on
    // is switched off too.
    let master_path = data_dir
        .join("overlays/masters")
        .join(format!("{TITLE}.avif"));
    store
        .set_library_config(&library_switches(LIBRARY, false, true))
        .await
        .unwrap();
    assert_eq!(overlays.revert_all().await.unwrap(), 1);
    assert!(
        overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(poster_path().await.as_deref(), Some(ORIGINAL_POSTER_PATH));
    assert!(store.state_of(TITLE).await.unwrap().is_some());
    assert!(data_dir.join("overlays/output").join(TITLE).exists());
    let master = std::fs::read(&master_path).expect("master kept until housekeeping");
    assert_eq!(
        image::guess_format(&master).unwrap(),
        image::ImageFormat::Avif
    );
    assert_eq!(overlays.purge_marked_posters().await.unwrap(), 1);
    assert!(store.state_of(TITLE).await.unwrap().is_none());
    assert!(!data_dir.join("overlays/output").join(TITLE).exists());
    assert!(!master_path.exists());
    assert!(
        store
            .list_library_configs()
            .await
            .unwrap()
            .iter()
            .all(|library| !library.enabled && !library.episodes_enabled)
    );
}

/// Deletion dates by title, recording every read. A dated title is in
/// [`LIBRARY`] unless `libraries` says otherwise, and dated by one rule.
#[derive(Default)]
struct ScriptedDates {
    dates: Mutex<HashMap<String, DateTime<Utc>>>,
    libraries: Mutex<HashMap<String, String>>,
    reads: Mutex<Vec<Vec<String>>>,
    walks: AtomicUsize,
    /// Dated titles the day's walk leaves out, as the lifecycle store leaves
    /// out the titles of a turned-off facet. Their dates still read.
    walk_leaves_out: Mutex<HashSet<String>>,
}

#[async_trait]
impl PosterOverlayDeletionDates for ScriptedDates {
    async fn title_deletion_dates(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, DateTime<Utc>>> {
        self.reads.lock().unwrap().push(title_ids.to_vec());
        let dates = self.dates.lock().unwrap();
        Ok(title_ids
            .iter()
            .filter_map(|id| dates.get(id).map(|due| (id.clone(), *due)))
            .collect())
    }

    /// Title dates only, with no rows: the scripted dates are all title
    /// dates.
    async fn page_deletion_dates(&self, title_ids: &[String]) -> AppResult<PageDeletionDates> {
        Ok(PageDeletionDates {
            titles: self.title_deletion_dates(title_ids).await?,
            rows: None,
        })
    }

    async fn dated_titles(&self, title_ids: &[String]) -> AppResult<HashSet<String>> {
        Ok(self
            .title_deletion_dates(title_ids)
            .await?
            .into_keys()
            .collect())
    }

    async fn dated_title_ids(
        &self,
        library_id: Option<&str>,
        skip_libraries: &[String],
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> AppResult<Vec<(String, String)>> {
        self.walks.fetch_add(1, Ordering::SeqCst);
        let libraries = self.libraries.lock().unwrap();
        let library_of = |id: &str| libraries.get(id).map_or(LIBRARY, String::as_str);
        let after = after.map(|(_, id)| id.to_string());
        let left_out = self.walk_leaves_out.lock().unwrap();
        let mut ids = self
            .dates
            .lock()
            .unwrap()
            .keys()
            .filter(|id| !left_out.contains(*id))
            .filter(|id| after.as_deref().is_none_or(|after| id.as_str() > after))
            .filter(|id| library_id.is_none_or(|library| library_of(id) == library))
            .filter(|id| !skip_libraries.iter().any(|skip| skip == library_of(id)))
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

/// A library that chooses no template draws the default poster template.
/// Storing it as it ships draws nothing again; editing it draws its
/// posters again from the stored row.
#[tokio::test]
async fn storing_the_default_poster_template_as_it_ships_redraws_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(dir.path(), fetch.clone()).unwrap()),
    );
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();

    // Drawn before the default is stored, as it ships.
    rendered_hash(overlays.pass_title(TITLE).await);
    let before = store.state_of(TITLE).await.unwrap().unwrap();

    assert_eq!(overlays.ensure_default_templates().await.unwrap(), 1);
    let stored = store
        .get_template(DEFAULT_POSTER_TEMPLATE_ID)
        .await
        .unwrap()
        .expect("the default poster template is stored");
    assert_eq!(stored.svg, POSTER_SHIPPED_TEMPLATE);
    assert_eq!(overlays.pass_title(TITLE).await, Outcome::Unchanged);
    let after = store.state_of(TITLE).await.unwrap().unwrap();
    assert_eq!(after.input_hash, before.input_hash);
    assert_eq!(after.output_hash, before.output_hash);
    assert_eq!(fetch.fetches(), 1);

    // An edit to the stored default is what the library draws.
    store
        .save_template(&PosterOverlayTemplate {
            svg: POSTER_SHIPPED_TEMPLATE.replacen("</svg>", "<!-- edited --></svg>", 1),
            ..stored
        })
        .await
        .unwrap();
    rendered_hash(overlays.pass_title(TITLE).await);
    let edited = store.state_of(TITLE).await.unwrap().unwrap();
    assert_ne!(edited.input_hash, before.input_hash);
}

#[tokio::test]
async fn a_deletion_date_badges_the_poster_until_it_goes_away() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    for (id, name) in [("title-2", "Second"), ("title-3", "Third")] {
        exec(
            &datastore,
            "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             VALUES ({}, {}, 'movie', {}, {}, 'root-1')",
            vec![
                SqlArg::Text(id.into()),
                SqlArg::Text(name.into()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(LIBRARY.into()),
            ],
        )
        .await;
    }
    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(dir.path(), fetch.clone()).unwrap()),
    );
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    let titles = vec![TITLE.to_string(), "title-2".into(), "title-3".into()];
    let dates = Arc::new(ScriptedDates::default());
    // Noon in the local zone, so three days on is three calendar days on.
    let now = chrono::Local::now()
        .date_naive()
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .earliest()
        .unwrap()
        .with_timezone(&Utc);
    let pass = OverlayPass {
        excluded_facets: Vec::new(),
        deletion_dates: Some(dates.clone()),
        now: Some(now),
        ..plain_pass()
    };
    let output_hash = || async {
        store
            .state_of(TITLE)
            .await
            .unwrap()
            .unwrap()
            .output_hash
            .unwrap()
    };

    // No date: the built-in template's quality badges only.
    overlays.process_titles_in(titles.clone(), &pass).await;
    let undated = output_hash().await;
    let reads = dates.reads.lock().unwrap().clone();
    assert_eq!(reads.len(), 1, "one read for the whole page");
    let mut read = reads[0].clone();
    read.sort();
    assert_eq!(read, titles, "every title of the page in it");

    // A date three days out: Scryer's own copy is drawn again with the
    // countdown, keyed like the pushed copy; the other titles are not.
    let state_before = store.state_of(TITLE).await.unwrap().unwrap();
    dates
        .dates
        .lock()
        .unwrap()
        .insert(TITLE.into(), now + Duration::days(3));
    let summary = overlays.process_titles_in(titles.clone(), &pass).await;
    assert_eq!(summary.rendered, 1, "{summary:?}");
    let dated = output_hash().await;
    assert_ne!(dated, undated, "a new ETag");
    let state = store.state_of(TITLE).await.unwrap().unwrap();
    let key = state.input_hash.clone().unwrap();
    let stamp = change_key_countdown(&key).expect("dated");
    assert_eq!(stamp.split('.').nth(1), Some("3"), "{key}");
    let fields = state.fields_json.unwrap();
    assert!(fields.contains("\"lifecycle_days_left\":\"3\""), "{fields}");
    assert_eq!(dates.reads.lock().unwrap().len(), 2);

    // The date goes away: the copy is drawn again without the countdown.
    dates.dates.lock().unwrap().clear();
    let summary = overlays.process_titles_in(titles.clone(), &pass).await;
    assert_eq!(summary.rendered, 1, "{summary:?}");
    assert_ne!(output_hash().await, dated);
    let state = store.state_of(TITLE).await.unwrap().unwrap();
    assert_eq!(state.input_hash, state_before.input_hash);
    let fields = state.fields_json.unwrap();
    assert!(fields.contains("\"lifecycle_days_left\":\"\""), "{fields}");

    // A pass that shows no dates reads none.
    let reads = dates.reads.lock().unwrap().len();
    overlays.process_titles_in(titles, &plain_pass()).await;
    assert_eq!(dates.reads.lock().unwrap().len(), reads);
}

#[tokio::test]
async fn renders_from_the_title_poster_url_when_the_image_cache_is_empty_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    renders_from_the_title_poster_url_when_the_image_cache_is_empty(
        services.datastore(),
        dir.path(),
    )
    .await;
}

#[tokio::test]
async fn renders_from_the_title_poster_url_when_the_image_cache_is_empty_postgres() {
    let Some(admin_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
    else {
        eprintln!("skipping PostgreSQL poster overlay test; SCRYER_TEST_POSTGRES_URL is not set");
        return;
    };
    let database = format!("scryer_overlay_{}", uuid::Uuid::new_v4().simple());
    let admin = sqlx::PgPool::connect(&admin_url)
        .await
        .expect("postgres admin");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {database}")))
        .execute(&admin)
        .await
        .expect("create test database");
    let mut url = url::Url::parse(&admin_url).expect("postgres url");
    url.set_path(&format!("/{database}"));
    let dir = tempfile::tempdir().unwrap();
    {
        let services = PostgresServices::new_with_mode(url.as_str(), MigrationMode::Apply)
            .await
            .expect("postgres services");
        renders_from_the_title_poster_url_when_the_image_cache_is_empty(
            services.datastore(),
            dir.path(),
        )
        .await;
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE {database} WITH (FORCE)"
    )))
    .execute(&admin)
    .await
    .expect("drop test database");
}

/// After a backup restore the image cache (`title_images`) is empty until
/// metadata refreshes it; the title row still names its upstream poster.
async fn renders_from_the_title_poster_url_when_the_image_cache_is_empty(
    datastore: StoreDatastore,
    data_dir: &std::path::Path,
) {
    seed(&datastore).await;
    exec(&datastore, "DELETE FROM title_image_variants", vec![]).await;
    exec(&datastore, "DELETE FROM title_images", vec![]).await;
    exec(
        &datastore,
        "UPDATE titles SET poster_url = 'https://image.tmdb.org/t/p/w500/b.jpg', poster_local_path = NULL",
        vec![],
    )
    .await;

    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(40));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    );
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();

    // A second cut beside the first file, stored as an additional version:
    // its edition comes only from the `{edition-...}` tag in its name, and
    // its role does not matter.
    exec(
        &datastore,
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at,
                                  video_width, video_height, audio_codec, role)
         VALUES ('file-2', {}, '/overlay-fixture/Fixture {edition-Theatrical}.mkv', 10, {},
                 3840, 2160, 'aac', 'additional')",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(Utc::now())],
    )
    .await;

    let rendered = rendered_hash(overlays.pass_title(TITLE).await);
    assert_eq!(fetch.fetches(), 1);
    let fields = store
        .state_of(TITLE)
        .await
        .unwrap()
        .unwrap()
        .fields_json
        .unwrap();
    assert!(fields.contains("\"edition\":\"theatrical\""), "{fields}");
    assert!(
        fields.contains("\"resolution\":\"2160p\""),
        "every file counts for quality, whatever its role: {fields}"
    );
    assert!(
        overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .is_some_and(|image| image_content_type(&image.bytes) == Some("image/avif"))
    );
    let counts = store.status_counts().await.unwrap();
    assert_eq!((counts.rendered, counts.no_artwork), (1, 0));

    // Template previews draw on stored originals from the chosen kind of
    // library, keeping a pinned title while it is usable.
    let pick = |facet: Option<&'static str>, title_id: Option<&'static str>| {
        let store = store.clone();
        async move {
            store
                .preview_posters(facet, title_id, 8)
                .await
                .unwrap()
                .into_iter()
                .map(|poster| (poster.title_id, poster.name))
                .collect::<Vec<_>>()
        }
    };
    let fixture = vec![(TITLE.to_string(), "Fixture".to_string())];
    assert_eq!(pick(Some("movie"), None).await, fixture);
    assert_eq!(pick(None, None).await, fixture);
    assert!(pick(Some("series"), None).await.is_empty());
    assert_eq!(
        pick(Some("series"), Some(TITLE)).await,
        fixture,
        "a pinned title is kept"
    );
    assert_eq!(
        pick(Some("movie"), Some("no-such-title")).await,
        fixture,
        "an unusable pin falls back to a random poster"
    );
    // A title whose facet cannot be read is in no preview, pinned or not.
    let set_facet = |facet: &'static str| {
        exec(
            &datastore,
            "UPDATE titles SET facet = {} WHERE id = {}",
            vec![SqlArg::Text(facet.into()), SqlArg::Text(TITLE.into())],
        )
    };
    set_facet("synthetic-facet").await;
    assert!(pick(None, None).await.is_empty());
    assert!(pick(None, Some(TITLE)).await.is_empty());
    for pinned in [None, Some(TITLE)] {
        assert!(
            store
                .preview_library_posters(None, pinned, 8)
                .await
                .unwrap()
                .is_empty()
        );
    }
    set_facet("movie").await;

    // The catalog reaches posters through the image proxy: register the
    // title's poster exactly as the GraphQL mapper does, then follow its
    // token back to the overlay the media route serves.
    let proxy = ImageProxyStore::new(datastore.clone());
    let register = |owner_type: ImageProxyOwnerType, kind: ImageProxyKind| {
        proxy.register_image_source(ImageProxyRegistration {
            upstream_url: Some("https://image.tmdb.org/t/p/w500/b.jpg".into()),
            owner_type: Some(owner_type),
            owner_id: Some(TITLE.into()),
            image_kind: kind,
            default_variant: "w250".into(),
        })
    };
    let token_of = |url: String| url.split('/').rev().nth(1).unwrap().to_string();
    let poster_token = token_of(register(ImageProxyOwnerType::Title, ImageProxyKind::Poster));
    let fanart_token = token_of(register(ImageProxyOwnerType::Title, ImageProxyKind::Fanart));
    let movie_token = token_of(register(ImageProxyOwnerType::Movie, ImageProxyKind::Poster));
    proxy.flush_image_proxy_sources().await.unwrap();
    proxy.clear_image_proxy_memory();
    let source = proxy
        .get_image_proxy_source(&poster_token)
        .await
        .unwrap()
        .expect("registered source persists");
    let title_id = overlay_title_for_proxy_source(&source).expect("title poster token");
    assert_eq!(title_id, TITLE);
    assert!(
        overlays
            .served_image(title_id, "w250")
            .await
            .unwrap()
            .is_some_and(|image| image_content_type(&image.bytes) == Some("image/avif"))
    );
    for other in [fanart_token, movie_token] {
        let source = proxy.get_image_proxy_source(&other).await.unwrap().unwrap();
        assert_eq!(overlay_title_for_proxy_source(&source), None);
    }

    // No artwork anywhere: reported as such, not silently skipped, and the
    // last good overlay keeps being served.
    exec(&datastore, "UPDATE titles SET poster_url = NULL", vec![]).await;
    assert_eq!(overlays.pass_title(TITLE).await, Outcome::NoArtwork);
    assert_eq!(store.status_counts().await.unwrap().no_artwork, 1);
    assert!(
        overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .is_some()
    );

    // A local path is not a download source.
    exec(
        &datastore,
        "UPDATE titles SET poster_url = '/images/titles/title-1/poster/w250'",
        vec![],
    )
    .await;
    assert_eq!(overlays.pass_title(TITLE).await, Outcome::NoArtwork);

    // Revert with no cached image to point back at: the overlay path is
    // cleared so the catalog falls back to the upstream poster.
    assert_eq!(overlays.revert_all().await.unwrap(), 1);
    let local_path = text(&datastore, "SELECT poster_local_path AS value FROM titles").await;
    assert_eq!(
        local_path, None,
        "overlay path {rendered} must not survive revert"
    );
}

// ── Plex push ─────────────────────────────────────────────────────────────

const PLEX_CONNECTION: &str = "plex-1";
const PLEX_ITEM: &str = "4242";

/// One Plex item held in memory: its selected poster, a thumb path that
/// changes whenever the poster does, and whether the field is locked.
#[derive(Default)]
struct FakePlexItem {
    poster: Vec<u8>,
    version: u32,
    locked: bool,
    uploads: usize,
}

#[derive(Default)]
struct FakePlex {
    item: Mutex<FakePlexItem>,
    maintenance: Mutex<Option<PlexMaintenanceWindow>>,
    /// Image types refused as unsupported, as a 415 is classified.
    refused: Mutex<Vec<&'static str>>,
    /// The type of every upload attempt, refused ones included.
    attempts: Mutex<Vec<&'static str>>,
    /// Reading the selected poster fails.
    unreadable: std::sync::atomic::AtomicBool,
    /// Locking the poster field fails; unlocking still works.
    lock_fails: std::sync::atomic::AtomicBool,
    /// Lock calls made, failed ones included.
    lock_calls: std::sync::atomic::AtomicUsize,
    /// Unlocking the poster field fails.
    unlock_fails: std::sync::atomic::AtomicBool,
    /// Unlock calls made, failed ones included.
    unlock_calls: std::sync::atomic::AtomicUsize,
    /// Reads of the selected poster, failed ones included.
    poster_reads: std::sync::atomic::AtomicUsize,
    /// Uploads fail as a dropped connection does.
    upload_fails: std::sync::atomic::AtomicBool,
}

impl FakePlex {
    /// Someone selects another poster in Plex.
    fn select(&self, poster: Vec<u8>) {
        let mut item = self.item.lock().unwrap();
        item.poster = poster;
        item.version += 1;
    }

    fn snapshot(&self) -> (Vec<u8>, bool, usize) {
        let item = self.item.lock().unwrap();
        (item.poster.clone(), item.locked, item.uploads)
    }

    fn plex_item(&self) -> PlexPosterItem {
        let item = self.item.lock().unwrap();
        PlexPosterItem {
            rating_key: PLEX_ITEM.into(),
            item_type: "movie".into(),
            section_id: "1".into(),
            thumb: Some(format!(
                "/library/metadata/{PLEX_ITEM}/thumb/{}",
                item.version
            )),
            thumb_locked: item.locked,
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
        Ok((rating_key == PLEX_ITEM).then(|| self.plex_item()))
    }

    async fn current_poster(
        &self,
        _connection: &MediaServerConnection,
        _item: &PlexPosterItem,
    ) -> AppResult<Option<Vec<u8>>> {
        self.poster_reads.fetch_add(1, Ordering::SeqCst);
        if self.unreadable.load(Ordering::SeqCst) {
            return Err(AppError::Repository(
                "Plex could not send the poster".into(),
            ));
        }
        Ok(Some(self.item.lock().unwrap().poster.clone()))
    }

    async fn upload_poster(
        &self,
        _connection: &MediaServerConnection,
        _item: &PlexPosterItem,
        image: Vec<u8>,
    ) -> AppResult<PlexPosterUpload> {
        let content_type = image_content_type(&image).unwrap_or("unknown");
        self.attempts.lock().unwrap().push(content_type);
        if self.upload_fails.load(Ordering::SeqCst) {
            return Err(AppError::Repository("Plex closed the connection".into()));
        }
        if self.refused.lock().unwrap().contains(&content_type) {
            return Err(AppError::validation_refused(
                reasons::PUSH_FORMAT_UNSUPPORTED,
                "Plex does not take this image format",
            ));
        }
        {
            let mut item = self.item.lock().unwrap();
            item.poster = image;
            item.version += 1;
            item.uploads += 1;
        }
        Ok(PlexPosterUpload::Shown(self.plex_item()))
    }

    async fn maintenance_window(
        &self,
        _connection: &MediaServerConnection,
    ) -> AppResult<Option<PlexMaintenanceWindow>> {
        Ok(*self.maintenance.lock().unwrap())
    }

    async fn find_movie_versions(
        &self,
        _connection: &MediaServerConnection,
        _title: &str,
        _tmdb_id: &str,
    ) -> AppResult<Vec<PlexMovieVersion>> {
        Ok(Vec::new())
    }

    async fn set_poster_locked(
        &self,
        _connection: &MediaServerConnection,
        _item: &PlexPosterItem,
        locked: bool,
    ) -> AppResult<()> {
        if locked {
            self.lock_calls.fetch_add(1, Ordering::SeqCst);
        } else {
            self.unlock_calls.fetch_add(1, Ordering::SeqCst);
        }
        if locked && self.lock_fails.load(Ordering::SeqCst) {
            return Err(AppError::Repository(
                "Plex could not lock the poster".into(),
            ));
        }
        if !locked && self.unlock_fails.load(Ordering::SeqCst) {
            return Err(AppError::Repository(
                "Plex could not unlock the poster".into(),
            ));
        }
        self.item.lock().unwrap().locked = locked;
        Ok(())
    }
}

#[tokio::test]
async fn a_refused_format_steps_to_the_next_and_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let now = Utc::now();
    exec(
        &datastore,
        "INSERT INTO media_server_connections (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ({}, 'plex', 'Plex', 'http://plex.local:32400', {}, {})",
        vec![
            SqlArg::Text(PLEX_CONNECTION.into()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;
    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let plex = Arc::new(FakePlex::default());
    plex.select(poster(77));
    plex.refused.lock().unwrap().push("image/webp");
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let services_for = |plex: Arc<FakePlex>| {
        AppPosterOverlayServices::new(
            store.clone(),
            Arc::new(OverlayEngine::new(dir.path(), fetch.clone()).unwrap()),
        )
        .with_plex(Arc::new(FakeConnections { mapped: true }), plex)
    };
    let overlays = services_for(plex.clone());
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    set_push(&store, &overlays, PLEX_CONNECTION, true).await;

    // WebP is refused, so the same pass sends PNG once.
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, summary.push.failed), (1, 0));
    assert_eq!(
        *plex.attempts.lock().unwrap(),
        vec!["image/webp", "image/png"]
    );
    let (shown, locked, _) = plex.snapshot();
    assert_eq!(image_content_type(&shown), Some("image/png"));
    assert!(has_marker(&shown) && locked);
    let records = push_records(&store, PLEX_CONNECTION).await;
    assert_eq!(records[0].pushed_format, Some(PushImageFormat::Png));
    let connections = store.list_push_connections().await.unwrap();
    assert_eq!(connections[0].format, Some(PushImageFormat::Png));

    // A later push on a fresh service starts from the remembered format.
    plex.attempts.lock().unwrap().clear();
    let overlays = services_for(plex.clone());
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 3840, video_height = 2160 WHERE id = 'file-1'",
        vec![],
    )
    .await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(*plex.attempts.lock().unwrap(), vec!["image/png"]);

    // A server that refuses PNG too fails the title; no JPEG is sent.
    plex.attempts.lock().unwrap().clear();
    plex.refused.lock().unwrap().push("image/png");
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 1280, video_height = 720 WHERE id = 'file-1'",
        vec![],
    )
    .await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, summary.push.failed), (0, 1));
    assert_eq!(*plex.attempts.lock().unwrap(), vec!["image/png"]);
    let (shown, _, _) = plex.snapshot();
    assert_eq!(image_content_type(&shown), Some("image/png"));
}

/// One enabled Plex connection; with `mapped`, the title is matched to
/// `PLEX_ITEM`, as the catalog scan does for a title with one Plex item.
struct FakeConnections {
    mapped: bool,
}

fn plex_connection() -> MediaServerConnection {
    MediaServerConnection {
        id: PLEX_CONNECTION.into(),
        provider: MediaServerProvider::Plex,
        display_name: "Plex".into(),
        base_url: "http://plex.local:32400".into(),
        external_url: None,
        enabled: true,
        login_enabled: false,
        linking_enabled: false,
        auto_add_enabled: false,
        default_app_permissions: AppPermissionMask::default(),
        default_library_grants: Vec::new(),
        machine_id: Some("machine".into()),
        api_key: Some("token".into()),
        emby_server_id: None,
        emby_connect_enabled: false,
        silo_api_url: None,
        silo_server_id: None,
        path_mappings: Vec::new(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

#[async_trait]
impl MediaServerConnectionRepository for FakeConnections {
    async fn list(
        &self,
        _provider: Option<MediaServerProvider>,
    ) -> AppResult<Vec<MediaServerConnection>> {
        Ok(vec![plex_connection()])
    }
    async fn get_by_id(&self, _id: &str) -> AppResult<Option<MediaServerConnection>> {
        Ok(Some(plex_connection()))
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
        Ok(entities
            .iter()
            .filter(|(entity_kind, entity_id)| {
                self.mapped
                    && *entity_kind == MediaServerPlaybackEntityKind::Title
                    && entity_id == TITLE
            })
            .map(|(entity_kind, entity_id)| MediaServerPlaybackItem {
                connection_id: PLEX_CONNECTION.into(),
                entity_kind: *entity_kind,
                entity_id: entity_id.clone(),
                provider_item_id: PLEX_ITEM.into(),
                last_seen_at: Utc::now(),
            })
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

/// Flip one connection's push switch, as the settings mutation does.
async fn set_push(
    store: &PosterOverlayStore,
    overlays: &AppPosterOverlayServices,
    connection_id: &str,
    enabled: bool,
) {
    store
        .set_push_connection(connection_id, enabled)
        .await
        .unwrap();
    overlays.forget_push_targets();
}

/// `(pushed, changed, failed)` for one connection.
async fn push_totals(store: &PosterOverlayStore, connection_id: &str) -> (i64, i64, i64) {
    store
        .push_counts()
        .await
        .unwrap()
        .into_iter()
        .find(|counts| counts.connection_id == connection_id)
        .map_or((0, 0, 0), |counts| {
            (counts.pushed, counts.changed, counts.failed)
        })
}

/// The push records of `TITLE` on one connection.
async fn push_records(store: &PosterOverlayStore, connection_id: &str) -> Vec<PosterPushState> {
    store
        .list_push_states_for_titles(&[TITLE.to_string()])
        .await
        .unwrap()
        .into_iter()
        .filter(|state| state.connection_id == connection_id)
        .collect()
}

#[tokio::test]
async fn pushes_to_plex_only_on_change_and_respects_posters_changed_there_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    pushes_to_plex_only_on_change_and_respects_posters_changed_there(
        services.datastore(),
        dir.path(),
    )
    .await;
}

#[tokio::test]
async fn pushes_to_plex_only_on_change_and_respects_posters_changed_there_postgres() {
    let Some(admin_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
    else {
        eprintln!("skipping PostgreSQL Plex push test; SCRYER_TEST_POSTGRES_URL is not set");
        return;
    };
    let database = format!("scryer_overlay_{}", uuid::Uuid::new_v4().simple());
    let admin = sqlx::PgPool::connect(&admin_url)
        .await
        .expect("postgres admin");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {database}")))
        .execute(&admin)
        .await
        .expect("create test database");
    let mut url = url::Url::parse(&admin_url).expect("postgres url");
    url.set_path(&format!("/{database}"));
    let dir = tempfile::tempdir().unwrap();
    {
        let services = PostgresServices::new_with_mode(url.as_str(), MigrationMode::Apply)
            .await
            .expect("postgres services");
        pushes_to_plex_only_on_change_and_respects_posters_changed_there(
            services.datastore(),
            dir.path(),
        )
        .await;
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE {database} WITH (FORCE)"
    )))
    .execute(&admin)
    .await
    .expect("drop test database");
}

async fn pushes_to_plex_only_on_change_and_respects_posters_changed_there(
    datastore: StoreDatastore,
    data_dir: &std::path::Path,
) {
    seed(&datastore).await;
    let now = Utc::now();
    exec(
        &datastore,
        "INSERT INTO media_server_connections (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ({}, 'plex', 'Plex', 'http://plex.local:32400', {}, {})",
        vec![
            SqlArg::Text(PLEX_CONNECTION.into()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;

    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let plex = Arc::new(FakePlex::default());
    plex.select(poster(77));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    )
    .with_plex(Arc::new(FakeConnections { mapped: true }), plex.clone());
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();

    // Push off: rendering never touches Plex.
    rendered_hash(overlays.pass_title(TITLE).await);
    assert_eq!(plex.snapshot().2, 0);

    // Push on: the overlay is uploaded and locked.
    set_push(&store, &overlays, PLEX_CONNECTION, true).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 1);
    let (shown, locked, uploads) = plex.snapshot();
    assert!(has_marker(&shown) && locked);
    assert_eq!(uploads, 1);
    assert_eq!(plex.lock_calls.load(Ordering::SeqCst), 1);
    assert_eq!(push_totals(&store, PLEX_CONNECTION).await, (1, 0, 0));

    // Nothing changed: no upload, and no write.
    let before = push_records(&store, PLEX_CONNECTION).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, summary.push.unchanged), (0, 1));
    assert_eq!(plex.snapshot().2, 1);
    assert_eq!(push_records(&store, PLEX_CONNECTION).await, before);

    // An upgrade during Plex's maintenance hours re-renders, but the upload
    // waits for the window to end.
    let hour = chrono::Timelike::hour(&chrono::Local::now().time());
    *plex.maintenance.lock().unwrap() = Some(PlexMaintenanceWindow {
        start_hour: hour,
        // Two hours from the current one, so crossing an hour boundary
        // mid-test still lands inside the window.
        end_hour: (hour + 2) % 24,
    });
    // A fresh service: maintenance hours are cached for ten minutes.
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    )
    .with_plex(Arc::new(FakeConnections { mapped: true }), plex.clone());
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 3840, video_height = 2160 WHERE id = 'file-1'",
        vec![],
    )
    .await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.rendered, summary.push.deferred), (1, 1));
    assert_eq!(plex.snapshot().2, 1);

    // After the window, the next pass uploads it.
    *plex.maintenance.lock().unwrap() = None;
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    )
    .with_plex(Arc::new(FakeConnections { mapped: true }), plex.clone());
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(plex.snapshot().2, 2);
    // The read-back after the upload shows the poster still locked, so it
    // is not locked again.
    assert_eq!(plex.lock_calls.load(Ordering::SeqCst), 1);
    let pushed = plex.snapshot().0;
    assert_eq!(image_content_type(&pushed), Some("image/webp"));

    // Someone picks another poster in Plex: Scryer leaves it alone, even
    // when its own overlay changes. Plex is not asked until there is a new
    // overlay to upload.
    let chosen = poster(200);
    plex.select(chosen.clone());
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(
        (summary.push.changed_on_server, summary.push.unchanged),
        (0, 1)
    );
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 1280, video_height = 720 WHERE id = 'file-1'",
        vec![],
    )
    .await;
    rendered_hash(overlays.pass_title(TITLE).await);
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    let (shown, _, uploads) = plex.snapshot();
    assert_eq!((shown, uploads), (chosen.clone(), 2));
    assert_eq!(push_totals(&store, PLEX_CONNECTION).await, (0, 1, 0));

    // Selecting Scryer's poster in Plex again does not hand the item back by
    // itself, but switching push off then puts the original back.
    plex.select(pushed);
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(plex.snapshot().2, 2);
    set_push(&store, &overlays, PLEX_CONNECTION, false).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    let (shown, locked, uploads) = plex.snapshot();
    assert!(!has_marker(&shown) && !locked);
    assert_eq!(uploads, 3);
    assert!(push_records(&store, PLEX_CONNECTION).await.is_empty());

    // Switched on again, then off: the overlay goes up, and the original
    // comes back with the record gone.
    set_push(&store, &overlays, PLEX_CONNECTION, true).await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(has_marker(&plex.snapshot().0));
    set_push(&store, &overlays, PLEX_CONNECTION, false).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    let (shown, locked, _) = plex.snapshot();
    assert!(!has_marker(&shown) && !locked);
    assert!(push_records(&store, PLEX_CONNECTION).await.is_empty());

    // A poster changed in Plex is not replaced by the restore either.
    set_push(&store, &overlays, PLEX_CONNECTION, true).await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    plex.select(chosen.clone());
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(plex.snapshot().0, chosen);
    assert!(push_records(&store, PLEX_CONNECTION).await.is_empty());
}

// ── Plex: a movie with several versions ──────────────────────────────────

/// Plex items keyed by ratingKey, and the versions a title search finds.
#[derive(Default)]
struct FakeVersionedPlex {
    items: Mutex<HashMap<String, FakePlexItem>>,
    versions: Mutex<Vec<PlexMovieVersion>>,
}

impl FakeVersionedPlex {
    fn add_version(&self, rating_key: &str, edition: &str, file: &str) {
        self.add(rating_key, Some(edition), file);
    }

    fn add(&self, rating_key: &str, edition: Option<&str>, file: &str) {
        self.items
            .lock()
            .unwrap()
            .insert(rating_key.into(), FakePlexItem::default());
        self.versions.lock().unwrap().push(PlexMovieVersion {
            item: PlexPosterItem {
                rating_key: rating_key.into(),
                item_type: "movie".into(),
                section_id: "1".into(),
                thumb: None,
                thumb_locked: false,
            },
            edition_title: edition.map(Into::into),
            files: vec![file.into()],
        });
    }

    fn poster(&self, rating_key: &str) -> (Vec<u8>, bool, usize) {
        let items = self.items.lock().unwrap();
        let item = &items[rating_key];
        (item.poster.clone(), item.locked, item.uploads)
    }
}

#[async_trait]
impl PosterOverlayPlexClient for FakeVersionedPlex {
    async fn item(
        &self,
        _connection: &MediaServerConnection,
        rating_key: &str,
    ) -> AppResult<Option<PlexPosterItem>> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .get(rating_key)
            .map(|item| PlexPosterItem {
                rating_key: rating_key.into(),
                item_type: "movie".into(),
                section_id: "1".into(),
                thumb: Some(format!(
                    "/library/metadata/{rating_key}/thumb/{}",
                    item.version
                )),
                thumb_locked: item.locked,
            }))
    }

    async fn find_movie_versions(
        &self,
        _connection: &MediaServerConnection,
        title: &str,
        tmdb_id: &str,
    ) -> AppResult<Vec<PlexMovieVersion>> {
        assert_eq!((title, tmdb_id), ("Fixture", "679"));
        Ok(self.versions.lock().unwrap().clone())
    }

    async fn current_poster(
        &self,
        _connection: &MediaServerConnection,
        item: &PlexPosterItem,
    ) -> AppResult<Option<Vec<u8>>> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .get(&item.rating_key)
            .map(|item| item.poster.clone()))
    }

    async fn upload_poster(
        &self,
        _connection: &MediaServerConnection,
        item: &PlexPosterItem,
        image: Vec<u8>,
    ) -> AppResult<PlexPosterUpload> {
        let mut items = self.items.lock().unwrap();
        let rating_key = item.rating_key.clone();
        let stored = items.get_mut(&rating_key).unwrap();
        stored.poster = image;
        stored.version += 1;
        stored.uploads += 1;
        Ok(PlexPosterUpload::Shown(PlexPosterItem {
            thumb: Some(format!(
                "/library/metadata/{rating_key}/thumb/{}",
                stored.version
            )),
            thumb_locked: stored.locked,
            ..item.clone()
        }))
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
        self.items
            .lock()
            .unwrap()
            .get_mut(&item.rating_key)
            .unwrap()
            .locked = locked;
        Ok(())
    }
}

#[tokio::test]
async fn each_version_of_a_movie_gets_its_own_poster_in_plex_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    each_version_of_a_movie_gets_its_own_poster_in_plex(services.datastore(), dir.path()).await;
}

#[tokio::test]
async fn each_version_of_a_movie_gets_its_own_poster_in_plex_postgres() {
    let Some(admin_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
    else {
        eprintln!("skipping PostgreSQL Plex versions test; SCRYER_TEST_POSTGRES_URL is not set");
        return;
    };
    let database = format!("scryer_overlay_{}", uuid::Uuid::new_v4().simple());
    let admin = sqlx::PgPool::connect(&admin_url)
        .await
        .expect("postgres admin");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {database}")))
        .execute(&admin)
        .await
        .expect("create test database");
    let mut url = url::Url::parse(&admin_url).expect("postgres url");
    url.set_path(&format!("/{database}"));
    let dir = tempfile::tempdir().unwrap();
    {
        let services = PostgresServices::new_with_mode(url.as_str(), MigrationMode::Apply)
            .await
            .expect("postgres services");
        each_version_of_a_movie_gets_its_own_poster_in_plex(services.datastore(), dir.path()).await;
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE {database} WITH (FORCE)"
    )))
    .execute(&admin)
    .await
    .expect("drop test database");
}

async fn each_version_of_a_movie_gets_its_own_poster_in_plex(
    datastore: StoreDatastore,
    data_dir: &std::path::Path,
) {
    seed(&datastore).await;
    let now = Utc::now();
    exec(
        &datastore,
        "INSERT INTO media_server_connections (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ({}, 'plex', 'Plex', 'http://plex.local:32400', {}, {})",
        vec![
            SqlArg::Text(PLEX_CONNECTION.into()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO title_external_ids (id, title_id, source, external_id, created_at)
         VALUES ('ext-1', {}, 'tmdb', '679', {})",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now)],
    )
    .await;
    // Two versions: a 1080p theatrical cut and a 4K special edition, each
    // named with its edition tag.
    exec(
        &datastore,
        "UPDATE media_files SET file_path = '/movies/Fixture/Fixture {edition-Theatrical Cut}.mkv'
          WHERE id = 'file-1'",
        vec![],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at,
                                  video_width, video_height, audio_codec, audio_channels)
         VALUES ('file-2', {}, '/movies/Fixture/Fixture {edition-Special Edition}.mkv', 1, {},
                 3840, 2160, 'ac3', 6)",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now)],
    )
    .await;

    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let plex = Arc::new(FakeVersionedPlex::default());
    // Plex sees the theatrical cut under another root, matched by file
    // name; the special edition's file name differs, so it is matched by
    // its edition name.
    plex.add_version(
        "v-theatrical",
        "Theatrical Cut",
        "/data/Movies/Fixture/Fixture {edition-Theatrical Cut}.mkv",
    );
    plex.add_version(
        "v-special",
        "Special Edition",
        "/data/Movies/Fixture/fixture-special.mkv",
    );
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    )
    .with_plex(Arc::new(FakeConnections { mapped: false }), plex.clone());
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    set_push(&store, &overlays, PLEX_CONNECTION, true).await;

    // Each version gets a poster of its own, built from its own file.
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 2);
    let (theatrical, locked, uploads) = plex.poster("v-theatrical");
    assert!(has_marker(&theatrical) && locked);
    assert_eq!(uploads, 1);
    let (special, _, _) = plex.poster("v-special");
    let title_marker = marker_input_hash(
        &overlays
            .served_image(TITLE, "original")
            .await
            .unwrap()
            .unwrap()
            .bytes,
    );
    let markers = [marker_input_hash(&theatrical), marker_input_hash(&special)];
    assert_ne!(markers[0], markers[1], "each version's poster differs");
    assert!(
        !markers.contains(&title_marker),
        "neither is the merged poster"
    );
    assert_eq!(push_totals(&store, PLEX_CONNECTION).await, (2, 0, 0));

    // Nothing changed: no uploads.
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(
        (plex.poster("v-theatrical").2, plex.poster("v-special").2),
        (1, 1)
    );

    // Upgrading one version re-uploads only that version.
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 1280, video_height = 720 WHERE id = 'file-2'",
        vec![],
    )
    .await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(
        (plex.poster("v-theatrical").2, plex.poster("v-special").2),
        (1, 2)
    );

    // Push off: both versions get the original back.
    set_push(&store, &overlays, PLEX_CONNECTION, false).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 2);
    for key in ["v-theatrical", "v-special"] {
        let (shown, locked, _) = plex.poster(key);
        assert!(!has_marker(&shown) && !locked, "{key} restored");
    }
    assert!(push_records(&store, PLEX_CONNECTION).await.is_empty());
}

#[tokio::test]
async fn a_version_without_an_edition_gets_its_own_poster_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    a_version_without_an_edition_gets_its_own_poster(services.datastore(), dir.path()).await;
}

#[tokio::test]
async fn a_version_without_an_edition_gets_its_own_poster_postgres() {
    let Some(admin_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
    else {
        eprintln!("skipping PostgreSQL Plex version test; SCRYER_TEST_POSTGRES_URL is not set");
        return;
    };
    let database = format!("scryer_overlay_{}", uuid::Uuid::new_v4().simple());
    let admin = sqlx::PgPool::connect(&admin_url)
        .await
        .expect("postgres admin");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {database}")))
        .execute(&admin)
        .await
        .expect("create test database");
    let mut url = url::Url::parse(&admin_url).expect("postgres url");
    url.set_path(&format!("/{database}"));
    let dir = tempfile::tempdir().unwrap();
    {
        let services = PostgresServices::new_with_mode(url.as_str(), MigrationMode::Apply)
            .await
            .expect("postgres services");
        a_version_without_an_edition_gets_its_own_poster(services.datastore(), dir.path()).await;
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE {database} WITH (FORCE)"
    )))
    .execute(&admin)
    .await
    .expect("drop test database");
}

/// An IMAX file beside a plain one: one edition name, but two Plex items.
async fn a_version_without_an_edition_gets_its_own_poster(
    datastore: StoreDatastore,
    data_dir: &std::path::Path,
) {
    seed(&datastore).await;
    let now = Utc::now();
    exec(
        &datastore,
        "INSERT INTO media_server_connections (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ({}, 'plex', 'Plex', 'http://plex.local:32400', {}, {})",
        vec![
            SqlArg::Text(PLEX_CONNECTION.into()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO title_external_ids (id, title_id, source, external_id, created_at)
         VALUES ('ext-1', {}, 'tmdb', '679', {})",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now)],
    )
    .await;
    exec(
        &datastore,
        "UPDATE media_files SET file_path = '/movies/Fixture/Fixture {edition-IMAX}.mkv'
          WHERE id = 'file-1'",
        vec![],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at,
                                  video_width, video_height, audio_codec, audio_channels, role)
         VALUES ('file-2', {}, '/movies/Fixture/Fixture.mkv', 1, {},
                 3840, 2160, 'ac3', 6, 'additional')",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now)],
    )
    .await;

    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let plex = Arc::new(FakeVersionedPlex::default());
    // Plex sees neither file under its Scryer name, so the IMAX version is
    // matched by its edition and the plain one by having none.
    plex.add(
        "v-imax",
        Some("IMAX"),
        "/data/Movies/Fixture/fixture-imax.mkv",
    );
    plex.add("v-plain", None, "/data/Movies/Fixture/fixture-plain.mkv");
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    )
    .with_plex(Arc::new(FakeConnections { mapped: false }), plex.clone());
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    set_push(&store, &overlays, PLEX_CONNECTION, true).await;

    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 2, "{:?}", summary.push);
    let (imax, imax_locked, _) = plex.poster("v-imax");
    let (plain, plain_locked, _) = plex.poster("v-plain");
    assert!(has_marker(&imax) && imax_locked);
    assert!(has_marker(&plain) && plain_locked);
    assert_ne!(
        marker_input_hash(&imax),
        marker_input_hash(&plain),
        "each version's poster is built from its own file"
    );
}

// ── Jellyfin, Emby and Silo ──────────────────────────────────────────────

const SILO_CONNECTION: &str = "silo-1";
const SILO_CONTENT_ID: &str = "movie-tmdb-603";
const JELLYFIN_CONNECTION: &str = "jellyfin-1";
const JELLYFIN_ITEM: &str = "jf-item-1";

/// One Jellyfin or Emby item and one Silo title held in memory. Each image
/// tag follows its poster, as the servers' do; with `no_thumbhash`, Silo
/// reports none.
#[derive(Default)]
struct FakeJellyfin {
    item: Mutex<FakePlexItem>,
    silo_poster: Mutex<Vec<u8>>,
    silo_uploads: AtomicUsize,
    silo_lookups: AtomicUsize,
    no_thumbhash: std::sync::atomic::AtomicBool,
    /// The first tag read after an upload fails.
    readback_fails: std::sync::atomic::AtomicBool,
    uploaded_since_read: std::sync::atomic::AtomicBool,
    /// Reads of a poster's bytes, Jellyfin's and Silo's.
    poster_reads: AtomicUsize,
}

impl FakeJellyfin {
    fn thumbhash(poster: &[u8]) -> Option<String> {
        (!poster.is_empty()).then(|| format!("{:x}", poster.len() * 31 + usize::from(poster[0])))
    }

    /// Someone picks another poster on the Jellyfin or Emby server.
    fn select(&self, poster: Vec<u8>) {
        let mut item = self.item.lock().unwrap();
        item.poster = poster;
        item.version += 1;
    }

    fn snapshot(&self) -> (Vec<u8>, usize) {
        let item = self.item.lock().unwrap();
        (item.poster.clone(), item.uploads)
    }

    /// Someone picks another poster in Silo.
    fn silo_select(&self, poster: Vec<u8>) {
        *self.silo_poster.lock().unwrap() = poster;
    }

    fn silo_shown(&self) -> Vec<u8> {
        self.silo_poster.lock().unwrap().clone()
    }

    fn silo_uploads(&self) -> usize {
        self.silo_uploads.load(Ordering::SeqCst)
    }

    fn silo_lookups(&self) -> usize {
        self.silo_lookups.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl PosterOverlayJellyfinClient for FakeJellyfin {
    async fn primary_tags(
        &self,
        connection: &MediaServerConnection,
        item_ids: &[String],
    ) -> AppResult<HashMap<String, Option<String>>> {
        assert!(!connection.is_silo());
        if self.uploaded_since_read.swap(false, Ordering::SeqCst)
            && self.readback_fails.load(Ordering::SeqCst)
        {
            return Err(AppError::Repository(
                "Jellyfin could not list its items".into(),
            ));
        }
        let item = self.item.lock().unwrap();
        Ok(item_ids
            .iter()
            .filter(|id| id.as_str() == JELLYFIN_ITEM)
            .map(|id| (id.clone(), Some(format!("tag-{}", item.version))))
            .collect())
    }

    async fn upload_primary(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<()> {
        assert!(!connection.is_silo());
        assert_eq!(item_id, JELLYFIN_ITEM);
        let mut item = self.item.lock().unwrap();
        item.poster = image;
        item.version += 1;
        item.uploads += 1;
        self.uploaded_since_read.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn silo_existing(
        &self,
        connection: &MediaServerConnection,
        content_ids: &[String],
    ) -> AppResult<HashSet<String>> {
        assert_eq!(connection.id, SILO_CONNECTION);
        assert!(connection.is_silo());
        self.silo_lookups.fetch_add(1, Ordering::SeqCst);
        Ok(content_ids
            .iter()
            .filter(|id| id.as_str() == SILO_CONTENT_ID)
            .cloned()
            .collect())
    }

    async fn silo_poster_thumbhash(
        &self,
        connection: &MediaServerConnection,
        content_id: &str,
    ) -> AppResult<Option<Option<String>>> {
        assert!(connection.is_silo());
        Ok((content_id == SILO_CONTENT_ID).then(|| {
            if self.no_thumbhash.load(Ordering::SeqCst) {
                None
            } else {
                Self::thumbhash(&self.silo_poster.lock().unwrap())
            }
        }))
    }

    async fn silo_upload_poster(
        &self,
        connection: &MediaServerConnection,
        content_id: &str,
        image: Vec<u8>,
    ) -> AppResult<Option<String>> {
        assert!(connection.is_silo());
        assert_eq!(content_id, SILO_CONTENT_ID);
        self.silo_uploads.fetch_add(1, Ordering::SeqCst);
        let hash = Self::thumbhash(&image);
        *self.silo_poster.lock().unwrap() = image;
        Ok(if self.no_thumbhash.load(Ordering::SeqCst) {
            None
        } else {
            hash
        })
    }

    async fn read_primary_artwork(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        tag: Option<&str>,
    ) -> AppResult<ItemArtworkRead> {
        assert!(!connection.is_silo());
        self.poster_reads.fetch_add(1, Ordering::SeqCst);
        let item = self.item.lock().unwrap();
        if item_id != JELLYFIN_ITEM || item.poster.is_empty() || tag.is_none() {
            return Ok(ItemArtworkRead::Missing);
        }
        Ok(ItemArtworkRead::Found(ItemArtwork {
            bytes: item.poster.clone(),
            tag: tag.map(str::to_string),
        }))
    }

    async fn silo_read_poster_artwork(
        &self,
        connection: &MediaServerConnection,
        content_id: &str,
    ) -> AppResult<ItemArtworkRead> {
        assert!(connection.is_silo());
        self.poster_reads.fetch_add(1, Ordering::SeqCst);
        let poster = self.silo_poster.lock().unwrap().clone();
        if content_id != SILO_CONTENT_ID || poster.is_empty() {
            return Ok(ItemArtworkRead::Missing);
        }
        Ok(ItemArtworkRead::Found(ItemArtwork {
            tag: Self::thumbhash(&poster),
            bytes: poster,
        }))
    }
}

/// A Jellyfin connection whose server was detected as Silo.
fn silo_connection() -> MediaServerConnection {
    MediaServerConnection {
        id: SILO_CONNECTION.into(),
        provider: MediaServerProvider::Jellyfin,
        display_name: "Silo".into(),
        base_url: "http://silo.local:8096".into(),
        machine_id: None,
        api_key: Some("silo-key".into()),
        silo_api_url: Some("http://silo.local:8090".into()),
        silo_server_id: Some("silo-server".into()),
        ..plex_connection()
    }
}

fn jellyfin_connection(provider: MediaServerProvider) -> MediaServerConnection {
    MediaServerConnection {
        id: JELLYFIN_CONNECTION.into(),
        provider,
        display_name: "Jellyfin".into(),
        base_url: "http://jellyfin.local:8096".into(),
        machine_id: None,
        api_key: Some("jellyfin-key".into()),
        ..plex_connection()
    }
}

/// Fixed connections; titles are matched to server items only through
/// `mapped`, as the catalog scan does.
struct ListedConnections {
    connections: Vec<MediaServerConnection>,
    mapped: Option<(&'static str, &'static str)>,
}

#[async_trait]
impl MediaServerConnectionRepository for ListedConnections {
    async fn list(
        &self,
        provider: Option<MediaServerProvider>,
    ) -> AppResult<Vec<MediaServerConnection>> {
        Ok(self
            .connections
            .iter()
            .filter(|connection| {
                provider
                    .as_ref()
                    .is_none_or(|provider| &connection.provider == provider)
            })
            .cloned()
            .collect())
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<MediaServerConnection>> {
        Ok(self
            .connections
            .iter()
            .find(|connection| connection.id == id)
            .cloned())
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
        Ok(entities
            .iter()
            .filter(|(entity_kind, entity_id)| {
                *entity_kind == MediaServerPlaybackEntityKind::Title && entity_id == TITLE
            })
            .filter_map(|(entity_kind, entity_id)| {
                self.mapped
                    .map(|(connection_id, item_id)| MediaServerPlaybackItem {
                        connection_id: connection_id.into(),
                        entity_kind: *entity_kind,
                        entity_id: entity_id.clone(),
                        provider_item_id: item_id.into(),
                        last_seen_at: Utc::now(),
                    })
            })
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

async fn insert_connection(datastore: &StoreDatastore, connection: &MediaServerConnection) {
    let now = Utc::now();
    let provider = match connection.provider {
        MediaServerProvider::Plex => "plex",
        MediaServerProvider::Jellyfin => "jellyfin",
        MediaServerProvider::Emby => "emby",
    };
    exec(
        datastore,
        "INSERT INTO media_server_connections (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ({}, {}, {}, {}, {}, {})",
        vec![
            SqlArg::Text(connection.id.clone()),
            SqlArg::Text(provider.into()),
            SqlArg::Text(connection.display_name.clone()),
            SqlArg::Text(connection.base_url.clone()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await;
}

#[tokio::test]
async fn pushes_to_jellyfin_and_emby_only_on_change_and_respects_posters_changed_there() {
    for provider in [MediaServerProvider::Jellyfin, MediaServerProvider::Emby] {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
            .await
            .expect("sqlite services");
        pushes_to_jellyfin_only_on_change(services.datastore(), dir.path(), provider).await;
    }
}

async fn pushes_to_jellyfin_only_on_change(
    datastore: StoreDatastore,
    data_dir: &std::path::Path,
    provider: MediaServerProvider,
) {
    seed(&datastore).await;
    let connection = jellyfin_connection(provider.clone());
    insert_connection(&datastore, &connection).await;

    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let server = Arc::new(FakeJellyfin::default());
    let theirs = poster(77);
    server.select(theirs.clone());
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    )
    .with_jellyfin(
        Arc::new(ListedConnections {
            connections: vec![connection],
            mapped: Some((JELLYFIN_CONNECTION, JELLYFIN_ITEM)),
        }),
        server.clone(),
    );
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();

    // Push off: rendering never touches the server.
    rendered_hash(overlays.pass_title(TITLE).await);
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(server.snapshot().1, 0);

    // Push on: the overlay goes to the item the catalog matched.
    set_push(&store, &overlays, JELLYFIN_CONNECTION, true).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 1, "{provider:?}");
    let (shown, uploads) = server.snapshot();
    assert!(has_marker(&shown));
    assert_eq!(uploads, 1);
    assert_eq!(push_totals(&store, JELLYFIN_CONNECTION).await, (1, 0, 0));

    // Nothing changed: no upload.
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, summary.push.unchanged), (0, 1));
    assert_eq!(server.snapshot().1, 1);

    // A new overlay is uploaded once.
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 3840, video_height = 2160 WHERE id = 'file-1'",
        vec![],
    )
    .await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(server.snapshot().1, 2);

    // Someone picks another poster there: it is left alone, and counted
    // when the next overlay would replace it.
    server.select(theirs.clone());
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(
        (summary.push.changed_on_server, summary.push.unchanged),
        (0, 1)
    );
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 1280, video_height = 720 WHERE id = 'file-1'",
        vec![],
    )
    .await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.changed_on_server, 1);
    assert_eq!(server.snapshot(), (theirs.clone(), 2));
    assert_eq!(push_totals(&store, JELLYFIN_CONNECTION).await, (0, 1, 0));

    // Push off: the changed poster stays, and the record goes.
    set_push(&store, &overlays, JELLYFIN_CONNECTION, false).await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(server.snapshot(), (theirs.clone(), 2));
    assert!(push_records(&store, JELLYFIN_CONNECTION).await.is_empty());

    // Pushed again, then turned off: the original goes back.
    set_push(&store, &overlays, JELLYFIN_CONNECTION, true).await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(server.snapshot().1, 3);
    set_push(&store, &overlays, JELLYFIN_CONNECTION, false).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    let (shown, uploads) = server.snapshot();
    assert!(!has_marker(&shown) && !shown.is_empty());
    assert_eq!(uploads, 4);
    assert!(push_records(&store, JELLYFIN_CONNECTION).await.is_empty());

    // Idle: nothing left to restore, nothing uploaded.
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(summary.push.is_quiet(), "{:?}", summary.push);
    assert_eq!(server.snapshot().1, 4);
}

#[tokio::test]
async fn pushes_to_silo_only_on_change_and_respects_posters_changed_there_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    pushes_to_silo_only_on_change_and_respects_posters_changed_there(
        services.datastore(),
        dir.path(),
    )
    .await;
}

#[tokio::test]
async fn pushes_to_silo_only_on_change_and_respects_posters_changed_there_postgres() {
    let Some(admin_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
    else {
        eprintln!("skipping PostgreSQL Silo push test; SCRYER_TEST_POSTGRES_URL is not set");
        return;
    };
    let database = format!("scryer_overlay_{}", uuid::Uuid::new_v4().simple());
    let admin = sqlx::PgPool::connect(&admin_url)
        .await
        .expect("postgres admin");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {database}")))
        .execute(&admin)
        .await
        .expect("create test database");
    let mut url = url::Url::parse(&admin_url).expect("postgres url");
    url.set_path(&format!("/{database}"));
    let dir = tempfile::tempdir().unwrap();
    {
        let services = PostgresServices::new_with_mode(url.as_str(), MigrationMode::Apply)
            .await
            .expect("postgres services");
        pushes_to_silo_only_on_change_and_respects_posters_changed_there(
            services.datastore(),
            dir.path(),
        )
        .await;
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE {database} WITH (FORCE)"
    )))
    .execute(&admin)
    .await
    .expect("drop test database");
}

async fn pushes_to_silo_only_on_change_and_respects_posters_changed_there(
    datastore: StoreDatastore,
    data_dir: &std::path::Path,
) {
    seed(&datastore).await;
    let now = Utc::now();
    insert_connection(&datastore, &plex_connection()).await;
    insert_connection(&datastore, &silo_connection()).await;
    exec(
        &datastore,
        "INSERT INTO title_external_ids (id, title_id, source, external_id, created_at)
         VALUES ('ext-1', {}, 'tmdb', '603', {})",
        vec![SqlArg::Text(TITLE.into()), SqlArg::Timestamp(now)],
    )
    .await;

    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let silo = Arc::new(FakeJellyfin::default());
    let theirs = poster(77);
    silo.silo_select(theirs.clone());
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let connections = Arc::new(ListedConnections {
        connections: vec![plex_connection(), silo_connection()],
        mapped: None,
    });
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    )
    .with_plex(connections.clone(), Arc::new(FakePlex::default()))
    .with_jellyfin(connections, silo.clone());
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    let silo_record = || push_records(&store, SILO_CONNECTION);

    // Push off: rendering never touches Silo.
    rendered_hash(overlays.pass_title(TITLE).await);
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((silo.silo_uploads(), silo.silo_lookups()), (0, 0));

    // A title with nothing downloaded is not in Silo's libraries: it is not
    // looked up.
    exec(
        &datastore,
        "INSERT INTO titles (id, name, facet, created_at, root_folder_id)
         VALUES ('title-elsewhere', 'Elsewhere', 'movie', {}, 'root-1')",
        vec![SqlArg::Timestamp(now)],
    )
    .await;
    exec(
        &datastore,
        "UPDATE media_files SET title_id = 'title-elsewhere' WHERE id = 'file-1'",
        vec![],
    )
    .await;
    rendered_hash(overlays.pass_title(TITLE).await);
    set_push(&store, &overlays, SILO_CONNECTION, true).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, silo.silo_lookups()), (0, 0));
    set_push(&store, &overlays, SILO_CONNECTION, false).await;
    exec(
        &datastore,
        "UPDATE media_files SET title_id = {} WHERE id = 'file-1'",
        vec![SqlArg::Text(TITLE.into())],
    )
    .await;
    rendered_hash(overlays.pass_title(TITLE).await);

    // Push on: the overlay is uploaded under the title's TMDB content ID,
    // and only Silo's counts move.
    set_push(&store, &overlays, SILO_CONNECTION, true).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 1);
    assert!(has_marker(&silo.silo_shown()));
    assert_eq!(silo.silo_uploads(), 1);
    // Nothing is read or kept before the first upload.
    assert_eq!(silo.poster_reads.load(Ordering::SeqCst), 0);
    assert!(!data_dir.join("overlays").join("server-posters").exists());
    assert_eq!(push_totals(&store, SILO_CONNECTION).await, (1, 0, 0));
    assert_eq!(push_totals(&store, PLEX_CONNECTION).await, (0, 0, 0));

    // Nothing changed: no upload and no further lookup. Plex push is off,
    // and its restore must leave Silo's record alone.
    let lookups = silo.silo_lookups();
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((silo.silo_uploads(), silo.silo_lookups()), (1, lookups));
    assert_eq!(silo_record().await.len(), 1);

    // A new overlay is uploaded once.
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 3840, video_height = 2160 WHERE id = 'file-1'",
        vec![],
    )
    .await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(silo.silo_uploads(), 2);

    // Someone picks another poster in Silo: it is left alone, and counted
    // when the next overlay would replace it.
    silo.silo_select(theirs.clone());
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(
        (summary.push.changed_on_server, summary.push.unchanged),
        (0, 1)
    );
    exec(
        &datastore,
        "UPDATE media_files SET video_width = 1280, video_height = 720 WHERE id = 'file-1'",
        vec![],
    )
    .await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.changed_on_server, 1);
    assert_eq!(
        (silo.silo_shown(), silo.silo_uploads()),
        (theirs.clone(), 2)
    );
    assert_eq!(push_totals(&store, SILO_CONNECTION).await, (0, 1, 0));

    // Push off: a poster changed in Silo is not replaced by the restore, and
    // the record goes.
    set_push(&store, &overlays, SILO_CONNECTION, false).await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(
        (silo.silo_shown(), silo.silo_uploads()),
        (theirs.clone(), 2)
    );
    assert!(silo_record().await.is_empty());

    // Pushed again, then turned off: the original goes back.
    set_push(&store, &overlays, SILO_CONNECTION, true).await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(silo.silo_uploads(), 3);
    set_push(&store, &overlays, SILO_CONNECTION, false).await;
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    assert!(!has_marker(&silo.silo_shown()));
    assert!(silo_record().await.is_empty());

    // A Silo that reports no thumbhash is kept current without uploading on
    // every pass, and is never mistaken for a poster changed there.
    silo.no_thumbhash.store(true, Ordering::SeqCst);
    set_push(&store, &overlays, SILO_CONNECTION, true).await;
    overlays.reconcile_in(&plain_pass()).await.unwrap();
    let uploads = silo.silo_uploads();
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(silo.silo_uploads(), uploads);
    assert_eq!(summary.push.changed_on_server, 0);
}

// ── Reverting pushed posters ──────────────────────────────────────────────

/// The poster each server shows before Scryer's first upload.
fn servers_own() -> Vec<u8> {
    poster(77)
}

/// Scryer's stored source poster for the title, as the fixtures fetch it.
fn source() -> Vec<u8> {
    poster(10)
}

/// A poster put back from Scryer's stored master: [`source`] at its own
/// size, unmarked, re-encoded in a format the server takes, so the pixels
/// match it give or take the lossy encodings.
fn assert_source_put_back(shown: &[u8]) {
    assert!(!has_marker(shown), "a put-back poster carries no marker");
    assert!(
        image_content_type(shown).is_some(),
        "an image the server takes"
    );
    let shown = image::load_from_memory(shown).unwrap().to_rgb8();
    let source = image::load_from_memory(&source()).unwrap().to_rgb8();
    assert_eq!(shown.dimensions(), source.dimensions());
    let total: u64 = shown
        .as_raw()
        .iter()
        .zip(source.as_raw())
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    let mean = total as f64 / source.as_raw().len() as f64;
    assert!(mean < 4.0, "mean difference {mean} from the source");
    // Far from the server's own poster, which differs only in one channel.
    let own = image::load_from_memory(&servers_own()).unwrap().to_rgb8();
    let to_own: u64 = shown
        .as_raw()
        .iter()
        .zip(own.as_raw())
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    assert!(total * 4 < to_own, "{total} vs {to_own}");
}

struct KeptFixture {
    _services: SqliteServices,
    datastore: StoreDatastore,
    dir: tempfile::TempDir,
    store: Arc<PosterOverlayStore>,
    overlays: AppPosterOverlayServices,
}

impl KeptFixture {
    fn overlays_dir(&self) -> std::path::PathBuf {
        self.dir.path().join("overlays")
    }

    async fn record(&self, connection_id: &str) -> PosterPushState {
        let mut records = push_records(&self.store, connection_id).await;
        assert_eq!(records.len(), 1, "{records:?}");
        records.remove(0)
    }

    /// Draw the title again with other media facts.
    async fn redraw(&self, width: i64) {
        exec(
            &self.datastore,
            "UPDATE media_files SET video_width = {} WHERE id = 'file-1'",
            vec![SqlArg::I64(width)],
        )
        .await;
    }
}

/// A title in an overlay library, pushed to one Plex item showing
/// [`servers_own`].
async fn plex_kept_fixture() -> (KeptFixture, Arc<FakePlex>) {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    insert_connection(&datastore, &plex_connection()).await;
    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let plex = Arc::new(FakePlex::default());
    plex.select(servers_own());
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(dir.path(), fetch).unwrap()),
    )
    .with_plex(Arc::new(FakeConnections { mapped: true }), plex.clone());
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    set_push(&store, &overlays, PLEX_CONNECTION, true).await;
    (
        KeptFixture {
            _services: services,
            datastore,
            dir,
            store,
            overlays,
        },
        plex,
    )
}

/// The same with one Jellyfin item.
async fn jellyfin_kept_fixture() -> (KeptFixture, Arc<FakeJellyfin>) {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let connection = jellyfin_connection(MediaServerProvider::Jellyfin);
    insert_connection(&datastore, &connection).await;
    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let server = Arc::new(FakeJellyfin::default());
    server.select(servers_own());
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(dir.path(), fetch).unwrap()),
    )
    .with_jellyfin(
        Arc::new(ListedConnections {
            connections: vec![connection],
            mapped: Some((JELLYFIN_CONNECTION, JELLYFIN_ITEM)),
        }),
        server.clone(),
    );
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    set_push(&store, &overlays, JELLYFIN_CONNECTION, true).await;
    (
        KeptFixture {
            _services: services,
            datastore,
            dir,
            store,
            overlays,
        },
        server,
    )
}

#[tokio::test]
async fn a_plex_push_keeps_nothing_and_a_revert_puts_the_source_back() {
    let (f, plex) = plex_kept_fixture().await;

    // The first push reads nothing from Plex and writes nothing of its own.
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 1);
    let (shown, locked, uploads) = plex.snapshot();
    assert!(has_marker(&shown) && locked);
    assert_eq!(uploads, 1);
    assert_eq!(plex.poster_reads.load(Ordering::SeqCst), 0);
    assert!(!f.overlays_dir().join("server-posters").exists());
    f.record(PLEX_CONNECTION).await;

    // A later overlay replaces Scryer's own copy, still without a read.
    f.redraw(3840).await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(plex.snapshot().2, 2);
    assert_eq!(plex.poster_reads.load(Ordering::SeqCst), 0);

    // Switched off: Plex gets Scryer's stored source poster, not the one it
    // showed before the first push, and its poster field is unlocked.
    set_push(&f.store, &f.overlays, PLEX_CONNECTION, false).await;
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    let (shown, locked, _) = plex.snapshot();
    assert_source_put_back(&shown);
    assert!(!locked);
    assert_eq!(plex.unlock_calls.load(Ordering::SeqCst), 1);
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());
    assert!(!f.overlays_dir().join("server-posters").exists());
}

#[tokio::test]
async fn a_jellyfin_push_keeps_nothing_and_a_revert_puts_the_source_back() {
    let (f, server) = jellyfin_kept_fixture().await;

    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 1);
    assert!(has_marker(&server.snapshot().0));
    assert_eq!(server.poster_reads.load(Ordering::SeqCst), 0);
    assert!(!f.overlays_dir().join("server-posters").exists());
    f.record(JELLYFIN_CONNECTION).await;

    set_push(&f.store, &f.overlays, JELLYFIN_CONNECTION, false).await;
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    let (shown, uploads) = server.snapshot();
    assert_source_put_back(&shown);
    assert_eq!(uploads, 2);
    assert!(push_records(&f.store, JELLYFIN_CONNECTION).await.is_empty());
}

#[tokio::test]
async fn a_server_poster_that_cannot_be_read_does_not_hold_back_a_first_push() {
    let (f, plex) = plex_kept_fixture().await;

    plex.unreadable.store(true, Ordering::SeqCst);
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, summary.push.failed), (1, 0));
    assert!(has_marker(&plex.snapshot().0));
    assert!(!f.overlays_dir().join("server-posters").exists());
}

/// Mark every row of `table` as written long ago, so a later write shows.
async fn backdate(datastore: &StoreDatastore, table: &str) {
    exec(
        datastore,
        &format!("UPDATE {table} SET updated_at = {{}}"),
        vec![SqlArg::Timestamp(DateTime::<Utc>::UNIX_EPOCH)],
    )
    .await;
}

/// When each row of `table` was last written.
async fn write_times(datastore: &StoreDatastore, table: &str) -> Vec<String> {
    SqlRuntime::fetch_all(
        datastore.read_exec(),
        &format!("SELECT CAST(updated_at AS TEXT) AS value FROM {table} ORDER BY 1"),
        &[],
    )
    .await
    .unwrap()
    .into_iter()
    .map(|row| row.opt_text("value").unwrap().expect("a write time"))
    .collect()
}

#[tokio::test]
async fn a_push_failing_the_same_way_is_written_once() {
    const TABLE: &str = "poster_overlay_push_state";
    let (f, plex) = plex_kept_fixture().await;
    let error = || async { f.record(PLEX_CONNECTION).await.last_error };

    plex.upload_fails.store(true, Ordering::SeqCst);
    assert_eq!(
        f.overlays
            .reconcile_in(&plain_pass())
            .await
            .unwrap()
            .push
            .failed,
        1
    );
    let first = error().await.expect("the failure is recorded");
    backdate(&f.datastore, TABLE).await;
    let written = write_times(&f.datastore, TABLE).await;

    // Tried again and failing the same way: nothing is written.
    assert_eq!(
        f.overlays
            .reconcile_in(&plain_pass())
            .await
            .unwrap()
            .push
            .failed,
        1
    );
    assert_eq!(write_times(&f.datastore, TABLE).await, written);

    // Failing another way: written once.
    plex.upload_fails.store(false, Ordering::SeqCst);
    plex.refused
        .lock()
        .unwrap()
        .extend(["image/avif", "image/webp", "image/png", "image/jpeg"]);
    assert_eq!(
        f.overlays
            .reconcile_in(&plain_pass())
            .await
            .unwrap()
            .push
            .failed,
        1
    );
    assert_ne!(write_times(&f.datastore, TABLE).await, written);
    let second = error().await.expect("the failure is recorded");
    assert_ne!(second, first);
    backdate(&f.datastore, TABLE).await;
    let written = write_times(&f.datastore, TABLE).await;
    assert_eq!(
        f.overlays
            .reconcile_in(&plain_pass())
            .await
            .unwrap()
            .push
            .failed,
        1
    );
    assert_eq!(write_times(&f.datastore, TABLE).await, written);
    assert_eq!(error().await, Some(second));

    // Recovered: pushed, and written once.
    plex.refused.lock().unwrap().clear();
    assert_eq!(
        f.overlays
            .reconcile_in(&plain_pass())
            .await
            .unwrap()
            .push
            .pushed,
        1
    );
    assert_ne!(write_times(&f.datastore, TABLE).await, written);
    assert_eq!(error().await, None);
}

#[tokio::test]
async fn a_render_failing_the_same_way_is_written_once() {
    const TABLE: &str = "poster_overlay_state";
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(marked_poster(90, "someone-elses-render"));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(dir.path(), fetch.clone()).unwrap()),
    );
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    let error = || async { store.state_of(TITLE).await.unwrap().unwrap().last_error };
    let failed = || async { matches!(overlays.pass_title(TITLE).await, Outcome::Failed) };

    assert!(failed().await);
    let first = error().await.expect("the failure is recorded");
    backdate(&datastore, TABLE).await;
    let written = write_times(&datastore, TABLE).await;

    // Tried again and failing the same way: nothing is written.
    let fetches = fetch.fetches();
    assert!(failed().await);
    assert!(fetch.fetches() > fetches, "tried again");
    assert_eq!(write_times(&datastore, TABLE).await, written);

    // Failing another way: written once.
    fetch.serve(b"not an image".to_vec());
    assert!(failed().await);
    assert_ne!(write_times(&datastore, TABLE).await, written);
    let second = error().await.expect("the failure is recorded");
    assert_ne!(second, first);
    backdate(&datastore, TABLE).await;
    let written = write_times(&datastore, TABLE).await;
    assert!(failed().await);
    assert_eq!(write_times(&datastore, TABLE).await, written);

    // Recovered: rendered, and written once.
    fetch.serve(poster(10));
    rendered_hash(overlays.pass_title(TITLE).await);
    assert_ne!(write_times(&datastore, TABLE).await, written);
    assert_eq!(error().await, None);
}

#[tokio::test]
async fn a_poster_changed_on_the_server_is_left_alone() {
    let (f, plex) = plex_kept_fixture().await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();

    let chosen = poster(200);
    plex.select(chosen.clone());
    f.redraw(3840).await;
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.changed_on_server, 1);
    assert_eq!(plex.snapshot().0, chosen);
    assert_eq!(plex.snapshot().2, 1);
    let record = f.record(PLEX_CONNECTION).await;
    assert!(record.changed_on_server);

    // Switched off: the chosen poster stays, nothing is uploaded and the
    // record goes.
    set_push(&f.store, &f.overlays, PLEX_CONNECTION, false).await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(plex.snapshot().0, chosen);
    assert_eq!(plex.snapshot().2, 1);
    // The chosen poster keeps the lock Plex gave it.
    assert_eq!(plex.unlock_calls.load(Ordering::SeqCst), 0);
    assert!(plex.snapshot().1);
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());
}

#[tokio::test]
async fn a_restore_whose_plex_unlock_failed_is_unlocked_on_the_next_pass() {
    let (f, plex) = plex_kept_fixture().await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(plex.snapshot().1);

    // Switched off while Plex refuses the unlock: the source poster is back,
    // the field stays locked and the record stays.
    plex.unlock_fails.store(true, Ordering::SeqCst);
    set_push(&f.store, &f.overlays, PLEX_CONNECTION, false).await;
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.restored, summary.push.failed), (0, 1));
    let (shown, locked, uploads) = plex.snapshot();
    assert_source_put_back(&shown);
    assert!(locked);
    assert_eq!(uploads, 2);
    let record = f.record(PLEX_CONNECTION).await;
    assert!(record.last_error.is_some());

    // The next pass finds the source poster shown and finishes the restore
    // with the unlock alone, without uploading it again.
    plex.unlock_fails.store(false, Ordering::SeqCst);
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.restored, summary.push.failed), (1, 0));
    let (after, locked, uploads) = plex.snapshot();
    assert_eq!(after, shown);
    assert!(!locked);
    assert_eq!(uploads, 2);
    assert_eq!(plex.unlock_calls.load(Ordering::SeqCst), 2);
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());
}

#[tokio::test]
async fn a_deleted_titles_poster_is_put_back() {
    let (f, plex) = plex_kept_fixture().await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(has_marker(&plex.snapshot().0));

    exec(
        &f.datastore,
        "DELETE FROM titles WHERE id = {}",
        vec![SqlArg::Text(TITLE.into())],
    )
    .await;
    assert_eq!(push_records(&f.store, PLEX_CONNECTION).await.len(), 1);
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    let (shown, locked, _) = plex.snapshot();
    assert_source_put_back(&shown);
    assert!(!locked);
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());
}

#[tokio::test]
async fn a_failed_tag_read_back_keeps_the_push_pending_and_restorable() {
    let (f, server) = jellyfin_kept_fixture().await;

    // The upload lands but its tag cannot be read back: the record stays
    // pending instead of looking finished.
    server.readback_fails.store(true, Ordering::SeqCst);
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 1);
    assert!(has_marker(&server.snapshot().0));
    let record = f.record(JELLYFIN_CONNECTION).await;
    assert!(record.pushed_input_hash.is_some() && record.pushed_thumb.is_none());
    assert!(record.last_error.is_some());

    // Switched off now: the upload is still known as Scryer's, and the
    // source poster goes back.
    set_push(&f.store, &f.overlays, JELLYFIN_CONNECTION, false).await;
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    let (shown, uploads) = server.snapshot();
    assert_source_put_back(&shown);
    assert_eq!(uploads, 2);
    assert!(push_records(&f.store, JELLYFIN_CONNECTION).await.is_empty());

    // Pushed again with the read-back failing once: the next pass takes the
    // tag from the poster it reads, without uploading again.
    server.uploaded_since_read.store(false, Ordering::SeqCst);
    set_push(&f.store, &f.overlays, JELLYFIN_CONNECTION, true).await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(server.snapshot().1, 3);
    assert!(f.record(JELLYFIN_CONNECTION).await.last_error.is_some());
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, summary.push.unchanged), (0, 1));
    assert_eq!(server.snapshot().1, 3);
    let record = f.record(JELLYFIN_CONNECTION).await;
    assert!(record.pushed_thumb.is_some() && record.last_error.is_none());
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(summary.push.is_quiet(), "{:?}", summary.push);
}

#[tokio::test]
async fn a_failed_plex_lock_keeps_the_push_recorded_and_restorable() {
    let (f, plex) = plex_kept_fixture().await;

    plex.lock_fails.store(true, Ordering::SeqCst);
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, summary.push.failed), (0, 1));
    let (shown, locked, uploads) = plex.snapshot();
    assert!(has_marker(&shown) && !locked);
    assert_eq!(uploads, 1);
    let record = f.record(PLEX_CONNECTION).await;
    assert!(record.pushed_input_hash.is_some() && record.pushed_thumb.is_some());
    assert!(record.last_error.is_some());

    // Switched off: the upload is recorded, so Plex gets the source back.
    set_push(&f.store, &f.overlays, PLEX_CONNECTION, false).await;
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.restored, 1);
    assert_source_put_back(&plex.snapshot().0);
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());

    // Pushed again: a lock that fails is tried again on the next pass.
    set_push(&f.store, &f.overlays, PLEX_CONNECTION, true).await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    plex.lock_fails.store(false, Ordering::SeqCst);
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!((summary.push.pushed, summary.push.failed), (1, 0));
    let (shown, locked, _) = plex.snapshot();
    assert!(has_marker(&shown) && locked);
    assert!(!f.overlays_dir().join("server-posters").exists());
}

#[tokio::test]
async fn deleting_a_connection_puts_its_posters_back_first() {
    let (f, plex) = plex_kept_fixture().await;
    let overlays_dir = f.overlays_dir();
    // Images kept for this connection, for another one, and beside them.
    let plant = |path: std::path::PathBuf| {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, poster(55)).unwrap();
        path
    };
    let item_original = overlays_dir
        .join("item-originals")
        .join(PLEX_CONNECTION)
        .join("season")
        .join("season-1");
    let others = [
        overlays_dir
            .join("item-originals")
            .join("another-connection")
            .join("episode")
            .join("episode-1"),
        overlays_dir.join("item-originals").join("a-file-beside"),
        overlays_dir.join("masters").join("title-2.avif"),
        f.dir.path().join("outside-overlays"),
    ];
    let assert_others_kept = || {
        for other in &others {
            assert_eq!(std::fs::read(other).unwrap(), poster(55), "{other:?}");
        }
    };
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(has_marker(&plex.snapshot().0));
    plant(item_original.clone());
    for other in &others {
        plant(other.clone());
    }

    // Every poster goes back, the records go with the connection, and then
    // the images kept from it.
    let left = f
        .overlays
        .restore_posters_before_delete(&plex_connection())
        .await;
    assert_eq!(left, 0);
    let (shown, locked, _) = plex.snapshot();
    assert_source_put_back(&shown);
    assert!(!locked);
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());
    f.overlays
        .remove_captures_after_delete(&plex_connection())
        .await;
    assert!(
        !overlays_dir
            .join("item-originals")
            .join(PLEX_CONNECTION)
            .exists()
    );
    assert_others_kept();

    // A connection Scryer cannot reach leaves its posters as they are, and
    // the images kept from it still go once it is deleted.
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    plant(item_original.clone());
    let unreachable = MediaServerConnection {
        enabled: false,
        ..plex_connection()
    };
    let left = f.overlays.restore_posters_before_delete(&unreachable).await;
    assert_eq!(left, 1);
    assert!(has_marker(&plex.snapshot().0));
    exec(
        &f.datastore,
        "DELETE FROM media_server_connections WHERE id = {}",
        vec![SqlArg::Text(PLEX_CONNECTION.into())],
    )
    .await;
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());
    f.overlays.remove_captures_after_delete(&unreachable).await;
    assert!(
        !overlays_dir
            .join("item-originals")
            .join(PLEX_CONNECTION)
            .exists()
    );
    assert_others_kept();
}

/// An engine over a fresh data directory, with files under its overlays
/// directory and beside it.
fn capture_tree() -> (tempfile::TempDir, OverlayEngine) {
    let dir = tempfile::tempdir().unwrap();
    let engine = OverlayEngine::new(dir.path(), Arc::new(ScriptedFetch::default())).unwrap();
    for path in [
        "overlays/item-originals/connection-1/season/season-1",
        "overlays/item-originals/connection-2/episode/episode-1",
        "overlays/item-originals/connection-1-other",
        "overlays/masters/title-1.avif",
        "connection-1/outside",
    ] {
        let path = dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"kept").unwrap();
    }
    (dir, engine)
}

fn exists(dir: &tempfile::TempDir, path: &str) -> bool {
    dir.path().join(path).exists()
}

#[tokio::test]
async fn removing_a_connections_captures_leaves_everything_else() {
    use scryer_application::overlays::PosterOverlayEngine;
    let (dir, engine) = capture_tree();

    engine
        .remove_connection_captures("connection-1")
        .await
        .unwrap();
    assert!(!exists(&dir, "overlays/item-originals/connection-1"));
    for kept in [
        "overlays/item-originals/connection-2/episode/episode-1",
        "overlays/item-originals/connection-1-other",
        "overlays/masters/title-1.avif",
        "connection-1/outside",
    ] {
        assert!(exists(&dir, kept), "{kept}");
    }

    // Removing again finds nothing and is fine.
    engine
        .remove_connection_captures("connection-1")
        .await
        .unwrap();
}

#[tokio::test]
async fn an_unusable_connection_id_removes_nothing() {
    use scryer_application::overlays::PosterOverlayEngine;
    let (dir, engine) = capture_tree();

    for id in [
        "",
        ".",
        "..",
        "../..",
        "connection-1/title-1",
        "connection-1\\title-1",
        "/connection-1",
        "connection-1/..",
    ] {
        assert!(
            engine.remove_connection_captures(id).await.is_err(),
            "{id:?}"
        );
    }
    for kept in [
        "overlays/item-originals/connection-1/season/season-1",
        "overlays/item-originals/connection-2/episode/episode-1",
        "overlays/item-originals/connection-1-other",
        "overlays/masters/title-1.avif",
        "connection-1/outside",
    ] {
        assert!(exists(&dir, kept), "{kept}");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_symlinked_connection_directory_is_removed_without_following_it() {
    use scryer_application::overlays::PosterOverlayEngine;
    let (dir, engine) = capture_tree();
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("precious"), b"not Scryer's").unwrap();
    let link = dir.path().join("overlays/item-originals/connection-3");
    std::os::unix::fs::symlink(&elsewhere, &link).unwrap();

    engine
        .remove_connection_captures("connection-3")
        .await
        .unwrap();
    assert!(std::fs::symlink_metadata(&link).is_err(), "the link goes");
    assert_eq!(
        std::fs::read(elsewhere.join("precious")).unwrap(),
        b"not Scryer's"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_capture_that_cannot_be_removed_is_reported() {
    use scryer_application::overlays::PosterOverlayEngine;
    use std::os::unix::fs::PermissionsExt;
    let (dir, engine) = capture_tree();
    let stuck = dir
        .path()
        .join("overlays/item-originals/connection-1/season");
    std::fs::set_permissions(&stuck, std::fs::Permissions::from_mode(0o555)).unwrap();

    let result = engine.remove_connection_captures("connection-1").await;
    std::fs::set_permissions(&stuck, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(result.is_err());
    assert!(exists(
        &dir,
        "overlays/item-originals/connection-1/season/season-1"
    ));
    assert!(exists(
        &dir,
        "overlays/item-originals/connection-2/episode/episode-1"
    ));
}

#[cfg(unix)]
#[tokio::test]
async fn a_failed_removal_after_a_connection_delete_is_only_logged() {
    use std::os::unix::fs::PermissionsExt;
    let (f, _plex) = plex_kept_fixture().await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    let item_original = f
        .overlays_dir()
        .join("item-originals")
        .join(PLEX_CONNECTION)
        .join("season")
        .join("season-1");
    std::fs::create_dir_all(item_original.parent().unwrap()).unwrap();
    std::fs::write(&item_original, poster(55)).unwrap();
    let stuck = item_original.parent().unwrap();
    std::fs::set_permissions(stuck, std::fs::Permissions::from_mode(0o555)).unwrap();

    // Returns normally: the caller's delete has already succeeded.
    f.overlays
        .remove_captures_after_delete(&plex_connection())
        .await;
    std::fs::set_permissions(stuck, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(std::fs::read(&item_original).unwrap(), poster(55));
}

#[tokio::test]
async fn removing_a_capture_takes_the_directories_it_leaves_empty() {
    use scryer_application::overlays::{ItemArtworkKind, PosterOverlayEngine};
    let dir = tempfile::tempdir().unwrap();
    let engine = OverlayEngine::new(dir.path(), Arc::new(ScriptedFetch::default())).unwrap();
    for id in ["season-1", "season-2"] {
        engine
            .store_item_original("connection-1", ItemArtworkKind::Season, id, poster(55))
            .await
            .unwrap();
    }
    let originals = dir.path().join("overlays/item-originals");

    // The season directory still holds another image: it stays.
    engine
        .remove_item_original("connection-1", ItemArtworkKind::Season, "season-1")
        .await
        .unwrap();
    assert!(!originals.join("connection-1/season/season-1").exists());
    assert!(originals.join("connection-1/season/season-2").exists());

    // The last one goes with its season and connection directories; the
    // fixed root stays.
    engine
        .remove_item_original("connection-1", ItemArtworkKind::Season, "season-2")
        .await
        .unwrap();
    assert!(!originals.join("connection-1").exists());
    assert!(originals.exists());
}

#[tokio::test]
async fn a_capture_directory_already_gone_keeps_the_directories_above_it() {
    use scryer_application::overlays::{ItemArtworkKind, PosterOverlayEngine};
    let dir = tempfile::tempdir().unwrap();
    let engine = OverlayEngine::new(dir.path(), Arc::new(ScriptedFetch::default())).unwrap();
    // The connection directory is empty and its season directory is missing:
    // the walk stops at the missing one, as it stops at any it cannot remove.
    let connection = dir.path().join("overlays/item-originals/connection-1");
    std::fs::create_dir_all(&connection).unwrap();
    let unrelated = dir
        .path()
        .join("overlays/item-originals/connection-2/season/season-1");
    std::fs::create_dir_all(unrelated.parent().unwrap()).unwrap();
    std::fs::write(&unrelated, b"kept").unwrap();

    engine
        .remove_item_original("connection-1", ItemArtworkKind::Season, "season-1")
        .await
        .unwrap();
    assert!(connection.is_dir());
    assert!(unrelated.exists());
}

/// Noon today in the local zone, so N days on is N calendar days on.
fn local_noon() -> DateTime<Utc> {
    chrono::Local::now()
        .date_naive()
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .earliest()
        .unwrap()
        .with_timezone(&Utc)
}

fn dated_pass(dates: &Arc<ScriptedDates>, now: DateTime<Utc>) -> OverlayPass {
    OverlayPass {
        deletion_dates: Some(dates.clone()),
        now: Some(now),
        ..plain_pass()
    }
}

#[tokio::test]
async fn the_days_rollover_visits_only_titles_a_countdown_concerns() {
    let (f, server) = jellyfin_kept_fixture().await;
    for (id, name) in [("title-2", "Second"), ("title-3", "Third")] {
        exec(
            &f.datastore,
            "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             VALUES ({}, {}, 'movie', {}, {}, 'root-1')",
            vec![
                SqlArg::Text(id.into()),
                SqlArg::Text(name.into()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(LIBRARY.into()),
            ],
        )
        .await;
    }
    let visited = |summary: &scryer_application::overlays::PosterOverlayPassSummary| {
        summary.rendered + summary.unchanged + summary.skipped + summary.no_artwork + summary.failed
    };
    let now = local_noon();
    let dates = Arc::new(ScriptedDates::default());
    dates
        .dates
        .lock()
        .unwrap()
        .insert(TITLE.into(), now + Duration::days(3));
    let summary = f
        .overlays
        .reconcile_in(&dated_pass(&dates, now))
        .await
        .unwrap();
    assert_eq!(
        visited(&summary),
        3,
        "a reconcile walks the library: {summary:?}"
    );
    assert_eq!(summary.push.pushed, 1);

    // The day moves on: only the dated title is visited, and its pushed
    // copy follows the day.
    let tomorrow = now + Duration::days(1);
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &dated_pass(&dates, tomorrow))
        .await
        .unwrap();
    assert_eq!(visited(&summary), 1, "{summary:?}");
    assert_eq!(summary.push.pushed, 1, "{summary:?}");
    let key = marker_input_hash(&server.snapshot().0).expect("marker");
    let days = change_key_countdown(&key).expect("dated");
    assert!(days.split('.').nth(1) == Some("2"), "two days left: {key}");
    let record = f.record(JELLYFIN_CONNECTION).await;
    assert_eq!(record.pushed_input_hash.as_deref(), Some(key.as_str()));
    assert!(record.pushed_countdown, "{record:?}");

    // The date goes without its title being named: the pushed copy still
    // shows a countdown, so the title is visited and the countdown comes off.
    dates.dates.lock().unwrap().clear();
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &dated_pass(&dates, tomorrow))
        .await
        .unwrap();
    assert_eq!(visited(&summary), 1, "{summary:?}");
    assert_eq!(summary.push.pushed, 1, "{summary:?}");
    let key = marker_input_hash(&server.snapshot().0).expect("marker");
    assert!(!key.contains('+'), "no countdown: {key}");
    let record = f.record(JELLYFIN_CONNECTION).await;
    assert_eq!(record.pushed_input_hash.as_deref(), Some(key.as_str()));
    assert!(!record.pushed_countdown, "{record:?}");

    // Nothing shows a countdown any more: nothing is visited.
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &dated_pass(&dates, tomorrow))
        .await
        .unwrap();
    assert_eq!(visited(&summary), 0, "{summary:?}");
}

/// Encodes AVIF on the artwork pool.
#[tokio::test]
async fn overlays_off_shows_the_countdown_alone_until_the_date_goes() {
    let (f, server) = jellyfin_kept_fixture().await;
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    let poster_path = || {
        text(
            &f.datastore,
            "SELECT poster_local_path AS value FROM titles",
        )
    };
    let now = local_noon();
    let dates = Arc::new(ScriptedDates::default());
    dates
        .dates
        .lock()
        .unwrap()
        .insert(TITLE.into(), now + Duration::days(3));
    let pass = dated_pass(&dates, now);
    // Another title's copy and a file Scryer did not write, next to the
    // copies this title gets.
    let output = f.overlays_dir().join("output");
    let neighbour = output.join("title-neighbour").join("full.avif");
    std::fs::create_dir_all(neighbour.parent().unwrap()).unwrap();
    std::fs::write(&neighbour, b"kept").unwrap();

    // Dated: the countdown is drawn alone, once, for Scryer and for the
    // server. Scryer serves the copy it stored; the server gets the same
    // drawing.
    let summary = f.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(
        (summary.rendered, summary.push.pushed),
        (1, 1),
        "{summary:?}"
    );
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    assert!(state.countdown_only);
    let output_hash = state.output_hash.clone().expect("a copy for Scryer");
    assert!(
        state.original_hash.is_some(),
        "the original both copies draw on"
    );
    assert!(
        state
            .fields_json
            .as_deref()
            .unwrap()
            .contains("\"lifecycle_days_left\":\"3\"")
    );
    let served = f
        .overlays
        .served_image(TITLE, "w250")
        .await
        .unwrap()
        .expect("the countdown copy is served");
    assert_eq!(served.etag, format!("overlay:{output_hash}"));
    assert_eq!(image_content_type(&served.bytes), Some("image/avif"));
    let copies = output.join(TITLE);
    for variant in ["full.avif", "w250.avif", "w70.avif"] {
        assert!(copies.join(variant).is_file(), "{variant}");
    }
    let presented = poster_path().await;
    assert_ne!(presented.as_deref(), Some(ORIGINAL_POSTER_PATH));
    let key = marker_input_hash(&server.snapshot().0).expect("marker");
    assert_eq!(
        state.input_hash.as_deref(),
        Some(key.as_str()),
        "the stored and pushed copies come from the same values"
    );
    let stamp = change_key_countdown(&key).expect("dated");
    assert_eq!(stamp.split('.').nth(1), Some("3"), "three days out: {key}");
    assert_eq!(
        f.record(JELLYFIN_CONNECTION)
            .await
            .pushed_input_hash
            .as_deref(),
        Some(key.as_str())
    );
    assert!(!f.overlays_dir().join("server-posters").exists());

    // Unchanged: no render, no upload, the same copy.
    let uploads = server.snapshot().1;
    let summary = f.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(summary.rendered, 0, "{summary:?}");
    assert_eq!(server.snapshot().1, uploads);
    assert_eq!(
        f.store.state_of(TITLE).await.unwrap().unwrap().output_hash,
        Some(output_hash.clone())
    );
    assert_eq!(poster_path().await, presented);

    // The date goes: the copies go, Scryer serves the stored poster again
    // and the server gets that stored source poster back. The original and
    // every file Scryer did not build for this title stay.
    let foreign = copies.join("notes.txt");
    std::fs::write(&foreign, b"kept").unwrap();
    dates.dates.lock().unwrap().clear();
    let summary = f.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(summary.push.restored, 1, "{summary:?}");
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    assert!(!state.countdown_only);
    assert!(state.output_hash.is_none());
    assert!(state.original_hash.is_some());
    assert!(
        f.overlays_dir()
            .join("masters")
            .join(format!("{TITLE}.avif"))
            .is_file(),
        "the original is kept"
    );
    assert!(
        f.overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(poster_path().await.as_deref(), Some(ORIGINAL_POSTER_PATH));
    for variant in ["full.avif", "w250.avif", "w70.avif"] {
        assert!(!copies.join(variant).exists(), "{variant}");
    }
    assert_eq!(std::fs::read(&foreign).unwrap(), b"kept");
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"kept");
    assert_source_put_back(&server.snapshot().0);
    assert!(push_records(&f.store, JELLYFIN_CONNECTION).await.is_empty());

    // Idle afterwards: nothing to do, no call and no write.
    let uploads = server.snapshot().1;
    let before = stored_state(&f, TITLE).await;
    let summary = f.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(
        (summary.rendered, summary.push),
        (0, Default::default()),
        "{summary:?}"
    );
    assert_eq!(server.snapshot().1, uploads);
    assert_eq!(stored_state(&f, TITLE).await, before);
}

/// Encodes AVIF on the artwork pool.
#[tokio::test]
async fn a_retired_countdown_copy_is_repaired_after_a_failure_between_its_steps() {
    let (f, server) = jellyfin_kept_fixture().await;
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    let poster_path = || {
        text(
            &f.datastore,
            "SELECT poster_local_path AS value FROM titles",
        )
    };
    let now = local_noon();
    let dates = Arc::new(ScriptedDates::default());
    dates
        .dates
        .lock()
        .unwrap()
        .insert(TITLE.into(), now + Duration::days(3));
    let pass = dated_pass(&dates, now);
    f.overlays.reconcile_in(&pass).await.unwrap();
    let copy = f
        .overlays_dir()
        .join("output")
        .join(TITLE)
        .join("full.avif");
    assert!(copy.is_file());
    let presented = poster_path().await;
    assert_ne!(presented.as_deref(), Some(ORIGINAL_POSTER_PATH));
    let points_at_a_copy_on_disk = || async {
        let state = f.store.state_of(TITLE).await.unwrap().unwrap();
        let path = poster_path().await;
        if path.as_deref() != Some(ORIGINAL_POSTER_PATH) {
            assert!(
                state.output_hash.is_some(),
                "{path:?} names a recorded copy"
            );
            assert!(copy.is_file(), "{path:?} names a copy on disk");
        }
        state
    };
    dates.dates.lock().unwrap().clear();

    // The poster URL cannot be put back: the row, the copy and the URL stay.
    exec(
        &f.datastore,
        "CREATE TRIGGER refuse_poster_url BEFORE UPDATE OF poster_local_path ON titles
         BEGIN SELECT RAISE(ABORT, 'synthetic poster url failure'); END",
        vec![],
    )
    .await;
    f.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(poster_path().await, presented);
    assert!(points_at_a_copy_on_disk().await.countdown_only);
    exec(&f.datastore, "DROP TRIGGER refuse_poster_url", vec![]).await;

    // The URL goes back, then the row cannot be saved: the row still names
    // the copy and the copy stays.
    exec(
        &f.datastore,
        "CREATE TRIGGER refuse_state_save BEFORE UPDATE ON poster_overlay_state
         BEGIN SELECT RAISE(ABORT, 'synthetic state failure'); END",
        vec![],
    )
    .await;
    f.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(poster_path().await.as_deref(), Some(ORIGINAL_POSTER_PATH));
    let state = points_at_a_copy_on_disk().await;
    assert!(state.countdown_only && state.output_hash.is_some());
    assert!(copy.is_file());
    exec(&f.datastore, "DROP TRIGGER refuse_state_save", vec![]).await;

    // The next pass finishes the retirement: the row lets the copy go, the
    // copy goes and the server gets the stored poster back.
    let summary = f.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(summary.push.restored, 1, "{summary:?}");
    let state = points_at_a_copy_on_disk().await;
    assert!(!state.countdown_only && state.output_hash.is_none());
    assert!(!copy.exists());
    assert_eq!(poster_path().await.as_deref(), Some(ORIGINAL_POSTER_PATH));
    assert_source_put_back(&server.snapshot().0);
}

#[tokio::test]
async fn overlays_off_without_dates_does_nothing() {
    let (f, server) = jellyfin_kept_fixture().await;
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    let dates = Arc::new(ScriptedDates::default());
    let pass = dated_pass(&dates, local_noon());

    let summary = f.overlays.reconcile_in(&pass).await.unwrap();
    assert_eq!(summary, Default::default());
    assert!(
        dates.walks.load(Ordering::SeqCst) > 0,
        "the dated titles were asked for"
    );
    assert!(
        dates.reads.lock().unwrap().is_empty(),
        "no page, so no date read"
    );
    assert!(
        f.store.state_of(TITLE).await.unwrap().is_none(),
        "no state written"
    );
    assert!(push_records(&f.store, JELLYFIN_CONNECTION).await.is_empty());
    assert_eq!(server.snapshot(), (servers_own(), 0), "no upload");
    assert!(
        !f.dir
            .path()
            .join("overlays")
            .join("output")
            .join(TITLE)
            .exists()
    );
}

/// Encodes AVIF on the artwork pool.
#[tokio::test]
async fn turning_the_date_switch_off_restores_overlays_off_libraries_only() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    // A second library, with overlays on, and a title with a poster in it.
    let now_ts = Utc::now();
    exec(
        &datastore,
        "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
         VALUES ('library-2', 'movie', 'Overlay Fixture Two', 'overlay-fixture-two', {}, {})",
        vec![SqlArg::Timestamp(now_ts), SqlArg::Timestamp(now_ts)],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
         VALUES ('title-2', 'Second', 'movie', {}, 'library-2', 'root-1')",
        vec![SqlArg::Timestamp(now_ts)],
    )
    .await;
    exec(
        &datastore,
        "INSERT INTO title_images (id, title_id, provider, kind, source_url, source_etag,
                                   source_format, source_width, source_height, created_at, updated_at)
         VALUES ('image-2', 'title-2', 'tmdb', 'poster', 'https://image.tmdb.org/t/p/w500/b.jpg', 'etag-1',
                 'jpeg', 500, 750, {}, {})",
        vec![SqlArg::Timestamp(now_ts), SqlArg::Timestamp(now_ts)],
    )
    .await;
    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(dir.path(), fetch).unwrap()),
    );
    store
        .set_library_config(&library_switches("library-2", true, false))
        .await
        .unwrap();
    let now = local_noon();
    let dates = Arc::new(ScriptedDates::default());
    dates
        .libraries
        .lock()
        .unwrap()
        .insert("title-2".into(), "library-2".into());
    for title in [TITLE, "title-2"] {
        dates
            .dates
            .lock()
            .unwrap()
            .insert(title.into(), now + Duration::days(3));
    }
    let shown = dated_pass(&dates, now);

    // Both titles are drawn for Scryer with their countdown: the
    // overlays-off one with the countdown alone.
    let summary = overlays.reconcile_in(&shown).await.unwrap();
    assert_eq!(summary.rendered, 2, "{summary:?}");
    let off = store.state_of(TITLE).await.unwrap().unwrap();
    let on = store.state_of("title-2").await.unwrap().unwrap();
    assert!(off.countdown_only && !on.countdown_only);
    let off_copy = off.output_hash.clone().expect("a countdown copy");
    assert!(change_key_countdown(off.input_hash.as_deref().unwrap()).is_some());
    let served = overlays
        .served_image(TITLE, "w250")
        .await
        .unwrap()
        .expect("served");
    assert_eq!(served.etag, format!("overlay:{off_copy}"));
    let drawn = on.output_hash.clone().unwrap();
    assert!(change_key_countdown(on.input_hash.as_deref().unwrap()).is_some());
    assert!(
        on.fields_json
            .unwrap()
            .contains("\"lifecycle_days_left\":\"3\"")
    );

    // No rule shows dates any more: the overlays-off title goes back to its
    // stored poster and its copies go; the overlays-on title is drawn again
    // without the countdown.
    let summary = overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.rendered, 1, "{summary:?}");
    let off = store.state_of(TITLE).await.unwrap().unwrap();
    assert!(!off.countdown_only && off.output_hash.is_none());
    assert!(
        !dir.path()
            .join("overlays/output")
            .join(TITLE)
            .join("full.avif")
            .exists()
    );
    assert!(
        overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        text(
            &datastore,
            "SELECT poster_local_path AS value FROM titles WHERE id = 'title-1'"
        )
        .await
        .as_deref(),
        Some(ORIGINAL_POSTER_PATH)
    );
    let on = store.state_of("title-2").await.unwrap().unwrap();
    assert_ne!(on.output_hash.as_deref(), Some(drawn.as_str()));
    assert!(change_key_countdown(on.input_hash.as_deref().unwrap()).is_none());
    assert!(
        on.fields_json
            .as_deref()
            .unwrap()
            .contains("\"lifecycle_days_left\":\"\"")
    );
    let served = overlays
        .served_image("title-2", "w250")
        .await
        .unwrap()
        .expect("served");
    assert_eq!(served.etag, format!("overlay:{}", on.output_hash.unwrap()));
}

/// Titles `title-2`, `title-3`, ... in [`LIBRARY`], each with a poster to
/// draw on. Returns their ids.
/// The dated pass with the fixture's facet turned off.
fn frozen_pass(dates: &Arc<ScriptedDates>, now: DateTime<Utc>) -> OverlayPass {
    OverlayPass {
        excluded_facets: vec![MediaFacet::Movie],
        ..dated_pass(dates, now)
    }
}

/// Encodes AVIF on the artwork pool.
#[tokio::test]
async fn a_turned_off_facet_gets_its_originals_back_and_keeps_an_undated_overlay() {
    let (f, server) = jellyfin_kept_fixture().await;
    let now = local_noon();
    let dates = Arc::new(ScriptedDates::default());
    dates
        .dates
        .lock()
        .unwrap()
        .insert(TITLE.into(), now + Duration::days(3));
    let summary = f
        .overlays
        .reconcile_in(&dated_pass(&dates, now))
        .await
        .unwrap();
    assert_eq!(summary.push.pushed, 1, "{summary:?}");
    let key = marker_input_hash(&server.snapshot().0).expect("marker");
    assert!(change_key_countdown(&key).is_some(), "dated: {key}");
    let output = f.overlays_dir().join("output");
    let neighbour = output.join("title-neighbour").join("full.avif");
    std::fs::create_dir_all(neighbour.parent().unwrap()).unwrap();
    std::fs::write(&neighbour, b"kept").unwrap();

    // The facet goes off: the server gets the stored poster back and the
    // push record goes. Scryer's own copy is drawn once without the
    // countdown and still served.
    let frozen = frozen_pass(&dates, now);
    let summary = f.overlays.reconcile_in(&frozen).await.unwrap();
    assert_eq!(
        (summary.push.restored, summary.push.pushed),
        (1, 0),
        "{summary:?}"
    );
    assert_source_put_back(&server.snapshot().0);
    assert!(push_records(&f.store, JELLYFIN_CONNECTION).await.is_empty());
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    let kept = state.input_hash.clone().expect("an overlay is kept");
    assert!(change_key_countdown(&kept).is_none(), "undated: {kept}");
    assert!(!state.countdown_only);
    let served = f
        .overlays
        .served_image(TITLE, "w250")
        .await
        .unwrap()
        .expect("the undated overlay is served");
    assert_eq!(
        served.etag,
        format!("overlay:{}", state.output_hash.clone().unwrap())
    );
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"kept");

    // Again, and on the day's rollover: no draw, no upload, no write.
    let uploads = server.snapshot().1;
    let before = stored_state(&f, TITLE).await;
    let summary = f.overlays.reconcile_in(&frozen).await.unwrap();
    assert_eq!(
        (summary.rendered, summary.push),
        (0, Default::default()),
        "{summary:?}"
    );
    dates.walk_leaves_out.lock().unwrap().insert(TITLE.into());
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &frozen_pass(&dates, now + Duration::days(1)))
        .await
        .unwrap();
    assert_eq!(
        summary.rendered + summary.unchanged + summary.skipped + summary.failed,
        0,
        "{summary:?}"
    );
    assert_eq!(server.snapshot().1, uploads);
    assert_eq!(stored_state(&f, TITLE).await, before);

    // Back on: the countdown is drawn and pushed again.
    dates.walk_leaves_out.lock().unwrap().clear();
    let summary = f
        .overlays
        .reconcile_in(&dated_pass(&dates, now))
        .await
        .unwrap();
    assert_eq!(summary.push.pushed, 1, "{summary:?}");
    let key = marker_input_hash(&server.snapshot().0).expect("marker");
    assert!(change_key_countdown(&key).is_some(), "dated again: {key}");
}

#[tokio::test]
async fn a_turned_off_facet_gets_back_an_undated_pushed_poster_too() {
    let (f, plex) = plex_kept_fixture().await;
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.push.pushed, 1);
    let output_hash = f.store.state_of(TITLE).await.unwrap().unwrap().output_hash;
    assert!(output_hash.is_some());

    // The server gets the stored poster back; Scryer keeps its overlay.
    let frozen = OverlayPass {
        excluded_facets: vec![MediaFacet::Movie],
        ..plain_pass()
    };
    let summary = f.overlays.reconcile_in(&frozen).await.unwrap();
    assert_eq!(summary.push.restored, 1, "{summary:?}");
    let (shown, locked, uploads) = plex.snapshot();
    assert_source_put_back(&shown);
    assert!(!locked);
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());
    assert_eq!(
        f.store.state_of(TITLE).await.unwrap().unwrap().output_hash,
        output_hash
    );

    // Nothing more to do while it stays off.
    let summary = f.overlays.reconcile_in(&frozen).await.unwrap();
    assert_eq!(summary.push, Default::default(), "{summary:?}");
    assert_eq!(plex.snapshot().2, uploads);
}

/// Makes the facet of [`TITLE`], or of its library, one this build cannot
/// read. `title-2` stays readable: in the second case it is moved to a
/// library of its own first.
async fn make_facet_unreadable(f: &KeptFixture, table: &str) {
    if table == "libraries" {
        exec(
            &f.datastore,
            "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
             VALUES ('library-2', 'movie', 'Beside', 'beside', {}, {})",
            vec![SqlArg::Timestamp(Utc::now()), SqlArg::Timestamp(Utc::now())],
        )
        .await;
        f.store
            .set_library_config(&library_switches("library-2", true, false))
            .await
            .unwrap();
        exec(
            &f.datastore,
            "UPDATE titles SET library_id = 'library-2' WHERE id = 'title-2'",
            vec![],
        )
        .await;
        exec(
            &f.datastore,
            "UPDATE libraries SET facet = 'synthetic-facet' WHERE id = {}",
            vec![SqlArg::Text(LIBRARY.into())],
        )
        .await;
    } else {
        exec(
            &f.datastore,
            "UPDATE titles SET facet = 'synthetic-facet' WHERE id = {}",
            vec![SqlArg::Text(TITLE.into())],
        )
        .await;
    }
}

/// Encodes AVIF on the artwork pool.
#[tokio::test]
async fn a_title_whose_facet_cannot_be_read_is_left_alone_beside_one_that_can() {
    for table in ["titles", "libraries"] {
        let (f, server) = jellyfin_kept_fixture().await;
        let now = local_noon();
        let dates = Arc::new(ScriptedDates::default());
        dates
            .dates
            .lock()
            .unwrap()
            .insert(TITLE.into(), now + Duration::days(3));
        let summary = f
            .overlays
            .reconcile_in(&dated_pass(&dates, now))
            .await
            .unwrap();
        assert_eq!(
            (summary.rendered, summary.push.pushed),
            (1, 1),
            "{summary:?}"
        );
        let shown = server.snapshot();
        let state = stored_state(&f, TITLE).await;
        let pushes = format!("{:?}", push_records(&f.store, JELLYFIN_CONNECTION).await);
        let copy = f
            .overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .expect("drawn")
            .etag;

        // Its picture would now change, twice over, and a title beside it
        // has yet to be drawn.
        seed_titles(&f.datastore, 1).await;
        make_facet_unreadable(&f, table).await;
        f.redraw(3840).await;
        dates.dates.lock().unwrap().clear();
        let summary = f
            .overlays
            .reconcile_in(&dated_pass(&dates, now))
            .await
            .unwrap();
        assert_eq!(
            (summary.rendered, summary.failed),
            (1, 0),
            "{table}: {summary:?}"
        );
        assert!(
            f.store
                .state_of("title-2")
                .await
                .unwrap()
                .unwrap()
                .output_hash
                .is_some(),
            "{table}: the title beside it is drawn"
        );

        // Asked for by name, dated, and on the day's rollover.
        dates
            .dates
            .lock()
            .unwrap()
            .insert(TITLE.into(), now + Duration::days(2));
        let pass = dated_pass(&dates, now + Duration::days(1));
        let summary = f
            .overlays
            .process_titles_in(vec![TITLE.to_string()], &pass)
            .await;
        assert_eq!(
            (summary.rendered, summary.failed, summary.push),
            (0, 0, Default::default()),
            "{table}: {summary:?}"
        );
        let summary = f
            .overlays
            .process_library_titles(LIBRARY, &pass)
            .await
            .unwrap();
        assert_eq!(
            (summary.rendered, summary.failed, summary.push),
            (0, 0, Default::default()),
            "{table}: {summary:?}"
        );

        // What was drawn, pushed and recorded before is as it was, and the
        // copy is still served after a restart reads the switches again.
        assert_eq!(server.snapshot(), shown, "{table}");
        assert_eq!(stored_state(&f, TITLE).await, state, "{table}");
        assert_eq!(
            format!("{:?}", push_records(&f.store, JELLYFIN_CONNECTION).await),
            pushes,
            "{table}"
        );
        f.overlays.refresh_enabled_flag().await.unwrap();
        assert_eq!(
            f.overlays
                .served_image(TITLE, "w250")
                .await
                .unwrap()
                .expect("still served")
                .etag,
            copy,
            "{table}"
        );
    }
}

/// Encodes AVIF on the artwork pool.
#[tokio::test]
async fn a_known_title_is_drawn_and_pushed_beside_one_whose_facet_cannot_be_read() {
    let (f, server) = jellyfin_kept_fixture().await;
    seed_titles(&f.datastore, 1).await;
    exec(
        &f.datastore,
        "UPDATE titles SET facet = 'synthetic-facet' WHERE id = 'title-2'",
        vec![],
    )
    .await;
    assert!(f.store.has_unreadable_facets().await.unwrap());
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(
        (summary.rendered, summary.failed, summary.push.pushed),
        (1, 0, 1),
        "{summary:?}"
    );
    assert!(marker_input_hash(&server.snapshot().0).is_some());
    assert!(f.store.state_of("title-2").await.unwrap().is_none());
}

/// The check for an unreadable facet finds one in either table, below,
/// between and above the readable ones, and none among those in any case.
#[tokio::test]
async fn an_unreadable_facet_is_found_in_titles_and_libraries() {
    let (f, _server) = jellyfin_kept_fixture().await;
    for table in ["titles", "libraries"] {
        for (facet, unreadable) in [
            ("anime", false),
            ("series", false),
            ("Movie", false),
            ("aaa", true),
            ("book", true),
            ("music", true),
            ("synthetic-facet", true),
            ("movie", false),
        ] {
            exec(
                &f.datastore,
                &format!("UPDATE {table} SET facet = {{}}"),
                vec![SqlArg::Text(facet.into())],
            )
            .await;
            assert_eq!(
                f.store.has_unreadable_facets().await.unwrap(),
                unreadable,
                "{table} {facet}"
            );
        }
    }
    let plan = SqlRuntime::fetch_all(
        f.datastore.read_exec(),
        &format!(
            "EXPLAIN QUERY PLAN {}",
            scryer_infrastructure_library::overlays::UNREADABLE_FACET_EXISTS_SQL
        ),
        &[],
    )
    .await
    .unwrap()
    .iter()
    .map(|row| row.text("detail").unwrap())
    .collect::<Vec<_>>();
    assert!(
        !plan
            .iter()
            .any(|step| step.starts_with("SCAN unreadable_title")),
        "{plan:?}"
    );
}

/// Encodes AVIF on the artwork pool.
#[tokio::test]
async fn a_turned_off_facet_retires_its_countdown_copies_with_overlays_off() {
    let (f, server) = jellyfin_kept_fixture().await;
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    let poster_path = || {
        text(
            &f.datastore,
            "SELECT poster_local_path AS value FROM titles",
        )
    };
    let now = local_noon();
    let dates = Arc::new(ScriptedDates::default());
    dates
        .dates
        .lock()
        .unwrap()
        .insert(TITLE.into(), now + Duration::days(3));
    let summary = f
        .overlays
        .reconcile_in(&dated_pass(&dates, now))
        .await
        .unwrap();
    assert_eq!(
        (summary.rendered, summary.push.pushed),
        (1, 1),
        "{summary:?}"
    );
    assert!(
        f.store
            .state_of(TITLE)
            .await
            .unwrap()
            .unwrap()
            .countdown_only
    );
    let output = f.overlays_dir().join("output");
    let copies = output.join(TITLE);
    for variant in ["full.avif", "w250.avif", "w70.avif"] {
        assert!(copies.join(variant).is_file(), "{variant}");
    }
    let foreign = copies.join("notes.txt");
    std::fs::write(&foreign, b"kept").unwrap();
    let neighbour = output.join("title-neighbour").join("full.avif");
    std::fs::create_dir_all(neighbour.parent().unwrap()).unwrap();
    std::fs::write(&neighbour, b"kept").unwrap();

    // The facet goes off while the date stands: the copies go, Scryer
    // serves the stored poster and the server gets it back.
    let frozen = frozen_pass(&dates, now);
    let summary = f.overlays.reconcile_in(&frozen).await.unwrap();
    assert_eq!(
        (summary.rendered, summary.push.restored, summary.push.pushed),
        (0, 1, 0),
        "{summary:?}"
    );
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    assert!(!state.countdown_only);
    assert!(state.output_hash.is_none());
    assert!(
        f.overlays_dir()
            .join("masters")
            .join(format!("{TITLE}.avif"))
            .is_file(),
        "the original is kept"
    );
    assert!(
        f.overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(poster_path().await.as_deref(), Some(ORIGINAL_POSTER_PATH));
    for variant in ["full.avif", "w250.avif", "w70.avif"] {
        assert!(!copies.join(variant).exists(), "{variant}");
    }
    assert_eq!(std::fs::read(&foreign).unwrap(), b"kept");
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"kept");
    assert_source_put_back(&server.snapshot().0);
    assert!(push_records(&f.store, JELLYFIN_CONNECTION).await.is_empty());

    // Again, and on the day's rollover: nothing drawn, uploaded or written.
    let uploads = server.snapshot().1;
    let before = stored_state(&f, TITLE).await;
    let summary = f.overlays.reconcile_in(&frozen).await.unwrap();
    assert_eq!(
        (summary.rendered, summary.push),
        (0, Default::default()),
        "{summary:?}"
    );
    dates.walk_leaves_out.lock().unwrap().insert(TITLE.into());
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &frozen_pass(&dates, now + Duration::days(1)))
        .await
        .unwrap();
    assert_eq!(
        summary.rendered + summary.unchanged + summary.skipped + summary.failed,
        0,
        "{summary:?}"
    );
    assert_eq!(server.snapshot().1, uploads);
    assert_eq!(stored_state(&f, TITLE).await, before);
    assert!(!copies.join("full.avif").exists());

    // Back on: the countdown copy is drawn, stored and pushed again.
    dates.walk_leaves_out.lock().unwrap().clear();
    let summary = f
        .overlays
        .reconcile_in(&dated_pass(&dates, now))
        .await
        .unwrap();
    assert_eq!(
        (summary.rendered, summary.push.pushed),
        (1, 1),
        "{summary:?}"
    );
    assert!(
        f.store
            .state_of(TITLE)
            .await
            .unwrap()
            .unwrap()
            .countdown_only
    );
    assert!(copies.join("full.avif").is_file());
}

async fn seed_titles(datastore: &StoreDatastore, count: usize) -> Vec<String> {
    let now = Utc::now();
    let mut ids = Vec::new();
    for n in 2..2 + count {
        let id = format!("title-{n}");
        exec(
            datastore,
            "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             VALUES ({}, {}, 'movie', {}, {}, 'root-1')",
            vec![
                SqlArg::Text(id.clone()),
                SqlArg::Text(format!("Fixture {n}")),
                SqlArg::Timestamp(now),
                SqlArg::Text(LIBRARY.into()),
            ],
        )
        .await;
        exec(
            datastore,
            "INSERT INTO title_images (id, title_id, provider, kind, source_url, source_etag,
                                       source_format, source_width, source_height, created_at, updated_at)
             VALUES ({}, {}, 'tmdb', 'poster', {}, 'etag-1', 'jpeg', 500, 750, {}, {})",
            vec![
                SqlArg::Text(format!("image-{n}")),
                SqlArg::Text(id.clone()),
                SqlArg::Text(format!("https://image.tmdb.org/t/p/w500/{n}.jpg")),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await;
        ids.push(id);
    }
    ids
}

/// The state row of a title as stored, its write time included.
async fn stored_state(f: &KeptFixture, title_id: &str) -> (Option<String>, String) {
    let updated = SqlRuntime::fetch_optional(
        f.datastore.read_exec(),
        "SELECT CAST(updated_at AS TEXT) AS value FROM poster_overlay_state WHERE title_id = {}",
        &[SqlArg::Text(title_id.into())],
    )
    .await
    .unwrap()
    .and_then(|row| row.opt_text("value").unwrap());
    let state = f.store.state_of(title_id).await.unwrap();
    (updated, format!("{state:?}"))
}

fn served_copy(f: &KeptFixture, title_id: &str) -> Vec<u8> {
    std::fs::read(
        f.dir
            .path()
            .join("overlays/output")
            .join(title_id)
            .join("full.avif"),
    )
    .unwrap()
}

#[tokio::test]
async fn a_new_day_redraws_only_the_dated_copies_scryer_serves() {
    let (f, server) = jellyfin_kept_fixture().await;
    let seeded = seed_titles(&f.datastore, 4).await;
    let dated = vec![TITLE.to_string(), seeded[0].clone()];
    let undated = seeded[1..].to_vec();
    let now = local_noon();
    let dates = Arc::new(ScriptedDates::default());
    for title in &dated {
        dates
            .dates
            .lock()
            .unwrap()
            .insert(title.clone(), now + Duration::days(5));
    }

    let summary = f
        .overlays
        .reconcile_in(&dated_pass(&dates, now))
        .await
        .unwrap();
    assert_eq!(summary.rendered, 5, "{summary:?}");
    assert_eq!(summary.push.pushed, 1, "{summary:?}");
    let first_key = f
        .record(JELLYFIN_CONNECTION)
        .await
        .pushed_input_hash
        .unwrap();
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    assert_eq!(state.input_hash.as_deref(), Some(first_key.as_str()));
    let first_etag = state.output_hash.clone().unwrap();
    let first_copy = served_copy(&f, TITLE);
    // The rollover walk lists the dated copies, and none of a frozen facet.
    let walk = |excluded: Vec<MediaFacet>| {
        let store = f.store.clone();
        async move {
            store
                .list_countdown_served_title_ids(LIBRARY, None, 10, &excluded)
                .await
                .unwrap()
        }
    };
    assert_eq!(walk(Vec::new()).await, dated);
    assert!(walk(vec![MediaFacet::Movie]).await.is_empty());
    let mut undated_before = Vec::new();
    for title in &undated {
        undated_before.push((stored_state(&f, title).await, served_copy(&f, title)));
    }

    // The next day: the dated copies count one day less, Scryer's own as
    // well as the pushed one; nothing else is drawn or written.
    let tomorrow = now + Duration::days(1);
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &dated_pass(&dates, tomorrow))
        .await
        .unwrap();
    assert_eq!(summary.rendered, 2, "{summary:?}");
    assert_eq!(summary.push.pushed, 1, "{summary:?}");
    let second_key = f
        .record(JELLYFIN_CONNECTION)
        .await
        .pushed_input_hash
        .unwrap();
    assert_ne!(second_key, first_key);
    assert_eq!(
        marker_input_hash(&server.snapshot().0).as_deref(),
        Some(second_key.as_str())
    );
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    assert_eq!(state.input_hash.as_deref(), Some(second_key.as_str()));
    let days = change_key_countdown(&second_key).expect("dated");
    assert_eq!(days.split('.').nth(1), Some("4"), "{second_key}");
    let second_etag = state.output_hash.clone().unwrap();
    assert_ne!(second_etag, first_etag, "a new ETag");
    assert_ne!(
        served_copy(&f, TITLE),
        first_copy,
        "the copy is drawn again"
    );
    for (title, before) in undated.iter().zip(&undated_before) {
        assert_eq!(
            &(stored_state(&f, title).await, served_copy(&f, title)),
            before,
            "{title} is not touched"
        );
    }

    // The same day again: nothing is drawn or written.
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &dated_pass(&dates, tomorrow))
        .await
        .unwrap();
    assert_eq!(summary.rendered, 0, "{summary:?}");
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    assert_eq!(state.output_hash.as_deref(), Some(second_etag.as_str()));

    // Another countdown style: the dated copies are drawn again with it, the
    // undated ones are not touched.
    let restyled = {
        use scryer_application::overlays::{PosterCountdownStyle, PosterOverlayEngine};
        let probe = tempfile::tempdir().unwrap();
        let engine = OverlayEngine::new(probe.path(), Arc::new(ScriptedFetch::default())).unwrap();
        OverlayPass {
            countdowns: Countdowns::new(
                engine.countdown_style_template(PosterCountdownStyle::Flag),
                std::iter::empty(),
                engine.landscape_countdown_template(PosterCountdownStyle::Flag),
                std::iter::empty(),
            ),
            ..dated_pass(&dates, tomorrow)
        }
    };
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &restyled)
        .await
        .unwrap();
    assert_eq!(summary.rendered, 2, "{summary:?}");
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    assert_ne!(state.output_hash.as_deref(), Some(second_etag.as_str()));
    let restyled_key = state.input_hash.clone().unwrap();
    assert_ne!(restyled_key, second_key);
    assert_eq!(
        change_key_countdown(&restyled_key).and_then(|stamp| stamp.split('.').nth(1)),
        Some("4")
    );
    for (title, before) in undated.iter().zip(&undated_before) {
        assert_eq!(
            &(stored_state(&f, title).await, served_copy(&f, title)),
            before,
            "{title} is not touched"
        );
    }
    let second_etag = state.output_hash.clone().unwrap();

    // The date goes without its title being named: Scryer's copy still
    // shows the countdown, so it is drawn again without one.
    dates.dates.lock().unwrap().remove(TITLE);
    let lost_before = stored_state(&f, &dated[1]).await;
    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &restyled)
        .await
        .unwrap();
    assert!(summary.rendered >= 1, "{summary:?}");
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    let key = state.input_hash.clone().unwrap();
    assert!(change_key_countdown(&key).is_none(), "undated: {key}");
    assert_ne!(state.output_hash.as_deref(), Some(second_etag.as_str()));
    assert_eq!(
        marker_input_hash(&server.snapshot().0).as_deref(),
        Some(key.as_str()),
        "the pushed copy is undated too"
    );
    assert_eq!(
        stored_state(&f, &dated[1]).await,
        lost_before,
        "a title still on its day is not touched"
    );
    for (title, before) in undated.iter().zip(&undated_before) {
        assert_eq!(
            &(stored_state(&f, title).await, served_copy(&f, title)),
            before,
            "{title} is not touched"
        );
    }
}

/// A rollover with nothing to change writes nothing: no state row, no
/// served copy, no push.
#[tokio::test]
async fn an_idle_rollover_writes_nothing() {
    let (f, server) = jellyfin_kept_fixture().await;
    let seeded = seed_titles(&f.datastore, 2).await;
    let mut titles = vec![TITLE.to_string()];
    titles.extend(seeded);
    let now = local_noon();
    let dates = Arc::new(ScriptedDates::default());
    dates
        .dates
        .lock()
        .unwrap()
        .insert(TITLE.into(), now + Duration::days(5));
    f.overlays
        .reconcile_in(&dated_pass(&dates, now))
        .await
        .unwrap();
    // The first rollover of the day settles anything the reconcile left.
    f.overlays
        .process_library_titles(LIBRARY, &dated_pass(&dates, now))
        .await
        .unwrap();
    let uploads = server.snapshot().1;
    let mut before = Vec::new();
    for title in &titles {
        before.push((stored_state(&f, title).await, served_copy(&f, title)));
    }
    let record = format!("{:?}", f.record(JELLYFIN_CONNECTION).await);

    let summary = f
        .overlays
        .process_library_titles(LIBRARY, &dated_pass(&dates, now))
        .await
        .unwrap();
    assert_eq!(summary.rendered, 0, "{summary:?}");
    assert_eq!(summary.push.pushed, 0, "{summary:?}");
    assert_eq!(server.snapshot().1, uploads, "nothing is uploaded");
    assert_eq!(format!("{:?}", f.record(JELLYFIN_CONNECTION).await), record);
    for (title, before) in titles.iter().zip(&before) {
        assert_eq!(
            &(stored_state(&f, title).await, served_copy(&f, title)),
            before,
            "{title}"
        );
    }
}

#[tokio::test]
async fn the_episode_switch_starts_off_and_is_stored_apart_from_the_poster_switch() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    seed(&services.datastore()).await;
    let store = PosterOverlayStore::new(services.datastore());
    let library = |configs: Vec<scryer_application::overlays::PosterOverlayLibraryConfig>| {
        configs
            .into_iter()
            .find(|config| config.library_id == LIBRARY)
            .expect("library is listed")
    };

    let initial = library(store.list_library_configs().await.unwrap());
    assert!(!initial.enabled && !initial.episodes_enabled);

    for (enabled, episodes_enabled) in [(false, true), (true, true), (true, false)] {
        store
            .set_library_config(&library_switches(LIBRARY, enabled, episodes_enabled))
            .await
            .unwrap();
        let stored = library(store.list_library_configs().await.unwrap());
        assert_eq!(
            (stored.enabled, stored.episodes_enabled),
            (enabled, episodes_enabled)
        );
    }
}

/// The disk estimate counts a library's titles, and its episodes with at
/// least one file once each, from indexes on SQLite.
#[tokio::test]
async fn the_disk_estimate_counts_titles_and_episodes_with_a_file_from_indexes() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let now = SqlArg::Timestamp(Utc::now());
    exec(
        &datastore,
        "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
         VALUES ('library-other', 'series', 'Other Fixture', 'other-fixture', {}, {})",
        vec![now.clone(), now.clone()],
    )
    .await;
    for (title, library) in [("series-a", LIBRARY), ("series-other", "library-other")] {
        exec(
            &datastore,
            "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             VALUES ({}, 'Fixture Series', 'series', {}, {}, 'root-1')",
            vec![
                SqlArg::Text(title.into()),
                now.clone(),
                SqlArg::Text(library.into()),
            ],
        )
        .await;
    }
    for (episode, title) in [
        ("ep-primary", "series-a"),
        ("ep-additional", "series-a"),
        ("ep-missing", "series-a"),
        ("ep-other", "series-other"),
    ] {
        exec(
            &datastore,
            "INSERT INTO episodes (id, title_id, episode_type, created_at)
             VALUES ({}, {}, 'standard', {})",
            vec![
                SqlArg::Text(episode.into()),
                SqlArg::Text(title.into()),
                now.clone(),
            ],
        )
        .await;
    }
    for (file, title) in [
        ("file-a-main", "series-a"),
        ("file-a-slot", "series-a"),
        ("file-a-extra", "series-a"),
        ("file-other", "series-other"),
    ] {
        exec(
            &datastore,
            "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at)
             VALUES ({}, {}, {}, 1, {})",
            vec![
                SqlArg::Text(file.into()),
                SqlArg::Text(title.into()),
                SqlArg::Text(format!("/overlay-fixture/{file}.mkv")),
                now.clone(),
            ],
        )
        .await;
    }
    // The first episode has a primary file in two quality profiles; the
    // second only additional ones, one of them the first episode's primary.
    for (file, episode, role, slot) in [
        ("file-a-main", "ep-primary", "primary", ""),
        ("file-a-slot", "ep-primary", "primary", "uhd"),
        ("file-a-extra", "ep-additional", "additional", ""),
        ("file-a-main", "ep-additional", "additional", ""),
        ("file-other", "ep-other", "primary", ""),
    ] {
        exec(
            &datastore,
            "INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot)
             VALUES ({}, {}, {}, {})",
            vec![
                SqlArg::Text(file.into()),
                SqlArg::Text(episode.into()),
                SqlArg::Text(role.into()),
                SqlArg::Text(slot.into()),
            ],
        )
        .await;
    }

    let store = PosterOverlayStore::new(datastore.clone());

    // Per-episode facts: every file linked to the episode, whatever its role
    // or quality profile, in file id order; an episode with no file is left
    // out.
    let episodes = store
        .load_episode_media_facts_for_titles(&["series-a".to_string()])
        .await
        .unwrap();
    let mut keys = episodes.keys().collect::<Vec<_>>();
    keys.sort();
    assert_eq!(keys, vec!["ep-additional", "ep-primary"]);
    let paths = |episode: &str| {
        episodes[episode]
            .iter()
            .map(|facts| facts.file_path.as_deref().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        paths("ep-primary"),
        vec![
            "/overlay-fixture/file-a-main.mkv",
            "/overlay-fixture/file-a-slot.mkv",
        ]
    );
    assert_eq!(
        paths("ep-additional"),
        vec![
            "/overlay-fixture/file-a-extra.mkv",
            "/overlay-fixture/file-a-main.mkv",
        ]
    );
    assert!(
        store
            .load_episode_media_facts_for_titles(&["series-none".to_string()])
            .await
            .unwrap()
            .is_empty()
    );

    assert_eq!(store.count_library_titles(LIBRARY).await.unwrap(), 2);
    assert_eq!(
        store
            .count_library_episodes_with_file(LIBRARY)
            .await
            .unwrap(),
        2
    );
    assert_eq!(store.count_library_titles("library-none").await.unwrap(), 0);

    // Same statements as the store's: every table is read through an index.
    for sql in [
        "EXPLAIN QUERY PLAN SELECT COUNT(*) AS items FROM titles WHERE library_id = {}",
        "EXPLAIN QUERY PLAN SELECT COUNT(*) AS items
           FROM titles t
           JOIN episodes e ON e.title_id = t.id
          WHERE t.library_id = {}
            AND EXISTS (
                SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id
            )",
        "EXPLAIN QUERY PLAN SELECT e.id AS episode_id, f.video_width
           FROM episodes e
           JOIN file_episode_map m ON m.episode_id = e.id
           JOIN media_files f ON f.id = m.file_id
          WHERE e.title_id = {}
          ORDER BY e.id, f.id",
    ] {
        let plan =
            SqlRuntime::fetch_all(datastore.read_exec(), sql, &[SqlArg::Text(LIBRARY.into())])
                .await
                .unwrap()
                .iter()
                .map(|row| row.text("detail").unwrap())
                .collect::<Vec<_>>();
        assert!(
            plan.iter()
                .filter(|step| step.starts_with("SCAN") || step.starts_with("SEARCH"))
                .all(|step| step.contains("USING")),
            "{plan:?}"
        );
        if sql.contains("file_episode_map") {
            for index in ["idx_episodes_title", "idx_file_episode_map_episode "] {
                assert!(
                    plan.iter().any(|step| step.contains(index)),
                    "{index}: {plan:?}"
                );
            }
        }
    }
}

#[tokio::test]
async fn the_deletion_date_setting_starts_off_and_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let store = PosterOverlayStore::new(services.datastore());

    let initial = store.get_settings().await.expect("read settings");
    assert!(
        !initial.show_deletion_dates,
        "off until an operator turns it on"
    );

    let wanted = scryer_application::overlays::PosterOverlaySettings {
        reconcile_interval_seconds: 7_200,
        show_deletion_dates: true,
    };
    store.save_settings(&wanted).await.expect("save settings");
    let stored = store.get_settings().await.expect("read settings");
    assert_eq!(stored, wanted);
}

#[tokio::test]
async fn a_poster_template_keeps_its_countdown_style() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let store = PosterOverlayStore::new(services.datastore());
    let now = chrono::Utc::now();
    let template =
        |id: &str, shape, countdown_style| scryer_application::overlays::PosterOverlayTemplate {
            id: id.into(),
            name: id.into(),
            svg: "<svg/>".into(),
            content_hash: scryer_application::overlays::template_digest("<svg/>"),
            shape,
            countdown_style,
            created_at: now,
            updated_at: now,
        };
    let poster = scryer_application::overlays::OverlayTemplateShape::Poster;
    let episode = scryer_application::overlays::OverlayTemplateShape::Episode;
    for saved in [
        template("flagged", poster, PosterCountdownStyle::Flag),
        template("episode", episode, PosterCountdownStyle::default()),
    ] {
        store.save_template(&saved).await.expect("save template");
    }

    let read = store
        .get_template("flagged")
        .await
        .expect("read template")
        .expect("stored");
    assert_eq!(read.countdown_style, PosterCountdownStyle::Flag);

    // A new style replaces the old one.
    store
        .save_template(&template("flagged", poster, PosterCountdownStyle::Bookmark))
        .await
        .expect("save template");
    // Every template draws a countdown, each listed with its shape.
    let mut styles = store
        .list_template_countdown_styles()
        .await
        .expect("read styles");
    styles.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        styles,
        [
            (
                "episode".to_string(),
                episode,
                PosterCountdownStyle::default()
            ),
            (
                "flagged".to_string(),
                poster,
                PosterCountdownStyle::Bookmark
            ),
        ]
    );
    let listed = store
        .list_template_summaries()
        .await
        .expect("list templates");
    assert!(
        listed
            .iter()
            .any(|t| t.id == "flagged" && t.countdown_style == PosterCountdownStyle::Bookmark)
    );
}

/// Libraries with overlays on and off, titles of two facets in each, push
/// records on connections switched on and off, and overlay states of every
/// kind, for comparing the store's walks with reference statements.
async fn seed_walks(datastore: &StoreDatastore) {
    let now = Utc::now();
    for (library, enabled) in [("walk-a", true), ("walk-b", false), ("walk-c", true)] {
        exec(
            datastore,
            "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
             VALUES ({}, 'movie', {}, {}, {}, {})",
            vec![
                SqlArg::Text(library.into()),
                SqlArg::Text(library.into()),
                SqlArg::Text(library.into()),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await;
        exec(
            datastore,
            "INSERT INTO library_roots (id, library_id, path, normalized_path, created_at, updated_at)
             VALUES ({}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text(format!("{library}-root")),
                SqlArg::Text(library.into()),
                SqlArg::Text(format!("/{library}")),
                SqlArg::Text(format!("/{library}")),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await;
        exec(
            datastore,
            "INSERT INTO poster_overlay_libraries (library_id, enabled, updated_at) VALUES ({}, {}, {})",
            vec![
                SqlArg::Text(library.into()),
                SqlArg::Bool(enabled),
                SqlArg::Timestamp(now),
            ],
        )
        .await;
    }
    for (connection, enabled) in [
        ("walk-on", Some(true)),
        ("walk-off", Some(false)),
        ("walk-none", None),
    ] {
        exec(
            datastore,
            "INSERT INTO media_server_connections (id, provider, display_name, base_url, created_at, updated_at)
             VALUES ({}, 'jellyfin', {}, 'http://walk.local', {}, {})",
            vec![
                SqlArg::Text(connection.into()),
                SqlArg::Text(connection.into()),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await;
        if let Some(enabled) = enabled {
            exec(
                datastore,
                "INSERT INTO poster_overlay_push_connections (connection_id, enabled, updated_at)
                 VALUES ({}, {}, {})",
                vec![
                    SqlArg::Text(connection.into()),
                    SqlArg::Bool(enabled),
                    SqlArg::Timestamp(now),
                ],
            )
            .await;
        }
    }
    // Ids interleave the libraries so a walk in id order crosses them.
    for n in 0..120u32 {
        let id = format!("walk-{:03}", (n * 37) % 120);
        let library = ["walk-a", "walk-b", "walk-c"][(n % 3) as usize];
        let facet = if n % 4 == 0 { "series" } else { "movie" };
        exec(
            datastore,
            "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             VALUES ({}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text(id.clone()),
                SqlArg::Text(format!("Walk {n}")),
                SqlArg::Text(facet.into()),
                SqlArg::Timestamp(now),
                SqlArg::Text(library.into()),
                SqlArg::Text(format!("{library}-root")),
            ],
        )
        .await;
        // No state, a drawn state, a countdown-only state with and without
        // an output.
        if n % 5 != 0 {
            exec(
                datastore,
                "INSERT INTO poster_overlay_state (title_id, output_hash, countdown_only, updated_at)
                 VALUES ({}, {}, {}, {})",
                vec![
                    SqlArg::Text(id.clone()),
                    SqlArg::OptText((n % 7 != 0).then(|| format!("hash-{n}"))),
                    SqlArg::Bool(n % 3 == 1),
                    SqlArg::Timestamp(now),
                ],
            )
            .await;
        }
        for (k, connection) in ["walk-on", "walk-off", "walk-none"].iter().enumerate() {
            if (n as usize + k).is_multiple_of(2) {
                for item in 0..(1 + n % 2) {
                    push_row(datastore, connection, &id, &format!("item-{item}"), n).await;
                }
            }
        }
    }
    // Records of titles that are gone.
    for n in 0..6u32 {
        push_row(datastore, "walk-on", &format!("walk-gone-{n}"), "item-0", n).await;
    }
}

async fn push_row(
    datastore: &StoreDatastore,
    connection: &str,
    title_id: &str,
    item: &str,
    n: u32,
) {
    exec(
        datastore,
        "INSERT INTO poster_overlay_push_state
             (connection_id, title_id, provider_item_id, pushed_input_hash, pushed_countdown,
              updated_at)
         VALUES ({}, {}, {}, {}, {}, {})",
        vec![
            SqlArg::Text(connection.into()),
            SqlArg::Text(title_id.into()),
            SqlArg::Text(item.into()),
            SqlArg::Text(if n % 4 == 1 {
                format!("hash-{n}+2026-01-01.3")
            } else {
                format!("hash-{n}")
            }),
            SqlArg::Bool(n % 4 == 1),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await;
}

#[tokio::test]
async fn store_walks_match_their_reference_statements() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed_walks(&datastore).await;
    let store = PosterOverlayStore::new(datastore.clone());
    let reference = |sql: &'static str, args: Vec<SqlArg>| {
        let datastore = datastore.clone();
        async move {
            SqlRuntime::fetch_all(datastore.read_exec(), sql, &args)
                .await
                .unwrap()
        }
    };
    const PAGE: usize = 7;

    // Titles of overlay-enabled libraries, in id order.
    for excluded in [Vec::new(), vec![MediaFacet::Series]] {
        let mut walked = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let page = store
                .list_enabled_title_ids(after.as_deref(), PAGE, &excluded)
                .await
                .unwrap();
            let Some(last) = page.last().cloned() else {
                break;
            };
            walked.extend(page);
            after = Some(last);
        }
        let expected = reference(
            "SELECT t.id FROM titles t
               JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
              WHERE pol.enabled = {} AND t.facet NOT IN ({})
              ORDER BY t.id",
            vec![
                SqlArg::Bool(true),
                SqlArg::Text(excluded.first().map_or("", MediaFacet::as_str).to_string()),
            ],
        )
        .await
        .iter()
        .map(|row| row.text("id").unwrap())
        .collect::<Vec<_>>();
        assert!(!expected.is_empty());
        assert_eq!(walked, expected, "excluding {excluded:?}");
    }

    // Push records to take back, in key order.
    let mut walked = Vec::new();
    let mut after: Option<(String, String, String)> = None;
    loop {
        let page = store
            .list_inactive_push_states(
                after
                    .as_ref()
                    .map(|(c, t, i)| (c.as_str(), t.as_str(), i.as_str())),
                PAGE,
                &[],
            )
            .await
            .unwrap();
        let Some(last) = page.last() else {
            break;
        };
        after = Some((
            last.connection_id.clone(),
            last.title_id.clone(),
            last.provider_item_id.clone(),
        ));
        walked.extend(
            page.into_iter()
                .map(|state| (state.connection_id, state.title_id, state.provider_item_id)),
        );
    }
    let expected = reference(
        "SELECT p.connection_id, p.title_id, p.provider_item_id
           FROM poster_overlay_push_state p
           LEFT JOIN titles t ON t.id = p.title_id
           LEFT JOIN poster_overlay_push_connections pc ON pc.connection_id = p.connection_id
           LEFT JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
           LEFT JOIN poster_overlay_state s ON s.title_id = p.title_id
          WHERE t.id IS NULL
             OR pc.enabled IS NULL OR pc.enabled = {}
             OR s.title_id IS NULL
             OR (s.countdown_only = {}
                 AND (s.output_hash IS NULL OR pol.enabled IS NULL OR pol.enabled = {}))
          ORDER BY p.connection_id, p.title_id, p.provider_item_id",
        vec![
            SqlArg::Bool(false),
            SqlArg::Bool(false),
            SqlArg::Bool(false),
        ],
    )
    .await
    .iter()
    .map(|row| {
        (
            row.text("connection_id").unwrap(),
            row.text("title_id").unwrap(),
            row.text("provider_item_id").unwrap(),
        )
    })
    .collect::<Vec<_>>();
    assert!(expected.len() > PAGE * 3, "{}", expected.len());
    assert_eq!(walked, expected);

    // Titles of one library whose pushed copy carries a countdown stamp.
    for library in ["walk-a", "walk-b", "walk-c"] {
        let expected = countdown_pushed_titles(&datastore, library).await;
        let mut walked = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let page = store
                .list_countdown_pushed_title_ids(library, after.as_deref(), PAGE)
                .await
                .unwrap();
            let Some(last) = page.last().cloned() else {
                break;
            };
            walked.extend(page);
            after = Some(last);
        }
        assert!(!expected.is_empty(), "{library}");
        assert_eq!(walked, expected, "{library}");
    }

    // The countdown walk reads the push records through their countdown
    // index.
    let plan = SqlRuntime::fetch_all(
        datastore.read_exec(),
        "EXPLAIN QUERY PLAN SELECT p.title_id
           FROM poster_overlay_push_state p
          CROSS JOIN titles t
          WHERE t.id = p.title_id
            AND p.pushed_countdown = {}
            AND p.title_id > {}
            AND t.library_id = {}
          GROUP BY p.title_id
          ORDER BY p.title_id
          LIMIT {}",
        &[
            SqlArg::Bool(true),
            SqlArg::Text(String::new()),
            SqlArg::Text("walk-a".into()),
            SqlArg::I64(PAGE as i64),
        ],
    )
    .await
    .unwrap()
    .iter()
    .map(|row| row.text("detail").unwrap())
    .collect::<Vec<_>>();
    assert!(
        plan.iter()
            .any(|step| step.contains("idx_poster_overlay_push_state_countdown")),
        "{plan:?}"
    );
    assert!(
        !plan.iter().any(|step| step.contains("TEMP B-TREE")),
        "{plan:?}"
    );
}

/// Titles of `library` with a push record whose change key carries a
/// countdown stamp, from the seeded keys, in title order.
async fn countdown_pushed_titles(datastore: &StoreDatastore, library: &str) -> Vec<String> {
    SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT p.title_id, p.pushed_input_hash
           FROM poster_overlay_push_state p
           JOIN titles t ON t.id = p.title_id
          WHERE t.library_id = {}",
        &[SqlArg::Text(library.into())],
    )
    .await
    .unwrap()
    .iter()
    .filter(|row| {
        row.opt_text("pushed_input_hash")
            .unwrap()
            .is_some_and(|key| key.contains('+'))
    })
    .map(|row| row.text("title_id").unwrap())
    .collect::<std::collections::BTreeSet<_>>()
    .into_iter()
    .collect()
}

#[tokio::test]
async fn title_walks_page_like_their_distinct_join_statements() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed_walks(&datastore).await;
    // Badged items: several per title on some titles, across connections,
    // and items of titles that are gone.
    let now = Utc::now();
    for n in 0..150u32 {
        let title_id = if n < 140 {
            format!("walk-{:03}", (n * 11) % 120)
        } else {
            format!("walk-gone-{n}")
        };
        let connection = ["walk-on", "walk-off"][(n % 2) as usize];
        exec(
            &datastore,
            "INSERT INTO poster_overlay_item_state
                 (connection_id, entity_kind, entity_id, title_id, updated_at)
             VALUES ({}, 'episode', {}, {}, {})",
            vec![
                SqlArg::Text(connection.into()),
                SqlArg::Text(format!("episode-{n}")),
                SqlArg::Text(title_id),
                SqlArg::Timestamp(now),
            ],
        )
        .await;
    }
    let store = PosterOverlayStore::new(datastore.clone());
    let old_page = |sql: &'static str, args: Vec<SqlArg>| {
        let datastore = datastore.clone();
        async move {
            SqlRuntime::fetch_all(datastore.read_exec(), sql, &args)
                .await
                .unwrap()
                .iter()
                .map(|row| row.text("title_id").unwrap())
                .collect::<Vec<_>>()
        }
    };
    const PAGE: usize = 5;
    let limit = SqlArg::I64(PAGE as i64);

    for library in [Some("walk-a"), Some("walk-b"), Some("walk-c"), None] {
        // Each page of the store's walk equals the old statement's page from
        // the same keyset.
        let mut after: Option<String> = None;
        let mut pages = 0;
        loop {
            let keyset = SqlArg::Text(after.clone().unwrap_or_default());
            let walked = store
                .list_item_state_title_ids(library, after.as_deref(), PAGE)
                .await
                .unwrap();
            let expected = match library {
                Some(library) => {
                    old_page(
                        "SELECT DISTINCT i.title_id FROM poster_overlay_item_state i
                           JOIN titles t ON t.id = i.title_id
                          WHERE i.title_id > {} AND t.library_id = {}
                          ORDER BY i.title_id
                          LIMIT {}",
                        vec![keyset, SqlArg::Text(library.into()), limit.clone()],
                    )
                    .await
                }
                None => {
                    old_page(
                        "SELECT DISTINCT i.title_id FROM poster_overlay_item_state i
                          WHERE i.title_id > {}
                          ORDER BY i.title_id
                          LIMIT {}",
                        vec![keyset, limit.clone()],
                    )
                    .await
                }
            };
            assert_eq!(walked, expected, "{library:?} after {after:?}");
            let Some(last) = walked.last().cloned() else {
                break;
            };
            after = Some(last);
            pages += 1;
        }
        assert!(pages > 2, "{library:?} walked {pages} pages");

        let Some(library) = library else {
            continue;
        };
        let stamped = countdown_pushed_titles(&datastore, library).await;
        let mut after: Option<String> = None;
        let mut pages = 0;
        loop {
            let walked = store
                .list_countdown_pushed_title_ids(library, after.as_deref(), PAGE)
                .await
                .unwrap();
            let expected = stamped
                .iter()
                .filter(|title| after.as_ref().is_none_or(|after| *title > after))
                .take(PAGE)
                .cloned()
                .collect::<Vec<_>>();
            assert_eq!(walked, expected, "{library} after {after:?}");
            let Some(last) = walked.last().cloned() else {
                break;
            };
            after = Some(last);
            pages += 1;
        }
        assert!(pages > 1, "{library} walked {pages} pages");
    }
}

#[tokio::test]
async fn badge_inputs_match_the_fields_of_the_full_read() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed_walks(&datastore).await;
    // Some titles carry ids, one source per title or several.
    for n in 0..40u32 {
        let title = format!("walk-{n:03}");
        for (k, source) in ["tmdb", "tvdb", "imdb"].iter().enumerate() {
            if !(n as usize + k).is_multiple_of(3) {
                let id = if *source == "imdb" {
                    format!("tt{:07}", 100 + n)
                } else {
                    format!("{}", 100 + n)
                };
                exec(
                    &datastore,
                    "INSERT INTO title_external_ids (id, title_id, source, external_id, created_at)
                     VALUES ({}, {}, {}, {}, {})",
                    vec![
                        SqlArg::Text(format!("ext-{title}-{source}")),
                        SqlArg::Text(title.clone()),
                        SqlArg::Text((*source).into()),
                        SqlArg::Text(id),
                        SqlArg::Timestamp(Utc::now()),
                    ],
                )
                .await;
            }
        }
    }
    let store = PosterOverlayStore::new(datastore.clone());
    // Out of id order, with a title that does not exist.
    let ids = (0..60u32)
        .rev()
        .map(|n| format!("walk-{n:03}"))
        .chain(["walk-missing".to_string()])
        .collect::<Vec<_>>();
    let full = store.load_inputs_many(&ids).await.unwrap();
    let narrow = store.load_badge_inputs_many(&ids).await.unwrap();
    assert_eq!(full.len(), 60);
    let fields = |inputs: &scryer_application::overlays::PosterOverlayInputs| {
        (
            inputs.title_id.clone(),
            inputs.library_id.clone(),
            inputs.overlay_enabled,
            inputs.facet.clone(),
            inputs.tmdb_id.clone(),
            inputs.tvdb_id.clone(),
            inputs.imdb_id.clone(),
        )
    };
    assert_eq!(
        narrow.iter().map(fields).collect::<Vec<_>>(),
        full.iter().map(fields).collect::<Vec<_>>()
    );
    assert!(full.iter().any(|inputs| inputs.tmdb_id.is_some()));
    assert!(full.iter().any(|inputs| !inputs.overlay_enabled));
}

#[tokio::test]
async fn without_an_original_a_preview_picks_a_poster_scryer_serves() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    // A second movie with no poster of its own is never picked.
    let bare = seed_titles(&datastore, 1).await;
    let store = PosterOverlayStore::new(datastore.clone());
    let pick = |facet: Option<&'static str>, title_id: Option<String>| {
        let store = store.clone();
        async move {
            store
                .preview_library_posters(facet, title_id.as_deref(), 8)
                .await
                .unwrap()
                .into_iter()
                .map(|poster| (poster.title_id, poster.name, poster.poster_url))
                .collect::<Vec<_>>()
        }
    };

    let picked = pick(Some("movie"), None).await;
    assert_eq!(picked.len(), 1, "{picked:?}");
    let (id, name, url) = &picked[0];
    assert_eq!((id.as_str(), name.as_str()), (TITLE, "Fixture"));
    assert!(
        url.as_deref()
            .is_some_and(|url| url.ends_with(ORIGINAL_POSTER_PATH)),
        "the editor loads the stored poster by its URL: {url:?}"
    );
    assert_eq!(pick(None, None).await, picked);
    assert!(pick(Some("series"), None).await.is_empty());
    assert_eq!(
        pick(Some("series"), Some(TITLE.into())).await,
        picked,
        "a pinned title is kept"
    );
    assert_eq!(
        pick(Some("movie"), Some(bare[0].clone())).await,
        picked,
        "a pin without a stored poster falls back to a random one"
    );

    // A title Scryer holds no copy of shows its upstream poster.
    let upstream = "https://image.example/fixture-poster.jpg";
    exec(
        &datastore,
        "UPDATE titles SET poster_url = {} WHERE id = {}",
        vec![SqlArg::Text(upstream.into()), SqlArg::Text(bare[0].clone())],
    )
    .await;
    assert_eq!(
        pick(Some("movie"), Some(bare[0].clone())).await,
        [(
            bare[0].clone(),
            "Fixture 2".to_string(),
            Some(upstream.to_string())
        )],
        "the pinned title, on its upstream poster"
    );
}

#[tokio::test]
async fn a_preview_pick_is_a_bounded_run_of_usable_posters() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed_walks(&datastore).await;
    // Most titles with a state have a stored original; a few do not.
    exec(
        &datastore,
        "UPDATE poster_overlay_state SET original_path = 'masters/' || title_id || '.avif'
          WHERE output_hash IS NOT NULL",
        vec![],
    )
    .await;
    let store = PosterOverlayStore::new(datastore.clone());
    let usable = |facet: &'static str| {
        let datastore = datastore.clone();
        async move {
            SqlRuntime::fetch_all(
                datastore.read_exec(),
                "SELECT s.title_id AS value FROM poster_overlay_state s
                   JOIN titles t ON t.id = s.title_id
                  WHERE s.original_path IS NOT NULL AND ({} = '' OR t.facet = {})
                  ORDER BY s.title_id",
                &[SqlArg::Text(facet.into()), SqlArg::Text(facet.into())],
            )
            .await
            .unwrap()
            .iter()
            .map(|row| row.text("value").unwrap())
            .collect::<Vec<_>>()
        }
    };
    for facet in ["", "movie", "series"] {
        let usable = usable(facet).await;
        assert!(usable.len() > 8, "{facet}: the seed has enough posters");
        for _ in 0..20 {
            let picked = store
                .preview_posters((!facet.is_empty()).then_some(facet), None, 8)
                .await
                .unwrap()
                .into_iter()
                .map(|poster| poster.title_id)
                .collect::<Vec<_>>();
            // Eight usable posters of the facet, next to one another in id
            // order, wrapping round from the last to the first.
            assert_eq!(picked.len(), 8, "{facet}");
            let start = usable
                .iter()
                .position(|id| *id == picked[0])
                .expect("a usable poster");
            let run = (0..8)
                .map(|k| usable[(start + k) % usable.len()].clone())
                .collect::<Vec<_>>();
            assert_eq!(picked, run, "{facet}");
        }
        // Asking for more than there are returns each of them once.
        let mut all = store
            .preview_posters((!facet.is_empty()).then_some(facet), None, 10_000)
            .await
            .unwrap()
            .into_iter()
            .map(|poster| poster.title_id)
            .collect::<Vec<_>>();
        all.sort();
        assert_eq!(all, usable, "{facet}");
    }
}

#[tokio::test]
async fn inputs_carry_the_external_ids_the_indexed_source_read_gives() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let mut title_ids = vec![TITLE.to_string()];
    title_ids.extend(seed_titles(&datastore, 300).await);
    let now = Utc::now();
    // Some titles have two ids of a source, some none, and every title has
    // an id of a source the inputs do not read.
    for (n, title_id) in title_ids.iter().enumerate() {
        let mut ids = vec![
            ("anidb", format!("a{n}")),
            ("tmdb", format!("{}", 1000 + n)),
        ];
        if n % 4 == 0 {
            ids.push(("tmdb", format!("{}", 9000 + n)));
        }
        if n % 2 == 0 {
            ids.push(("tvdb", format!("{}", 5000 + n)));
        }
        if n % 3 == 0 {
            ids.push(("imdb", format!("tt{:07}", n)));
            ids.push(("imdb", format!("tt{:07}", 100_000 + n)));
        }
        for (k, (source, external_id)) in ids.into_iter().enumerate() {
            exec(
                &datastore,
                "INSERT INTO title_external_ids (id, title_id, source, external_id, created_at)
                 VALUES ({}, {}, {}, {}, {})",
                vec![
                    SqlArg::Text(format!("ext-{n}-{k}")),
                    SqlArg::Text(title_id.clone()),
                    SqlArg::Text(source.into()),
                    SqlArg::Text(external_id),
                    SqlArg::Timestamp(now),
                ],
            )
            .await;
        }
    }
    // The statement as it was, with the source on the index.
    let mut expected = HashMap::new();
    for row in SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT t.id,
                (SELECT MIN(x.external_id) FROM title_external_ids x
                  WHERE x.title_id = t.id AND x.source = 'tmdb') AS tmdb_id,
                (SELECT MIN(x.external_id) FROM title_external_ids x
                  WHERE x.title_id = t.id AND x.source = 'tvdb') AS tvdb_id,
                (SELECT MIN(x.external_id) FROM title_external_ids x
                  WHERE x.title_id = t.id AND x.source = 'imdb') AS imdb_id
           FROM titles t",
        &[],
    )
    .await
    .unwrap()
    {
        expected.insert(
            row.text("id").unwrap(),
            (
                row.opt_text("tmdb_id").unwrap(),
                row.opt_text("tvdb_id").unwrap(),
                row.opt_text("imdb_id").unwrap(),
            ),
        );
    }
    assert_eq!(expected.len(), title_ids.len());
    assert!(expected.values().any(|ids| ids.1.is_none()));
    let store = PosterOverlayStore::new(datastore.clone());
    let ids_of = |inputs: Vec<scryer_application::overlays::PosterOverlayInputs>| {
        inputs
            .into_iter()
            .map(|inputs| {
                (
                    inputs.title_id,
                    (inputs.tmdb_id, inputs.tvdb_id, inputs.imdb_id),
                )
            })
            .collect::<HashMap<_, _>>()
    };
    assert_eq!(
        ids_of(store.load_inputs_many(&title_ids).await.unwrap()),
        expected
    );
    assert_eq!(
        ids_of(store.load_badge_inputs_many(&title_ids).await.unwrap()),
        expected
    );
}

// ── Housekeeping purge of masters and rendered copies ─────────────────────

/// A title rendered in an overlay library, with files of another title and
/// of other kinds planted around it that no purge of this title may touch.
struct PurgeFixture {
    _services: SqliteServices,
    datastore: StoreDatastore,
    dir: tempfile::TempDir,
    store: Arc<PosterOverlayStore>,
    overlays: AppPosterOverlayServices,
    fetch: Arc<ScriptedFetch>,
}

/// Files under the overlay root that belong to something else.
const UNRELATED: [&str; 6] = [
    "masters/title-2.avif",
    "masters/.title-2.avif.tmp",
    "output/title-2/full.avif",
    "output/title-2/w250.avif",
    "item-originals/plex-1/season/s-1.jpg",
    "collections/logo-1.png",
];

impl PurgeFixture {
    fn path(&self, relative: &str) -> std::path::PathBuf {
        self.dir.path().join("overlays").join(relative)
    }

    fn master(&self) -> std::path::PathBuf {
        self.path(&format!("masters/{TITLE}.avif"))
    }

    fn outputs(&self) -> std::path::PathBuf {
        self.path(&format!("output/{TITLE}"))
    }

    fn assert_unrelated_survive(&self) {
        for relative in UNRELATED {
            assert_eq!(
                std::fs::read(self.path(relative))
                    .unwrap_or_else(|error| panic!("{relative} must survive: {error}")),
                relative.as_bytes(),
            );
        }
    }

    async fn mark(&self) -> Option<String> {
        text(
            &self.datastore,
            "SELECT CAST(purge_marked_at AS TEXT) AS value FROM poster_overlay_state",
        )
        .await
    }
}

async fn purge_fixture() -> PurgeFixture {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(dir.path(), fetch.clone()).unwrap()),
    );
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    assert_eq!(
        overlays.reconcile_in(&plain_pass()).await.unwrap().rendered,
        1
    );
    let fixture = PurgeFixture {
        _services: services,
        datastore,
        dir,
        store,
        overlays,
        fetch,
    };
    for relative in UNRELATED {
        let path = fixture.path(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, relative.as_bytes()).unwrap();
    }
    assert!(fixture.master().is_file());
    assert!(fixture.outputs().join("full.avif").is_file());
    assert_eq!(fixture.mark().await, None);
    fixture
}

#[tokio::test]
async fn turning_overlays_off_marks_the_files_and_housekeeping_removes_them() {
    let f = purge_fixture().await;
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    assert!(
        f.mark().await.is_some(),
        "turning overlays off marks the title"
    );

    // Nothing goes at once, not even through a pass.
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(f.master().is_file() && f.outputs().join("full.avif").is_file());

    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 1);
    assert!(f.store.state_of(TITLE).await.unwrap().is_none());
    assert!(!f.master().exists());
    assert!(!f.outputs().exists());
    f.assert_unrelated_survive();

    // A second run finds nothing.
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 0);
    f.assert_unrelated_survive();
}

#[tokio::test]
async fn turning_overlays_back_on_before_housekeeping_reuses_the_files() {
    let f = purge_fixture().await;
    let served = f
        .overlays
        .served_image(TITLE, "w250")
        .await
        .unwrap()
        .unwrap();
    let fetches = f.fetch.fetches();
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    assert!(
        f.overlays
            .served_image(TITLE, "w250")
            .await
            .unwrap()
            .is_none()
    );
    f.store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    assert_eq!(
        f.mark().await,
        None,
        "turning overlays back on clears the mark"
    );

    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 0);
    assert!(f.master().is_file() && f.outputs().join("full.avif").is_file());
    let summary = f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_eq!(summary.rendered, 0, "the kept overlay is current");
    assert_eq!(f.fetch.fetches(), fetches, "nothing is fetched again");
    let again = f
        .overlays
        .served_image(TITLE, "w250")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(again.etag, served.etag);
    assert_eq!(again.bytes, served.bytes);
    f.assert_unrelated_survive();
}

#[tokio::test]
async fn reverting_marks_the_files_and_housekeeping_removes_them() {
    let f = purge_fixture().await;
    assert_eq!(f.overlays.revert_all().await.unwrap(), 1);
    assert!(f.mark().await.is_some());
    assert!(f.master().is_file() && f.outputs().join("full.avif").is_file());
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 1);
    assert!(!f.master().exists() && !f.outputs().exists());
    f.assert_unrelated_survive();
}

#[tokio::test]
async fn a_database_failure_before_the_purge_keeps_the_files() {
    let f = purge_fixture().await;
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    exec(
        &f.datastore,
        "CREATE TRIGGER refuse_overlay_purge BEFORE DELETE ON poster_overlay_state
         BEGIN SELECT RAISE(ABORT, 'synthetic purge failure'); END",
        vec![],
    )
    .await;
    assert!(f.overlays.purge_marked_posters().await.is_err());
    assert!(f.store.state_of(TITLE).await.unwrap().is_some());
    assert!(f.master().is_file() && f.outputs().join("full.avif").is_file());
    f.assert_unrelated_survive();

    exec(&f.datastore, "DROP TRIGGER refuse_overlay_purge", vec![]).await;
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 1);
    assert!(!f.master().exists() && !f.outputs().exists());
}

#[tokio::test]
async fn a_file_already_missing_does_not_stop_the_purge() {
    let f = purge_fixture().await;
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    std::fs::remove_file(f.master()).unwrap();
    std::fs::remove_file(f.outputs().join("w250.avif")).unwrap();
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 1);
    assert!(f.store.state_of(TITLE).await.unwrap().is_none());
    assert!(!f.outputs().exists());
    f.assert_unrelated_survive();
}

/// Countdown copies at housekeeping, kept apart from the master purge so the
/// two can be judged on their own.
#[tokio::test]
async fn a_countdown_row_loses_its_old_overlay_and_keeps_its_master() {
    let f = purge_fixture().await;
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    exec(
        &f.datastore,
        "UPDATE poster_overlay_state SET countdown_only = {}",
        vec![SqlArg::Bool(true)],
    )
    .await;

    // A failed clear keeps the row's overlay and every file.
    exec(
        &f.datastore,
        "CREATE TRIGGER refuse_countdown_clear BEFORE UPDATE ON poster_overlay_state
         BEGIN SELECT RAISE(ABORT, 'synthetic clear failure'); END",
        vec![],
    )
    .await;
    assert!(f.overlays.purge_marked_posters().await.is_err());
    let state = f.store.state_of(TITLE).await.unwrap().unwrap();
    assert!(state.output_hash.is_some());
    assert!(f.master().is_file() && f.outputs().join("full.avif").is_file());
    exec(&f.datastore, "DROP TRIGGER refuse_countdown_clear", vec![]).await;

    // A copy that shows a live countdown is what Scryer and the servers
    // show: housekeeping leaves it.
    exec(
        &f.datastore,
        "UPDATE poster_overlay_state SET served_countdown = {}",
        vec![SqlArg::Bool(true)],
    )
    .await;
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 0);
    assert!(f.master().is_file() && f.outputs().join("full.avif").is_file());
    exec(
        &f.datastore,
        "UPDATE poster_overlay_state SET served_countdown = {}",
        vec![SqlArg::Bool(false)],
    )
    .await;

    // Turned back on before housekeeping: nothing is cleared.
    f.store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 0);
    assert!(f.outputs().join("full.avif").is_file());
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();

    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 1);
    let state = f.store.state_of(TITLE).await.unwrap().expect("row kept");
    assert!(state.countdown_only && state.output_hash.is_none());
    assert!(
        f.master().is_file(),
        "the countdown is drawn from the master"
    );
    assert!(!f.outputs().exists());
    f.assert_unrelated_survive();
    // Nothing is left to clear.
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 0);
}

#[tokio::test]
async fn a_failed_server_revert_keeps_the_master_until_it_succeeds() {
    let (f, plex) = plex_kept_fixture().await;
    let master = f.overlays_dir().join(format!("masters/{TITLE}.avif"));
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(has_marker(&plex.snapshot().0));

    plex.upload_fails.store(true, Ordering::SeqCst);
    f.store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert!(has_marker(&plex.snapshot().0), "the revert failed");
    assert_eq!(push_records(&f.store, PLEX_CONNECTION).await.len(), 1);
    // The marked row that cannot go yet is not written either.
    let updated = || {
        text(
            &f.datastore,
            "SELECT CAST(updated_at AS TEXT) AS value FROM poster_overlay_state",
        )
    };
    let written = updated().await;
    assert!(written.is_some());
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 0);
    assert_eq!(updated().await, written);
    assert!(master.is_file(), "kept for the revert still owed");

    plex.upload_fails.store(false, Ordering::SeqCst);
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_source_put_back(&plex.snapshot().0);
    assert!(push_records(&f.store, PLEX_CONNECTION).await.is_empty());
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 1);
    assert!(!master.exists());
}

#[tokio::test]
async fn turning_push_off_keeps_the_master() {
    let (f, plex) = plex_kept_fixture().await;
    let master = f.overlays_dir().join(format!("masters/{TITLE}.avif"));
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    set_push(&f.store, &f.overlays, PLEX_CONNECTION, false).await;
    f.overlays.reconcile_in(&plain_pass()).await.unwrap();
    assert_source_put_back(&plex.snapshot().0);
    assert!(master.is_file());
    assert_eq!(f.overlays.purge_marked_posters().await.unwrap(), 0);
    assert!(master.is_file() && f.overlays_dir().join("output").join(TITLE).is_dir());
}

#[tokio::test]
async fn a_deleted_title_loses_its_master_and_copies_only() {
    let f = purge_fixture().await;
    exec(
        &f.datastore,
        "DELETE FROM titles WHERE id = {}",
        vec![SqlArg::Text(TITLE.into())],
    )
    .await;
    assert_eq!(f.overlays.pass_title(TITLE).await, Outcome::Skipped);
    assert!(!f.master().exists() && !f.outputs().exists());
    f.assert_unrelated_survive();
}

/// An overlay is served only on the poster it was drawn on: a token issued
/// for another poster address gets none, and once the title presents other
/// artwork the old render is not served until it is drawn again.
#[tokio::test]
async fn overlays_are_served_only_for_the_poster_they_were_drawn_on() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let drawn_on = "https://image.tmdb.org/t/p/w500/a.jpg";
    exec(
        &datastore,
        "UPDATE titles SET poster_url = {} WHERE id = {}",
        vec![SqlArg::Text(drawn_on.into()), SqlArg::Text(TITLE.into())],
    )
    .await;

    let fetch = Arc::new(ScriptedFetch::default());
    fetch.serve(poster(10));
    let store = Arc::new(PosterOverlayStore::new(datastore.clone()));
    let overlays = AppPosterOverlayServices::new(
        store.clone(),
        Arc::new(OverlayEngine::new(dir.path(), fetch.clone()).unwrap()),
    );
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    rendered_hash(overlays.pass_title(TITLE).await);

    let served_for = |presented: Option<&'static str>| {
        let overlays = &overlays;
        async move {
            matches!(
                overlays
                    .image_or_answer(TITLE, "w250", presented, |etag| Some(etag.to_string()))
                    .await
                    .unwrap(),
                PosterOverlayImageRead::Answered(_)
            )
        }
    };
    assert!(served_for(None).await);
    assert!(served_for(Some(drawn_on)).await);
    assert!(
        !served_for(Some("https://image.tmdb.org/t/p/w500/other.jpg")).await,
        "a token for another poster gets no overlay"
    );

    // Hydration moves the poster address; the artwork job has not adopted
    // it. The renderer still draws on the stored image, so the last overlay
    // keeps being served and nothing is redrawn.
    let adopted = "https://image.tmdb.org/t/p/w500/b.jpg";
    exec(
        &datastore,
        "UPDATE titles SET poster_url = {} WHERE id = {}",
        vec![SqlArg::Text(adopted.into()), SqlArg::Text(TITLE.into())],
    )
    .await;
    assert!(
        served_for(None).await,
        "the overlay of the stored image stays served until adoption"
    );
    assert!(served_for(Some(adopted)).await);
    assert!(
        !served_for(Some("https://image.tmdb.org/t/p/w500/other.jpg")).await,
        "an unrelated address gets no overlay"
    );
    let fetches = fetch.fetches();
    assert!(
        matches!(overlays.pass_title(TITLE).await, Outcome::Unchanged),
        "an address not adopted yet is not drawn on"
    );
    assert_eq!(fetch.fetches(), fetches);

    // Adoption stores the new image: the old overlay is of the earlier
    // poster now.
    exec(
        &datastore,
        "UPDATE title_images SET source_url = {}, source_etag = 'etag-2' WHERE id = 'image-1'",
        vec![SqlArg::Text(adopted.into())],
    )
    .await;
    assert!(
        !served_for(None).await,
        "the render is of the earlier poster"
    );
    assert!(!served_for(Some(drawn_on)).await);
    assert!(!served_for(Some(adopted)).await);

    // Drawn again on the adopted poster, it is served for it.
    fetch.serve(poster(40));
    rendered_hash(overlays.pass_title(TITLE).await);
    assert!(served_for(None).await);
    assert!(served_for(Some(adopted)).await);
    assert!(!served_for(Some(drawn_on)).await);
}

/// Many titles' states and presented posters are saved in statements of many
/// rows: a title deleted in the meantime gets no row, a title saved twice
/// keeps its last state and poster, and a first row in a library with
/// overlays on is not marked for housekeeping while one in a library with
/// them off is.
#[tokio::test]
async fn many_overlay_states_save_together_and_keep_their_guards() {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    let datastore = services.datastore();
    seed(&datastore).await;
    let store = PosterOverlayStore::new(datastore.clone());
    store
        .set_library_config(&library_switches(LIBRARY, true, false))
        .await
        .unwrap();
    let now = Utc::now();
    let ids: Vec<String> = (0..100)
        .map(|index| format!("title-b-{index:03}"))
        .collect();
    for id in &ids {
        exec(
            &datastore,
            "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             VALUES ({}, 'Fixture', 'movie', {}, {}, 'root-1')",
            vec![
                SqlArg::Text(id.clone()),
                SqlArg::Timestamp(now),
                SqlArg::Text(LIBRARY.into()),
            ],
        )
        .await;
    }
    let state = |id: &str, output: &str| scryer_application::overlays::PosterOverlayState {
        title_id: id.to_string(),
        output_hash: Some(output.to_string()),
        ..Default::default()
    };
    let mut states: Vec<_> = ids.iter().map(|id| state(id, "first")).collect();
    states.push(state("title-gone", "first"));
    states.push(state("title-b-005", "second"));
    let mut presented: Vec<(String, String)> = ids
        .iter()
        .map(|id| (id.clone(), "00000000000000a1".to_string()))
        .collect();
    presented.push(("title-b-005".to_string(), "00000000000000b2".to_string()));
    store.save_states(&states, &presented).await.unwrap();

    assert_eq!(
        text(
            &datastore,
            "SELECT CAST(COUNT(*) AS TEXT) AS value FROM poster_overlay_state"
        )
        .await
        .as_deref(),
        Some("100")
    );
    assert_eq!(
        text(
            &datastore,
            "SELECT CAST(COUNT(*) AS TEXT) AS value FROM poster_overlay_state
              WHERE purge_marked_at IS NOT NULL"
        )
        .await
        .as_deref(),
        Some("0")
    );
    assert_eq!(
        text(
            &datastore,
            "SELECT output_hash AS value FROM poster_overlay_state WHERE title_id = 'title-b-005'"
        )
        .await
        .as_deref(),
        Some("second")
    );
    let presented_path = |id: &str| {
        let datastore = datastore.clone();
        let sql = format!("SELECT poster_local_path AS value FROM titles WHERE id = '{id}'");
        async move { text(&datastore, &sql).await.unwrap_or_default() }
    };
    assert!(
        presented_path("title-b-005")
            .await
            .contains("00000000000000b2")
    );
    assert!(
        presented_path("title-b-099")
            .await
            .contains("00000000000000a1")
    );
    assert_eq!(presented_path(TITLE).await, ORIGINAL_POSTER_PATH);

    // A first row while the library has overlays off is marked; a row that
    // exists keeps its mark.
    store
        .set_library_config(&library_switches(LIBRARY, false, false))
        .await
        .unwrap();
    store
        .save_states(&[state(TITLE, "first"), state("title-b-001", "third")], &[])
        .await
        .unwrap();
    assert!(
        text(
            &datastore,
            &format!(
                "SELECT CAST(purge_marked_at AS TEXT) AS value FROM poster_overlay_state
                  WHERE title_id = '{TITLE}'"
            ),
        )
        .await
        .is_some()
    );
    assert_eq!(
        text(
            &datastore,
            "SELECT output_hash AS value FROM poster_overlay_state WHERE title_id = 'title-b-001'"
        )
        .await
        .as_deref(),
        Some("third")
    );
}
