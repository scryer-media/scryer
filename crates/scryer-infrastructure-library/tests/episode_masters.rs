//! Episode masters against a real SQLite datastore and the real image
//! pipeline: which episodes need a master, how fetches are recorded, where
//! the files go, and what the stored images look like. Sources come from a
//! scripted fetch; no image host is contacted.

#![cfg(feature = "image-processing")]
// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use chrono::{Duration, Utc};
#[path = "../src/test_jpeg.rs"]
#[allow(dead_code)]
mod test_jpeg;

use image::{ImageFormat, Rgb, RgbImage};
use scryer_application::overlays::{
    AppPosterOverlayServices, EpisodeMasterCandidate, EpisodeMasterCleanup, EpisodeMasterDueRetry,
    EpisodeMasterFetch, EpisodeMasterFileRef, EpisodeMasterFiles, EpisodeMasterImage,
    EpisodeMasterLibraryCounts, EpisodeMasterMade, EpisodeMasterOutcome, EpisodeMasterPassCounts,
    EpisodeMasterRemoval, EpisodeMasterRequest, EpisodeMasterScope, EpisodeMasterSweep,
    EpisodeMasterVariant, EpisodeOverlayRender, OverlayTemplateShape, PosterOverlayImageRead,
    PosterOverlayLibraryUpdate, PosterOverlayRepository, PosterOverlayTemplate, reasons,
    template_digest,
};
use scryer_application::{AppError, AppResult};
use scryer_domain::MediaFacet;
use scryer_infrastructure_datastore::SqliteServices;
use scryer_infrastructure_library::overlays::{
    EpisodeMasterEngine, HttpOverlaySourceFetch, OverlayEngine, OverlaySourceFetch,
    PosterOverlayStore,
};
use scryer_infrastructure_sql::runtime::{SqlArg, SqlRuntime, StoreDatastore};

/// Counts live Rust heap bytes and their peak, for the sweep measurement.
/// Each test runs in its own process under nextest, so the peak is that
/// test's own.
struct CountingAllocator;

static HEAP_LIVE: AtomicUsize = AtomicUsize::new(0);
static HEAP_PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed straight to the system allocator; the
// counters only observe sizes.
unsafe impl std::alloc::GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        // SAFETY: the caller's layout contract is forwarded unchanged.
        let pointer = unsafe { std::alloc::System.alloc(layout) };
        if !pointer.is_null() {
            let live = HEAP_LIVE.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            HEAP_PEAK.fetch_max(live, Ordering::Relaxed);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: std::alloc::Layout) {
        // SAFETY: the pointer came from `alloc` above with this layout.
        unsafe { std::alloc::System.dealloc(pointer, layout) };
        HEAP_LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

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

const SERIES_LIBRARY: &str = "library-series";
const ANIME_LIBRARY: &str = "library-anime";
const PLAIN_LIBRARY: &str = "library-plain";

async fn exec(datastore: &StoreDatastore, sql: &str, args: Vec<SqlArg>) {
    SqlRuntime::execute_write(datastore, "episode_master_fixture", sql, args)
        .await
        .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
}

async fn services() -> (tempfile::TempDir, StoreDatastore) {
    let dir = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(dir.path().join("scryer.db").to_string_lossy())
        .await
        .expect("sqlite services");
    (dir, services.datastore())
}

async fn library(datastore: &StoreDatastore, id: &str, facet: &str) {
    let now = SqlArg::Timestamp(Utc::now());
    exec(
        datastore,
        "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
         VALUES ({}, {}, {}, {}, {}, {})",
        vec![
            SqlArg::Text(id.into()),
            SqlArg::Text(facet.into()),
            SqlArg::Text(format!("Fixture {id}")),
            SqlArg::Text(id.into()),
            now.clone(),
            now.clone(),
        ],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO library_roots (id, library_id, path, normalized_path, created_at, updated_at)
         VALUES ({}, {}, {}, {}, {}, {})",
        vec![
            SqlArg::Text(format!("root-{id}")),
            SqlArg::Text(id.into()),
            SqlArg::Text(format!("/{id}")),
            SqlArg::Text(format!("/{id}")),
            now.clone(),
            now,
        ],
    )
    .await;
}

async fn title(datastore: &StoreDatastore, id: &str, facet: &str, library_id: &str) {
    exec(
        datastore,
        "INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
         VALUES ({}, 'Fixture Series', {}, {}, {}, {})",
        vec![
            SqlArg::Text(id.into()),
            SqlArg::Text(facet.into()),
            SqlArg::Timestamp(Utc::now()),
            SqlArg::Text(library_id.into()),
            SqlArg::Text(format!("root-{library_id}")),
        ],
    )
    .await;
}

async fn episode(datastore: &StoreDatastore, id: &str, title_id: &str, image_url: Option<&str>) {
    exec(
        datastore,
        "INSERT INTO episodes (id, title_id, episode_type, image_url, created_at)
         VALUES ({}, {}, 'standard', {}, {})",
        vec![
            SqlArg::Text(id.into()),
            SqlArg::Text(title_id.into()),
            SqlArg::OptText(image_url.map(str::to_string)),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await;
}

async fn file(datastore: &StoreDatastore, episode_id: &str, title_id: &str, role: &str) {
    let file_id = format!("file-{episode_id}-{role}");
    exec(
        datastore,
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at)
         VALUES ({}, {}, {}, 1, {})",
        vec![
            SqlArg::Text(file_id.clone()),
            SqlArg::Text(title_id.into()),
            SqlArg::Text(format!("/episode-fixture/{file_id}.mkv")),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot)
         VALUES ({}, {}, {}, '')",
        vec![
            SqlArg::Text(file_id),
            SqlArg::Text(episode_id.into()),
            SqlArg::Text(role.into()),
        ],
    )
    .await;
}

fn still_url(episode_id: &str) -> String {
    format!("https://image.tmdb.org/t/p/w300/{episode_id}.jpg")
}

fn ready(episode_id: &str, title_id: &str) -> EpisodeMasterFetch {
    EpisodeMasterFetch {
        episode_id: episode_id.into(),
        title_id: title_id.into(),
        source_identity: format!("identity-{episode_id}"),
        outcome: EpisodeMasterOutcome::Ready {
            master: EpisodeMasterImage {
                width: 1280,
                height: 720,
                digest: format!("master-{episode_id}"),
            },
            small: EpisodeMasterImage {
                width: 300,
                height: 168,
                digest: format!("small-{episode_id}"),
            },
        },
        at: Utc::now(),
    }
}

fn failed(
    episode_id: &str,
    title_id: &str,
    retry_after: chrono::DateTime<Utc>,
) -> EpisodeMasterFetch {
    EpisodeMasterFetch {
        episode_id: episode_id.into(),
        title_id: title_id.into(),
        source_identity: format!("identity-{episode_id}"),
        outcome: EpisodeMasterOutcome::Failed {
            reason: "OVERLAY_EPISODE_STILL_UNAVAILABLE".into(),
            retry_after,
        },
        at: Utc::now(),
    }
}

fn ids(candidates: &[EpisodeMasterCandidate]) -> Vec<&str> {
    candidates
        .iter()
        .map(|candidate| candidate.episode_id.as_str())
        .collect()
}

async fn failure_count(datastore: &StoreDatastore, episode_id: &str) -> Option<i64> {
    SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT failure_count FROM poster_overlay_episode_masters WHERE episode_id = {}",
        &[SqlArg::Text(episode_id.into())],
    )
    .await
    .unwrap()
    .map(|row| row.i64("failure_count").unwrap())
}

/// Three libraries: series and anime with episode overlays on, and a series
/// library with them off. `series-a` holds every kind of episode.
async fn seed(datastore: &StoreDatastore) -> PosterOverlayStore {
    library(datastore, SERIES_LIBRARY, "series").await;
    library(datastore, ANIME_LIBRARY, "anime").await;
    library(datastore, PLAIN_LIBRARY, "series").await;
    title(datastore, "series-a", "series", SERIES_LIBRARY).await;
    title(datastore, "anime-a", "anime", ANIME_LIBRARY).await;
    title(datastore, "plain-a", "series", PLAIN_LIBRARY).await;

    for (id, image) in [
        ("ep-ready", true),
        ("ep-no-still", false),
        ("ep-no-file", true),
        ("ep-additional-only", true),
        ("ep-wanted", true),
    ] {
        let url = still_url(id);
        episode(datastore, id, "series-a", image.then_some(url.as_str())).await;
    }
    file(datastore, "ep-ready", "series-a", "primary").await;
    file(datastore, "ep-no-still", "series-a", "primary").await;
    file(datastore, "ep-additional-only", "series-a", "additional").await;
    file(datastore, "ep-wanted", "series-a", "primary").await;
    episode(
        datastore,
        "ep-anime",
        "anime-a",
        Some(&still_url("ep-anime")),
    )
    .await;
    file(datastore, "ep-anime", "anime-a", "primary").await;
    episode(
        datastore,
        "ep-plain",
        "plain-a",
        Some(&still_url("ep-plain")),
    )
    .await;
    file(datastore, "ep-plain", "plain-a", "primary").await;

    let store = PosterOverlayStore::new(datastore.clone());
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, true))
        .await
        .unwrap();
    store
        .set_library_config(&library_switches(ANIME_LIBRARY, true, true))
        .await
        .unwrap();
    store
        .set_library_config(&library_switches(PLAIN_LIBRARY, true, false))
        .await
        .unwrap();
    store
}

#[tokio::test]
async fn only_titles_of_libraries_with_episode_overlays_on_are_paged() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;

    let all = store
        .list_episode_master_title_ids(None, 10, &[], None)
        .await
        .unwrap();
    assert_eq!(all, vec!["anime-a", "series-a"]);

    let first = store
        .list_episode_master_title_ids(None, 1, &[], None)
        .await
        .unwrap();
    assert_eq!(first, vec!["anime-a"]);
    let next = store
        .list_episode_master_title_ids(Some("anime-a"), 1, &[], None)
        .await
        .unwrap();
    assert_eq!(next, vec!["series-a"]);

    let without_anime = store
        .list_episode_master_title_ids(None, 10, &[MediaFacet::Anime], None)
        .await
        .unwrap();
    assert_eq!(without_anime, vec!["series-a"]);

    // One library's titles, and none of a library with the switch off.
    let series = store
        .list_episode_master_title_ids(None, 10, &[], Some(SERIES_LIBRARY))
        .await
        .unwrap();
    assert_eq!(series, vec!["series-a"]);
    assert!(
        store
            .list_episode_master_title_ids(None, 10, &[], Some(PLAIN_LIBRARY))
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn due_retries_are_read_in_due_order_where_masters_are_still_wanted() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let now = Utc::now();
    let due_ids = |due: &[EpisodeMasterDueRetry]| {
        due.iter()
            .map(|due| due.candidate.episode_id.clone())
            .collect::<Vec<_>>()
    };

    // Nothing failed: nothing is due.
    assert!(
        store
            .list_due_episode_master_retries(None, &[], now, 10)
            .await
            .unwrap()
            .is_empty()
    );

    store
        .save_episode_master_fetches(&[
            failed("ep-wanted", "series-a", now - Duration::hours(1)),
            failed("ep-anime", "anime-a", now - Duration::hours(2)),
            // Not due yet.
            failed("ep-ready", "series-a", now + Duration::hours(1)),
            // Due, but its library has the episode switch off.
            failed("ep-plain", "plain-a", now - Duration::hours(3)),
            // Due, but the episode has no file.
            failed("ep-no-file", "series-a", now - Duration::hours(4)),
        ])
        .await
        .unwrap();

    let due = store
        .list_due_episode_master_retries(None, &[], now, 10)
        .await
        .unwrap();
    assert_eq!(due_ids(&due), vec!["ep-anime", "ep-wanted"]);
    assert_eq!(due[0].candidate.title_id, "anime-a");
    assert_eq!(due[0].candidate.image_url, still_url("ep-anime"));
    assert_eq!(due[0].candidate.failure_count, 1);

    // Paged after the last row read.
    let first = store
        .list_due_episode_master_retries(None, &[], now, 1)
        .await
        .unwrap();
    assert_eq!(due_ids(&first), vec!["ep-anime"]);
    let after = (first[0].retry_after, first[0].candidate.episode_id.clone());
    let next = store
        .list_due_episode_master_retries(Some(&after), &[], now, 1)
        .await
        .unwrap();
    assert_eq!(due_ids(&next), vec!["ep-wanted"]);
    let after = (next[0].retry_after, next[0].candidate.episode_id.clone());
    assert!(
        store
            .list_due_episode_master_retries(Some(&after), &[], now, 1)
            .await
            .unwrap()
            .is_empty()
    );

    // A facet turned off for the instance is left out.
    let without_anime = store
        .list_due_episode_master_retries(None, &[MediaFacet::Anime], now, 10)
        .await
        .unwrap();
    assert_eq!(due_ids(&without_anime), vec!["ep-wanted"]);

    // Rows due at the same moment page by episode id, none skipped or
    // repeated.
    let tied = now - Duration::minutes(30);
    store
        .save_episode_master_fetches(&[
            failed("ep-wanted", "series-a", tied),
            failed("ep-anime", "anime-a", tied),
        ])
        .await
        .unwrap();
    let mut paged = Vec::new();
    let mut after = None;
    loop {
        let page = store
            .list_due_episode_master_retries(after.as_ref(), &[], now, 1)
            .await
            .unwrap();
        let Some(last) = page.last() else { break };
        after = Some((last.retry_after, last.candidate.episode_id.clone()));
        paged.extend(due_ids(&page));
    }
    assert_eq!(paged, vec!["ep-anime", "ep-wanted"]);
}

#[tokio::test]
async fn master_counts_cover_switched_on_libraries_and_episodes_with_a_file() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let now = Utc::now();
    store
        .save_episode_master_fetches(&[
            ready("ep-ready", "series-a"),
            failed("ep-wanted", "series-a", now + Duration::hours(1)),
            // Counted nowhere: no file, and a library switched off.
            failed("ep-no-file", "series-a", now + Duration::hours(1)),
            failed("ep-plain", "plain-a", now + Duration::hours(1)),
        ])
        .await
        .unwrap();

    let mut counts = store.episode_master_counts().await.unwrap();
    counts.sort_by(|left, right| left.library_id.cmp(&right.library_id));
    assert_eq!(
        counts,
        vec![
            EpisodeMasterLibraryCounts {
                library_id: ANIME_LIBRARY.into(),
                with_file: 1,
                ready: 0,
                failed: 0,
                pending: 1,
                top_failure_reason: None,
            },
            EpisodeMasterLibraryCounts {
                library_id: SERIES_LIBRARY.into(),
                // ep-ready, ep-no-still, ep-additional-only and ep-wanted,
                // whatever the role of their file; ep-no-still has no
                // still, so it is not pending.
                with_file: 4,
                ready: 1,
                // Failures come from their own statement.
                failed: 0,
                pending: 1,
                top_failure_reason: None,
            },
        ]
    );

    assert_eq!(
        store.episode_master_failure_reasons().await.unwrap(),
        vec![(
            SERIES_LIBRARY.to_string(),
            "OVERLAY_EPISODE_STILL_UNAVAILABLE".to_string(),
            1
        )]
    );
}

#[tokio::test]
async fn candidates_have_a_file_a_still_and_no_usable_master() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let titles = vec!["series-a".to_string(), "anime-a".to_string()];
    let now = Utc::now();

    let candidates = store
        .list_episode_master_candidates(&titles, &[], now, 10)
        .await
        .unwrap();
    // An episode whose only file is an additional one is a candidate like
    // any other episode with a file.
    assert_eq!(
        ids(&candidates),
        vec!["ep-anime", "ep-additional-only", "ep-ready", "ep-wanted"]
    );
    assert_eq!(candidates[2].image_url, still_url("ep-ready"));
    assert_eq!(candidates[2].title_id, "series-a");
    assert_eq!(candidates[2].failure_count, 0);

    // The limit cuts the read in title and episode order.
    let limited = store
        .list_episode_master_candidates(&titles, &[], now, 3)
        .await
        .unwrap();
    assert_eq!(
        ids(&limited),
        vec!["ep-anime", "ep-additional-only", "ep-ready"]
    );

    // A ready master leaves the set; a failure leaves it until its retry is
    // due, and comes back with its count.
    store
        .save_episode_master_fetches(&[
            ready("ep-ready", "series-a"),
            failed("ep-wanted", "series-a", now + Duration::hours(1)),
        ])
        .await
        .unwrap();
    let after = store
        .list_episode_master_candidates(&titles, &[], now, 10)
        .await
        .unwrap();
    assert_eq!(ids(&after), vec!["ep-anime", "ep-additional-only"]);
    let due = store
        .list_episode_master_candidates(&titles, &[], now + Duration::hours(2), 10)
        .await
        .unwrap();
    assert_eq!(
        ids(&due),
        vec!["ep-anime", "ep-additional-only", "ep-wanted"]
    );
    assert_eq!(due[2].failure_count, 1);

    // A title whose library has episode overlays off has none, and a facet
    // turned off for the instance is left out.
    let plain = store
        .list_episode_master_candidates(&["plain-a".to_string()], &[], now, 10)
        .await
        .unwrap();
    assert!(plain.is_empty());
    let without_anime = store
        .list_episode_master_candidates(&titles, &[MediaFacet::Anime], now, 10)
        .await
        .unwrap();
    assert_eq!(ids(&without_anime), vec!["ep-additional-only"]);
    let without_anime = store
        .list_episode_master_candidates(&titles, &[MediaFacet::Anime], now + Duration::hours(2), 10)
        .await
        .unwrap();
    assert_eq!(ids(&without_anime), vec!["ep-additional-only", "ep-wanted"]);

    // Nothing is read for no titles.
    assert!(
        store
            .list_episode_master_candidates(&[], &[], now, 10)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn fetches_count_failures_and_never_demote_a_ready_master() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let now = Utc::now();

    store
        .save_episode_master_fetches(&[failed("ep-wanted", "series-a", now)])
        .await
        .unwrap();
    store
        .save_episode_master_fetches(&[failed("ep-wanted", "series-a", now)])
        .await
        .unwrap();
    assert_eq!(failure_count(&datastore, "ep-wanted").await, Some(2));
    assert!(
        store
            .ready_episode_masters(&["ep-wanted".to_string()])
            .await
            .unwrap()
            .is_empty()
    );

    // Success clears the failure.
    store
        .save_episode_master_fetches(&[ready("ep-wanted", "series-a")])
        .await
        .unwrap();
    assert_eq!(failure_count(&datastore, "ep-wanted").await, Some(0));

    // A failure recorded after a ready master leaves the master alone.
    store
        .save_episode_master_fetches(&[failed("ep-wanted", "series-a", now)])
        .await
        .unwrap();
    let served = store
        .ready_episode_masters(&["ep-wanted".to_string(), "ep-ready".to_string()])
        .await
        .unwrap();
    assert_eq!(served.len(), 1);
    assert_eq!(served[0].episode_id, "ep-wanted");
    assert_eq!(served[0].title_id, "series-a");
    assert_eq!(served[0].master_digest, "master-ep-wanted");
    assert_eq!(served[0].small_digest, "small-ep-wanted");
    assert_eq!(served[0].render_output_digest, None);
    assert_eq!(failure_count(&datastore, "ep-wanted").await, Some(0));

    // An episode deleted before its fetch is recorded gets no row.
    store
        .save_episode_master_fetches(&[ready("ep-gone", "series-a")])
        .await
        .unwrap();
    assert_eq!(failure_count(&datastore, "ep-gone").await, None);
}

#[tokio::test]
async fn master_rows_go_with_their_episode_and_title() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    store
        .save_episode_master_fetches(&[
            ready("ep-ready", "series-a"),
            ready("ep-wanted", "series-a"),
            ready("ep-anime", "anime-a"),
        ])
        .await
        .unwrap();

    exec(
        &datastore,
        "DELETE FROM episodes WHERE id = 'ep-ready'",
        Vec::new(),
    )
    .await;
    assert_eq!(failure_count(&datastore, "ep-ready").await, None);
    assert_eq!(failure_count(&datastore, "ep-wanted").await, Some(0));

    exec(
        &datastore,
        "DELETE FROM titles WHERE id = 'series-a'",
        Vec::new(),
    )
    .await;
    assert_eq!(failure_count(&datastore, "ep-wanted").await, None);
    assert_eq!(failure_count(&datastore, "ep-anime").await, Some(0));
}

#[tokio::test]
async fn master_reads_use_indexes() {
    let (_dir, datastore) = services().await;
    seed(&datastore).await;
    // Same statements as the store's: every table is read through an index
    // and the titles page walks the primary key without a sort.
    let plans = [
        (
            "EXPLAIN QUERY PLAN SELECT t.id
               FROM titles t
              CROSS JOIN poster_overlay_libraries pol
              WHERE pol.library_id = t.library_id
                AND pol.episodes_enabled = {} AND t.id > {}
              ORDER BY t.id
              LIMIT {}",
            vec![SqlArg::Bool(true), SqlArg::Text(String::new()), SqlArg::I64(50)],
        ),
        (
            "EXPLAIN QUERY PLAN SELECT t.id
               FROM titles t
              CROSS JOIN poster_overlay_libraries pol
              WHERE pol.library_id = t.library_id
                AND pol.episodes_enabled = {} AND t.id > {} AND COALESCE(t.library_id, '') = {}
              ORDER BY t.id
              LIMIT {}",
            vec![
                SqlArg::Bool(true),
                SqlArg::Text(String::new()),
                SqlArg::Text(SERIES_LIBRARY.into()),
                SqlArg::I64(50),
            ],
        ),
        (
            "EXPLAIN QUERY PLAN SELECT em.episode_id, e.title_id, e.image_url, em.failure_count,
                    em.retry_after
               FROM poster_overlay_episode_masters em
               JOIN episodes e ON e.id = em.episode_id
               JOIN titles t ON t.id = e.title_id
               JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
              WHERE em.master_state = 'failed' AND em.retry_after <= {}
                AND (em.retry_after, em.episode_id) > ({}, {})
                AND pol.episodes_enabled = {} AND t.facet NOT IN ({})
                AND e.image_url IS NOT NULL AND e.image_url <> ''
                AND EXISTS (
                    SELECT 1 FROM file_episode_map m
                     WHERE m.episode_id = e.id
                )
              ORDER BY em.retry_after, em.episode_id
              LIMIT {}",
            vec![
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Timestamp(Utc::now() - Duration::hours(1)),
                SqlArg::Text("ep-wanted".into()),
                SqlArg::Bool(true),
                SqlArg::Text("movie".into()),
                SqlArg::I64(50),
            ],
        ),
        (
            "EXPLAIN QUERY PLAN SELECT em.episode_id, e.title_id, e.image_url, em.failure_count,
                    em.retry_after
               FROM poster_overlay_episode_masters em
               JOIN episodes e ON e.id = em.episode_id
               JOIN titles t ON t.id = e.title_id
               JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
              WHERE em.master_state = 'failed' AND em.retry_after <= {}
                AND pol.episodes_enabled = {}
                AND e.image_url IS NOT NULL AND e.image_url <> ''
                AND EXISTS (
                    SELECT 1 FROM file_episode_map m
                     WHERE m.episode_id = e.id
                )
              ORDER BY em.retry_after, em.episode_id
              LIMIT {}",
            vec![
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Bool(true),
                SqlArg::I64(50),
            ],
        ),
        (
            "EXPLAIN QUERY PLAN SELECT e.id AS episode_id, e.title_id, e.image_url, em.failure_count
               FROM titles t
               JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
               JOIN episodes e ON e.title_id = t.id
               LEFT JOIN poster_overlay_episode_masters em ON em.episode_id = e.id
              WHERE t.id IN ({}, {})
                AND pol.episodes_enabled = {} AND t.facet NOT IN ({})
                AND e.image_url IS NOT NULL AND e.image_url <> ''
                AND (em.episode_id IS NULL
                     OR (em.master_state = 'failed' AND em.retry_after <= {}))
                AND EXISTS (
                    SELECT 1 FROM file_episode_map m
                     WHERE m.episode_id = e.id
                )
              ORDER BY e.title_id, e.id
              LIMIT {}",
            vec![
                SqlArg::Text("series-a".into()),
                SqlArg::Text("anime-a".into()),
                SqlArg::Bool(true),
                SqlArg::Text("movie".into()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::I64(50),
            ],
        ),
        (
            "EXPLAIN QUERY PLAN SELECT em.episode_id, em.title_id, em.master_digest,
                    em.small_digest, em.render_output_digest
               FROM poster_overlay_episode_masters em
               JOIN titles t ON t.id = em.title_id
               JOIN poster_overlay_libraries pol
                 ON pol.library_id = t.library_id AND pol.episodes_enabled = {}
              WHERE em.episode_id IN ({}, {}) AND em.master_state = 'ready'
                AND em.master_digest IS NOT NULL AND em.small_digest IS NOT NULL",
            vec![
                SqlArg::Bool(true),
                SqlArg::Text("ep-ready".into()),
                SqlArg::Text("ep-wanted".into()),
            ],
        ),
    ];
    for (sql, args) in plans {
        let plan = SqlRuntime::fetch_all(datastore.read_exec(), sql, &args)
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
        if sql.contains("CROSS JOIN") {
            assert!(
                !plan.iter().any(|step| step.contains("TEMP B-TREE")),
                "{plan:?}"
            );
        }
        if sql.contains("ORDER BY em.retry_after") {
            // The retry read walks its index in due order: no sort, and an
            // empty range when nothing is due. A later page starts the range
            // at the row-value cursor instead of filtering after it.
            let range = if sql.contains("(em.retry_after, em.episode_id) >") {
                "master_state=? AND (retry_after,episode_id)>(?,?) AND retry_after<?"
            } else {
                "master_state=? AND retry_after<?"
            };
            assert!(
                plan.iter().any(|step| step.starts_with("SEARCH em USING")
                    && step.contains("idx_poster_overlay_episode_masters_retry")
                    && step.contains(range)),
                "{plan:?}"
            );
            assert!(
                !plan.iter().any(|step| step.contains("TEMP B-TREE")),
                "{plan:?}"
            );
        } else if sql.contains("file_episode_map") {
            assert!(
                plan.iter().any(|step| step.contains("idx_episodes_title")),
                "{plan:?}"
            );
        }
        if sql.contains("file_episode_map") {
            assert!(
                plan.iter()
                    .any(|step| step.contains("idx_file_episode_map_episode ")),
                "{plan:?}"
            );
        }
    }
}

/// The two status statements, as the store runs them.
const MASTER_COUNTS_SQL: &str = "SELECT pol.library_id,
        COUNT(*) AS with_file,
        COUNT(CASE WHEN em.master_state = 'ready' THEN 1 END) AS ready,
        COUNT(CASE WHEN em.episode_id IS NULL
                    AND e.image_url IS NOT NULL AND e.image_url <> ''
                   THEN 1 END) AS pending
   FROM poster_overlay_libraries pol
   JOIN titles t ON t.library_id = pol.library_id
   JOIN episodes e ON e.title_id = t.id
   LEFT JOIN poster_overlay_episode_masters em ON em.episode_id = e.id
  WHERE pol.episodes_enabled = {}
    AND EXISTS (
        SELECT 1 FROM file_episode_map m
         WHERE m.episode_id = e.id
    )
  GROUP BY pol.library_id";
const MASTER_FAILURE_REASONS_SQL: &str =
    "SELECT pol.library_id, em.failure_reason, COUNT(*) AS failures
   FROM poster_overlay_episode_masters em
   JOIN titles t ON t.id = em.title_id
   JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
  WHERE em.master_state = 'failed' AND em.failure_reason IS NOT NULL
    AND pol.episodes_enabled = {}
    AND EXISTS (
        SELECT 1 FROM file_episode_map m
         WHERE m.episode_id = em.episode_id
    )
  GROUP BY pol.library_id, em.failure_reason";

async fn plan(datastore: &StoreDatastore, sql: &str) -> Vec<String> {
    SqlRuntime::fetch_all(
        datastore.read_exec(),
        &format!("EXPLAIN QUERY PLAN {sql}"),
        &[SqlArg::Bool(true)],
    )
    .await
    .unwrap()
    .iter()
    .map(|row| row.text("detail").unwrap())
    .collect()
}

#[tokio::test]
async fn master_counts_read_through_indexes() {
    let (_dir, datastore) = services().await;
    seed(&datastore).await;
    // The counts walk the episodes of switched-on libraries by design (the
    // planner picks titles-then-episodes or an episode scan by table size);
    // the file probe and the master lookup per episode are index lookups.
    let counts = plan(&datastore, MASTER_COUNTS_SQL).await;
    for (table, index) in [
        (
            "SEARCH em USING",
            "sqlite_autoindex_poster_overlay_episode_masters_1",
        ),
        ("SEARCH m EXISTS USING", "idx_file_episode_map_episode "),
    ] {
        assert!(
            counts
                .iter()
                .any(|step| step.starts_with(table) && step.contains(index)),
            "{table} {index}: {counts:?}"
        );
    }
    // The failures are found through the `master_state` prefix of the retry
    // index, never a scan of the masters or of the episodes.
    let reasons = plan(&datastore, MASTER_FAILURE_REASONS_SQL).await;
    assert!(
        reasons
            .iter()
            .any(|step| step.starts_with("SEARCH em USING")
                && step.contains("idx_poster_overlay_episode_masters_retry")
                && step.contains("master_state=?")),
        "{reasons:?}"
    );
    assert!(
        reasons
            .iter()
            .all(|step| !step.starts_with("SCAN") && !step.contains(" e USING")),
        "{reasons:?}"
    );
}

/// Times the status statements over a seeded 20,000-title, 400,000-episode
/// library on SQLite, every episode with a file and a still and
/// half of them with a master: the episode walk once, the failures with
/// 8,000 and with 80,000 failed masters. A measurement, not a check: run it
/// on its own with `--run-ignored only`.
#[tokio::test]
#[ignore = "measurement over a large seeded library"]
async fn measure_master_counts_on_a_large_library() {
    const TITLES: i64 = 20_000;
    const EPISODES_PER_TITLE: i64 = 20;
    let (_dir, datastore) = services().await;
    library(&datastore, SERIES_LIBRARY, "series").await;
    let seed_statements = [
        format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {TITLES})
             INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             SELECT printf('title-%06d', i), 'Fixture Series', 'series', '2026-01-01T00:00:00Z',
                    '{SERIES_LIBRARY}', 'root-{SERIES_LIBRARY}' FROM n"
        ),
        format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {EPISODES_PER_TITLE})
             INSERT INTO episodes (id, title_id, episode_type, image_url, created_at)
             SELECT printf('%s-e%02d', t.id, n.i), t.id, 'standard',
                    printf('https://image.tmdb.org/t/p/w300/%s-e%02d.jpg', t.id, n.i),
                    '2026-01-01T00:00:00Z'
               FROM titles t CROSS JOIN n"
        ),
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at)
         SELECT 'file-' || e.id, e.title_id, '/episode-fixture/' || e.id || '.mkv', 1,
                '2026-01-01T00:00:00Z'
           FROM episodes e"
            .to_string(),
        "INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot)
         SELECT 'file-' || e.id, e.id, 'primary', '' FROM episodes e"
            .to_string(),
        "INSERT INTO poster_overlay_episode_masters
            (episode_id, title_id, master_state, source_identity, failure_count, updated_at,
             failure_reason, retry_after)
         SELECT e.id, e.title_id, 'ready', 'identity', 0, '2026-01-01T00:00:00Z', NULL, NULL
           FROM episodes e WHERE e.rowid % 2 = 0"
            .to_string(),
    ];
    for sql in &seed_statements {
        SqlRuntime::execute_write(&datastore, "episode_master_measure", sql, Vec::new())
            .await
            .unwrap_or_else(|error| panic!("seed failed: {error}\n{sql}"));
    }
    let store = PosterOverlayStore::new(datastore.clone());
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, true))
        .await
        .unwrap();

    fn summary(name: String, mut runs: Vec<std::time::Duration>) -> String {
        runs.sort();
        format!(
            "{name}: median {:?}, fastest {:?}, slowest {:?}",
            runs[runs.len() / 2],
            runs[0],
            runs[runs.len() - 1]
        )
    }
    let mut timings = Vec::new();
    // Masters sit on even rowids; these mark 8,000 and then 80,000 of them
    // failed.
    for (failed, predicate) in [
        (8_000_i64, "rowid % 50 = 0"),
        (80_000, "rowid % 10 IN (0, 2)"),
    ] {
        for sql in [
            format!(
                "UPDATE poster_overlay_episode_masters
                    SET master_state = 'failed',
                        failure_reason = 'OVERLAY_EPISODE_STILL_FETCH_FAILED',
                        retry_after = '2026-02-01T00:00:00Z'
                  WHERE episode_id IN (SELECT id FROM episodes WHERE {predicate})"
            ),
            "ANALYZE".to_string(),
        ] {
            SqlRuntime::execute_write(&datastore, "episode_master_measure", &sql, Vec::new())
                .await
                .unwrap();
        }
        eprintln!(
            "failures plan: {:#?}",
            plan(&datastore, MASTER_FAILURE_REASONS_SQL).await
        );
        let mut runs = Vec::new();
        for _ in 0..7 {
            let started = std::time::Instant::now();
            let reasons = store.episode_master_failure_reasons().await.unwrap();
            runs.push(started.elapsed());
            assert_eq!(reasons[0].2, failed);
        }
        timings.push(summary(format!("failures at {failed}"), runs));
    }

    eprintln!(
        "walk plan: {:#?}",
        plan(&datastore, MASTER_COUNTS_SQL).await
    );
    let mut runs = Vec::new();
    for _ in 0..7 {
        let started = std::time::Instant::now();
        let counts = store.episode_master_counts().await.unwrap();
        runs.push(started.elapsed());
        assert_eq!(counts[0].with_file, TITLES * EPISODES_PER_TITLE);
    }
    timings.push(summary("episode walk".into(), runs));
    for line in timings {
        eprintln!("{line}");
    }
}

/// Serves the still the test last set, counting fetches and the URLs asked
/// for.
#[derive(Default)]
struct ScriptedFetch {
    still: Mutex<Vec<u8>>,
    urls: Mutex<Vec<String>>,
    fetches: AtomicUsize,
    /// URLs containing one of these fail, with the reason given if any.
    failing: Mutex<
        Vec<(
            String,
            Option<scryer_application::overlays::reasons::OverlayReason>,
        )>,
    >,
    /// A URL containing this part announces its fetch on `started`, then
    /// waits for `release`.
    hold: Mutex<Option<String>>,
    started: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

#[async_trait]
impl OverlaySourceFetch for ScriptedFetch {
    async fn fetch(&self, source_url: &str) -> AppResult<Vec<u8>> {
        self.fetches.fetch_add(1, Ordering::SeqCst);
        self.urls.lock().unwrap().push(source_url.to_string());
        let held = self
            .hold
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|part| source_url.contains(part.as_str()));
        if held {
            self.started.notify_one();
            self.release.notified().await;
        }
        let failing = self
            .failing
            .lock()
            .unwrap()
            .iter()
            .find(|(part, _)| source_url.contains(part.as_str()))
            .map(|(_, reason)| *reason);
        match failing {
            Some(Some(reason)) => Err(AppError::validation_refused(reason, "scripted refusal")),
            Some(None) => Err(AppError::Repository("scripted failure".into())),
            None => Ok(self.still.lock().unwrap().clone()),
        }
    }
}

fn still(width: u32, height: u32) -> Vec<u8> {
    let image = RgbImage::from_fn(width, height, |x, y| {
        Rgb([(x % 256) as u8, (y % 256) as u8, 128])
    });
    test_jpeg::rgb(&image, test_jpeg::QUALITY)
}

fn webp_size(bytes: &[u8]) -> (u32, u32) {
    let image = image::load_from_memory_with_format(bytes, ImageFormat::WebP).unwrap();
    (image.width(), image.height())
}

#[tokio::test]
async fn masters_are_capped_never_enlarged_and_stored_under_id_names() {
    let dir = tempfile::tempdir().unwrap();
    let fetch = Arc::new(ScriptedFetch::default());
    let engine = EpisodeMasterEngine::new(dir.path(), fetch.clone());

    *fetch.still.lock().unwrap() = still(1920, 1080);
    let made = engine
        .make_master("series-a", "ep-large", "https://example.test/large.jpg")
        .await
        .unwrap();
    assert_eq!((made.master.width, made.master.height), (1280, 720));
    assert_eq!((made.small.width, made.small.height), (300, 168));
    let folder = dir.path().join("overlays/episodes/series-a");
    let master = std::fs::read(folder.join("ep-large.master.webp")).unwrap();
    let small = std::fs::read(folder.join("ep-large.small.webp")).unwrap();
    assert_eq!(webp_size(&master), (1280, 720));
    assert_eq!(webp_size(&small), (300, 168));
    assert_eq!(
        engine
            .read_master("series-a", "ep-large", EpisodeMasterVariant::Master)
            .await
            .unwrap(),
        Some(master)
    );
    assert_eq!(
        engine
            .read_master("series-a", "ep-large", EpisodeMasterVariant::Small)
            .await
            .unwrap(),
        Some(small)
    );
    assert_ne!(made.master.digest, made.small.digest);

    // A still smaller than the bounds keeps its size; so does a small copy
    // that would be wider than the master.
    *fetch.still.lock().unwrap() = still(200, 150);
    let made = engine
        .make_master("series-a", "ep-small", "https://example.test/small.jpg")
        .await
        .unwrap();
    assert_eq!((made.master.width, made.master.height), (200, 150));
    assert_eq!((made.small.width, made.small.height), (200, 150));

    // A tall still is fitted by its height.
    *fetch.still.lock().unwrap() = still(800, 1200);
    let made = engine
        .make_master("series-a", "ep-tall", "https://example.test/tall.jpg")
        .await
        .unwrap();
    assert_eq!((made.master.width, made.master.height), (480, 720));

    // Nothing else is left in the folder, temporary files included.
    let mut names = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(
        names,
        vec![
            "ep-large.master.webp",
            "ep-large.small.webp",
            "ep-small.master.webp",
            "ep-small.small.webp",
            "ep-tall.master.webp",
            "ep-tall.small.webp",
        ]
    );
    assert_eq!(
        engine
            .read_master("series-a", "ep-none", EpisodeMasterVariant::Master)
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn a_failed_replace_leaves_no_temporary_file_and_keeps_other_files() {
    let dir = tempfile::tempdir().unwrap();
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(640, 360);
    let engine = EpisodeMasterEngine::new(dir.path(), fetch);
    // A non-empty folder where the small copy goes cannot be renamed over.
    let folder = dir.path().join("overlays/episodes/series-a");
    let blocked = folder.join("ep-blocked.small.webp");
    std::fs::create_dir_all(&blocked).unwrap();
    std::fs::write(blocked.join("keep"), b"unrelated").unwrap();
    std::fs::write(folder.join("unrelated.webp"), b"unrelated").unwrap();

    assert!(
        engine
            .make_master("series-a", "ep-blocked", "https://example.test/still.jpg")
            .await
            .is_err()
    );
    let mut names = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(names, vec!["ep-blocked.small.webp", "unrelated.webp"]);
    assert_eq!(std::fs::read(blocked.join("keep")).unwrap(), b"unrelated");
}

#[tokio::test]
async fn ids_that_are_not_plain_names_are_refused_before_any_fetch() {
    let dir = tempfile::tempdir().unwrap();
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(64, 36);
    let engine = EpisodeMasterEngine::new(dir.path(), fetch.clone());

    for (title_id, episode_id) in [
        ("../series", "ep-1"),
        ("series-a", "../ep"),
        ("series-a", "ep/1"),
        ("", "ep-1"),
        ("series-a", ""),
        ("series-a", "ep 1"),
    ] {
        assert!(
            engine
                .make_master(title_id, episode_id, "https://example.test/a.jpg")
                .await
                .is_err(),
            "{title_id:?} {episode_id:?}"
        );
        assert!(
            engine
                .read_master(title_id, episode_id, EpisodeMasterVariant::Master)
                .await
                .is_err()
        );
    }
    assert_eq!(fetch.fetches.load(Ordering::SeqCst), 0);
    assert!(!dir.path().join("overlays").exists());
}

async fn master_rows(datastore: &StoreDatastore) -> Vec<(String, String, Option<String>, String)> {
    SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT episode_id, master_state, failure_reason, updated_at
           FROM poster_overlay_episode_masters ORDER BY episode_id",
        &[],
    )
    .await
    .unwrap()
    .iter()
    .map(|row| {
        (
            row.text("episode_id").unwrap(),
            row.text("master_state").unwrap(),
            row.opt_text("failure_reason").unwrap(),
            row.text("updated_at").unwrap(),
        )
    })
    .collect()
}

fn overlays(
    data_dir: &std::path::Path,
    store: PosterOverlayStore,
    fetch: Arc<ScriptedFetch>,
) -> AppPosterOverlayServices {
    AppPosterOverlayServices::new(
        Arc::new(store),
        Arc::new(OverlayEngine::new(data_dir, fetch.clone()).unwrap()),
    )
    .with_episode_masters(Arc::new(EpisodeMasterEngine::new(data_dir, fetch)))
}

#[tokio::test]
async fn a_pass_fetches_each_missing_master_once_and_then_writes_nothing() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(1920, 1080);
    // The anime still is refused with a reason; one series still fails
    // without one.
    fetch.failing.lock().unwrap().extend([
        (
            "ep-anime".to_string(),
            Some(scryer_application::overlays::reasons::OverlayReason::PushImageTooLarge),
        ),
        ("ep-wanted".to_string(), None),
    ]);
    let overlays = overlays(dir.path(), store, fetch.clone());

    let counts = overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    assert_eq!(
        counts,
        EpisodeMasterPassCounts {
            fetched: 2,
            failed: 2
        }
    );
    let mut urls = fetch.urls.lock().unwrap().clone();
    urls.sort();
    assert_eq!(
        urls,
        vec![
            "https://image.tmdb.org/t/p/original/ep-additional-only.jpg",
            "https://image.tmdb.org/t/p/original/ep-anime.jpg",
            "https://image.tmdb.org/t/p/original/ep-ready.jpg",
            "https://image.tmdb.org/t/p/original/ep-wanted.jpg",
        ]
    );
    let rows = master_rows(&datastore).await;
    let states = rows
        .iter()
        .map(|(id, state, reason, _)| (id.as_str(), state.as_str(), reason.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(
        states,
        vec![
            ("ep-additional-only", "ready", None),
            ("ep-anime", "failed", Some("OVERLAY_PUSH_IMAGE_TOO_LARGE")),
            ("ep-ready", "ready", None),
            (
                "ep-wanted",
                "failed",
                Some(reasons::OverlayReason::EpisodeStillFetchFailed.code())
            ),
        ]
    );
    assert!(
        dir.path()
            .join("overlays/episodes/series-a/ep-ready.master.webp")
            .exists()
    );

    // Nothing is due: the next pass fetches nothing and writes nothing.
    let counts = overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    assert_eq!(counts, EpisodeMasterPassCounts::default());
    assert_eq!(fetch.fetches.load(Ordering::SeqCst), 4);
    assert_eq!(master_rows(&datastore).await, rows);
}

#[tokio::test]
async fn named_titles_and_facets_are_honoured() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(640, 360);
    let overlays = overlays(dir.path(), store, fetch.clone());

    // A title of a library with episode overlays off gets nothing.
    let counts = overlays
        .fetch_episode_masters(EpisodeMasterScope::Titles(&["plain-a".to_string()]), &[])
        .await
        .unwrap();
    assert_eq!(counts, EpisodeMasterPassCounts::default());

    // A facet turned off for the instance is left alone.
    let counts = overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[MediaFacet::Anime])
        .await
        .unwrap();
    assert_eq!(counts.fetched, 3);
    let counts = overlays
        .fetch_episode_masters(EpisodeMasterScope::Titles(&["anime-a".to_string()]), &[])
        .await
        .unwrap();
    assert_eq!(counts.fetched, 1);
    assert_eq!(fetch.fetches.load(Ordering::SeqCst), 4);
}

/// Generous bound on a wait for a condition; reached only by a failure.
const LOOP_WAIT: std::time::Duration = std::time::Duration::from_secs(120);

async fn master_state(datastore: &StoreDatastore, episode_id: &str) -> Option<String> {
    master_rows(datastore)
        .await
        .into_iter()
        .find(|(id, ..)| id == episode_id)
        .map(|(_, state, ..)| state)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_master_loop_runs_requests_in_turn_and_stops_when_asked() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(640, 360);
    *fetch.hold.lock().unwrap() = Some("ep-ready".to_string());
    let overlays = overlays(dir.path(), store, fetch.clone());
    let mut runs = overlays.episode_master_runs();
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let looping = overlays.clone();
    let worker = tokio::spawn(async move {
        looping
            .run_episode_master_loop(|| async { Ok(Vec::new()) }, async {
                let _ = stopped.await;
            })
            .await;
    });

    // A request wakes the loop, which fetches through the scripted fetch.
    overlays.request_episode_masters(EpisodeMasterScope::Titles(&["series-a".to_string()]));
    tokio::time::timeout(LOOP_WAIT, fetch.started.notified())
        .await
        .expect("the series fetch starts");
    // A request made while that one runs waits for it, then runs next.
    overlays.request_episode_masters(EpisodeMasterScope::Titles(&["anime-a".to_string()]));
    assert_eq!(master_state(&datastore, "ep-anime").await, None);
    assert_eq!(*runs.borrow(), 0);
    fetch.release.notify_one();
    tokio::time::timeout(LOOP_WAIT, runs.wait_for(|finished| *finished >= 2))
        .await
        .expect("both requests finish")
        .unwrap();
    for episode_id in ["ep-additional-only", "ep-ready", "ep-wanted", "ep-anime"] {
        assert_eq!(
            master_state(&datastore, episode_id).await.as_deref(),
            Some("ready"),
            "{episode_id}"
        );
    }
    let mut urls = fetch.urls.lock().unwrap().clone();
    let anime = urls
        .iter()
        .position(|url| url.contains("ep-anime"))
        .unwrap();
    let series = urls
        .iter()
        .position(|url| url.contains("ep-ready"))
        .unwrap();
    assert!(series < anime, "{urls:?}");
    urls.sort();
    urls.dedup();
    assert_eq!(urls.len(), 4);

    // Stopping ends the loop mid-fetch; the held still is never recorded.
    episode(
        &datastore,
        "ep-late",
        "series-a",
        Some(&still_url("ep-late")),
    )
    .await;
    file(&datastore, "ep-late", "series-a", "primary").await;
    *fetch.hold.lock().unwrap() = Some("ep-late".to_string());
    overlays.request_episode_masters(EpisodeMasterScope::Titles(&["series-a".to_string()]));
    tokio::time::timeout(LOOP_WAIT, fetch.started.notified())
        .await
        .expect("the late fetch starts");
    stop.send(()).unwrap();
    tokio::time::timeout(LOOP_WAIT, worker)
        .await
        .expect("the loop stops")
        .unwrap();
    assert_eq!(master_state(&datastore, "ep-late").await, None);
    assert_eq!(*runs.borrow(), 2);
}

#[tokio::test]
async fn without_master_files_a_pass_does_nothing() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    let overlays = AppPosterOverlayServices::new(
        Arc::new(store),
        Arc::new(OverlayEngine::new(dir.path(), fetch.clone()).unwrap()),
    );
    let counts = overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    assert_eq!(counts, EpisodeMasterPassCounts::default());
    assert!(master_rows(&datastore).await.is_empty());
}

/// What serving gives for one episode and route variant: the content type,
/// ETag and bytes of the local copy, or `None` when the proxied still is
/// served.
async fn served(
    overlays: &AppPosterOverlayServices,
    episode_id: &str,
    variant: &str,
) -> Option<(&'static str, String, Vec<u8>)> {
    match overlays
        .episode_master_image_or_answer(episode_id, variant, |_| None::<()>)
        .await
        .unwrap()
    {
        PosterOverlayImageRead::Image(image) => Some((image.content_type, image.etag, image.bytes)),
        PosterOverlayImageRead::Original => None,
        PosterOverlayImageRead::Answered(()) => unreachable!("nothing answers"),
    }
}

#[tokio::test]
async fn episode_stills_are_served_from_the_master_while_the_switch_is_on() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(1920, 1080);
    fetch
        .failing
        .lock()
        .unwrap()
        .push(("ep-wanted".to_string(), None));
    let overlays = overlays(dir.path(), store, fetch.clone());
    overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    let files = dir.path().join("overlays/episodes/series-a");

    // In-app lists ask for `w300` and get the small copy; the full image
    // is the master.
    let (content_type, small_etag, small) = served(&overlays, "ep-ready", "w300").await.unwrap();
    assert_eq!(content_type, "image/webp");
    assert_eq!(
        small,
        std::fs::read(files.join("ep-ready.small.webp")).unwrap()
    );
    assert_eq!(webp_size(&small), (300, 168));
    let (_, master_etag, master) = served(&overlays, "ep-ready", "original").await.unwrap();
    assert_eq!(
        master,
        std::fs::read(files.join("ep-ready.master.webp")).unwrap()
    );
    assert_eq!(webp_size(&master), (1280, 720));
    assert!(small_etag.starts_with("episode-master:"));
    assert_ne!(small_etag, master_etag);

    // A revalidation of the current copy is answered without the file.
    std::fs::remove_file(files.join("ep-ready.small.webp")).unwrap();
    let answer = overlays
        .episode_master_image_or_answer("ep-ready", "w300", |etag| {
            (etag == small_etag).then_some("not modified")
        })
        .await
        .unwrap();
    assert!(matches!(
        answer,
        PosterOverlayImageRead::Answered("not modified")
    ));
    // A missing file falls back to the proxied still.
    assert_eq!(served(&overlays, "ep-ready", "w300").await, None);

    // No master yet, an unknown variant, and a still in a library without
    // the switch are proxied.
    assert_eq!(served(&overlays, "ep-wanted", "w300").await, None);
    assert_eq!(served(&overlays, "ep-ready", "w780").await, None);
    assert_eq!(served(&overlays, "ep-plain", "original").await, None);

    // Switching episodes off serves the proxied still again; the master
    // stays on disk.
    PosterOverlayStore::new(datastore.clone())
        .set_library_config(&library_switches(SERIES_LIBRARY, false, false))
        .await
        .unwrap();
    assert_eq!(served(&overlays, "ep-ready", "original").await, None);
    assert!(files.join("ep-ready.master.webp").exists());
}

#[tokio::test]
async fn the_http_fetch_never_reaches_a_loopback_server() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let fetch = HttpOverlaySourceFetch::default();
    let result = fetch
        .fetch(&format!("http://{address}/t/p/original/still.jpg"))
        .await;
    assert!(result.is_err());
    // A connection would have completed its handshake before the fetch
    // returned, so it would already be waiting here.
    let waiting = tokio::time::timeout(std::time::Duration::ZERO, listener.accept()).await;
    assert!(waiting.is_err(), "the fetch connected to a loopback server");
}

/// The real master files, with hold points: after a master's files are
/// written and before its row is saved, and before a removal. Removals can
/// also be made to fail without touching the files.
struct HeldMasterFiles {
    inner: EpisodeMasterEngine,
    /// The episode whose `make_master` holds once its files are written.
    hold_make: Mutex<Option<String>>,
    /// Whether the next removal holds.
    hold_remove: std::sync::atomic::AtomicBool,
    /// Removals still to fail, leaving their files.
    fail_removals: AtomicUsize,
    removals: Mutex<Vec<Vec<EpisodeMasterFileRef>>>,
    started: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

impl HeldMasterFiles {
    fn new(data_dir: &std::path::Path, fetch: Arc<ScriptedFetch>) -> Self {
        Self {
            inner: EpisodeMasterEngine::new(data_dir, fetch),
            hold_make: Mutex::new(None),
            hold_remove: std::sync::atomic::AtomicBool::new(false),
            fail_removals: AtomicUsize::new(0),
            removals: Mutex::new(Vec::new()),
            started: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        }
    }
}

#[async_trait]
impl EpisodeMasterFiles for HeldMasterFiles {
    async fn make_master(
        &self,
        title_id: &str,
        episode_id: &str,
        source_url: &str,
    ) -> AppResult<EpisodeMasterMade> {
        let made = self
            .inner
            .make_master(title_id, episode_id, source_url)
            .await?;
        let held = self.hold_make.lock().unwrap().as_deref() == Some(episode_id);
        if held {
            self.started.notify_one();
            self.release.notified().await;
        }
        Ok(made)
    }

    async fn read_master(
        &self,
        title_id: &str,
        episode_id: &str,
        variant: EpisodeMasterVariant,
    ) -> AppResult<Option<Vec<u8>>> {
        self.inner.read_master(title_id, episode_id, variant).await
    }

    fn overlay_template(&self) -> Option<&'static str> {
        None
    }

    async fn render_overlay(
        &self,
        _title_id: &str,
        _episode_id: &str,
        _template_svg: &str,
        _countdown_svg: &str,
        _values: std::collections::BTreeMap<&'static str, String>,
        _input_hash: &str,
    ) -> AppResult<EpisodeMasterImage> {
        Err(AppError::Repository(
            "episode overlays are not drawn here".into(),
        ))
    }

    fn sweep(&self, title_ids: Option<Vec<String>>) -> Box<dyn EpisodeMasterSweep> {
        self.inner.sweep(title_ids)
    }

    async fn remove_master_files(&self, files: Vec<EpisodeMasterFileRef>) -> EpisodeMasterRemoval {
        self.removals.lock().unwrap().push(files.clone());
        if self.hold_remove.swap(false, Ordering::SeqCst) {
            self.started.notify_one();
            self.release.notified().await;
        }
        let failing = self
            .fail_removals
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .is_ok();
        if failing {
            return EpisodeMasterRemoval {
                failed: files.len(),
                ..EpisodeMasterRemoval::default()
            };
        }
        self.inner.remove_master_files(files).await
    }
}

fn held_overlays(
    store: PosterOverlayStore,
    files: Arc<HeldMasterFiles>,
) -> AppPosterOverlayServices {
    let dir = tempfile::tempdir().unwrap();
    AppPosterOverlayServices::new(
        Arc::new(store),
        Arc::new(OverlayEngine::new(dir.path(), Arc::new(ScriptedFetch::default())).unwrap()),
    )
    .with_episode_masters(files)
}

/// Every file under `root`, relative to it, sorted.
fn tree(root: &std::path::Path) -> Vec<String> {
    fn walk(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if path.is_dir() {
                out.push(format!("{relative}/"));
                walk(root, &path, out);
            } else {
                out.push(relative);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

fn cleanup(titles: &[&str]) -> EpisodeMasterRequest {
    EpisodeMasterRequest {
        cleanup_titles: titles.iter().map(|id| id.to_string()).collect(),
        ..EpisodeMasterRequest::default()
    }
}

fn sweep_all() -> EpisodeMasterRequest {
    EpisodeMasterRequest {
        sweep_all: true,
        ..EpisodeMasterRequest::default()
    }
}

/// Keep `ep-additional-only`, `ep-ready`, `ep-wanted` and `ep-anime` as
/// masters, with their files under the returned `overlays/episodes`
/// directory.
async fn kept_masters(
    datastore: &StoreDatastore,
    data_dir: &std::path::Path,
) -> (
    AppPosterOverlayServices,
    Arc<HeldMasterFiles>,
    std::path::PathBuf,
) {
    let store = seed(datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(640, 360);
    let files = Arc::new(HeldMasterFiles::new(data_dir, fetch));
    let overlays = held_overlays(store, files.clone());
    let counts = overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    assert_eq!(counts.fetched, 4);
    (overlays, files, data_dir.join("overlays/episodes"))
}

/// Counts every insert, update and delete of master rows from here on.
async fn count_master_writes(datastore: &StoreDatastore) {
    exec(
        datastore,
        "CREATE TABLE fixture_master_writes (n INTEGER NOT NULL)",
        Vec::new(),
    )
    .await;
    for event in ["INSERT", "UPDATE", "DELETE"] {
        exec(
            datastore,
            &format!(
                "CREATE TRIGGER fixture_master_{event} AFTER {event} ON poster_overlay_episode_masters
                 BEGIN INSERT INTO fixture_master_writes (n) VALUES (1); END"
            ),
            Vec::new(),
        )
        .await;
    }
}

async fn master_writes(datastore: &StoreDatastore) -> i64 {
    SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT COUNT(*) AS n FROM fixture_master_writes",
        &[],
    )
    .await
    .unwrap()
    .unwrap()
    .i64("n")
    .unwrap()
}

#[tokio::test]
async fn a_removed_file_takes_its_master_and_a_replaced_file_keeps_it() {
    let (dir, datastore) = services().await;
    let (overlays, _files, episodes) = kept_masters(&datastore, dir.path()).await;
    // Things that are not masters, inside and beside the master folders.
    let overlays_dir = dir.path().join("overlays");
    std::fs::write(overlays_dir.join("fixture-poster.webp"), b"poster").unwrap();
    std::fs::write(episodes.join("fixture-notes.txt"), b"notes").unwrap();
    std::fs::write(episodes.join("series-a/fixture-notes.txt"), b"notes").unwrap();
    std::fs::write(episodes.join("series-a/ep-ready.master.webp.bak"), b"copy").unwrap();
    std::fs::write(
        episodes.join("series-a/.ep-ready.master.webp.1.2.tmp"),
        b"tmp",
    )
    .unwrap();
    // A staging file the disk service's atomic write leaves after a crash.
    std::fs::write(
        episodes.join("series-a/.scryer-0a1b2c3d4.partial"),
        b"partial",
    )
    .unwrap();
    std::fs::create_dir(episodes.join("series-a/ep-sub.master.webp")).unwrap();
    std::fs::create_dir(episodes.join("not a title")).unwrap();
    std::fs::write(episodes.join("not a title/ep-ready.master.webp"), b"x").unwrap();
    let before = tree(dir.path());

    // `ep-ready` loses its file; `ep-wanted`'s file is replaced by an
    // upgrade in one transaction; `ep-anime` is another title's.
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-ready'",
        Vec::new(),
    )
    .await;
    SqlRuntime::run_in_transaction(&datastore, "fixture_upgrade", |tx| {
        Box::pin(async move {
            tx.execute(
                "DELETE FROM file_episode_map WHERE episode_id = 'ep-wanted'",
                &[],
            )
            .await?;
            tx.execute(
                "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at)
                 VALUES ('file-ep-wanted-upgrade', 'series-a',
                         '/episode-fixture/file-ep-wanted-upgrade.mkv', 1, {})",
                &[SqlArg::Timestamp(Utc::now())],
            )
            .await?;
            tx.execute(
                "INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot)
                 VALUES ('file-ep-wanted-upgrade', 'ep-wanted', 'primary', '')",
                &[],
            )
            .await?;
            Ok(())
        })
    })
    .await
    .unwrap();

    overlays
        .run_episode_master_request(&cleanup(&["series-a", "anime-a"]), &[])
        .await
        .unwrap();

    let states = master_rows(&datastore)
        .await
        .into_iter()
        .map(|(id, ..)| id)
        .collect::<Vec<_>>();
    assert_eq!(states, vec!["ep-additional-only", "ep-anime", "ep-wanted"]);
    let expected = before
        .into_iter()
        .filter(|path| {
            path != "overlays/episodes/series-a/ep-ready.master.webp"
                && path != "overlays/episodes/series-a/ep-ready.small.webp"
        })
        .collect::<Vec<_>>();
    assert_eq!(tree(dir.path()), expected);
    assert!(episodes.join("series-a/ep-wanted.master.webp").exists());
    assert!(
        episodes
            .join("series-a/.ep-ready.master.webp.1.2.tmp")
            .exists()
    );
    assert!(episodes.join("series-a/.scryer-0a1b2c3d4.partial").exists());
    assert_eq!(served(&overlays, "ep-ready", "original").await, None);
}

/// A sweep reads names only, follows no link, and removes only regular
/// files: a symlink or directory with a master's name is kept and counted,
/// and a symlinked title directory is never listed.
#[cfg(unix)]
#[tokio::test]
async fn a_sweep_follows_no_link_and_removes_only_regular_files() {
    let dir = tempfile::tempdir().unwrap();
    let engine = EpisodeMasterEngine::new(dir.path(), Arc::new(ScriptedFetch::default()));
    let episodes = dir.path().join("overlays/episodes");
    let title = episodes.join("series-a");
    std::fs::create_dir_all(&title).unwrap();
    // What the links point at, outside the master tree.
    let outside = dir.path().join("fixture-outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("ep-target.master.webp"), b"outside").unwrap();
    std::fs::write(outside.join("ep-behind.small.webp"), b"outside").unwrap();
    std::os::unix::fs::symlink(
        outside.join("ep-target.master.webp"),
        title.join("ep-link.master.webp"),
    )
    .unwrap();
    std::fs::create_dir(title.join("ep-dir.small.webp")).unwrap();
    std::fs::write(title.join("ep-real.master.webp"), b"real").unwrap();
    std::os::unix::fs::symlink(&outside, episodes.join("series-linked")).unwrap();

    // A named sweep of the symlinked title directory lists nothing in it.
    let mut named = engine.sweep(Some(vec!["series-linked".to_string()]));
    let listing = named.next_batch(10).await.unwrap().unwrap();
    assert_eq!((listing.directories, listing.foreign), (0, 1));
    assert!(listing.files.is_empty());

    let mut sweep = engine.sweep(None);
    let listing = sweep.next_batch(10).await.unwrap().unwrap();
    assert!(sweep.next_batch(10).await.unwrap().is_none());
    assert_eq!((listing.directories, listing.foreign), (1, 1));
    let mut names = listing
        .files
        .iter()
        .map(|file| format!("{}/{}", file.title_id, file.episode_id))
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(
        names,
        ["series-a/ep-dir", "series-a/ep-link", "series-a/ep-real"]
    );

    // All three as if no row had them: only the regular file goes.
    let removal = engine.remove_master_files(listing.files).await;
    assert_eq!(
        (
            removal.removed,
            removal.failed,
            removal.foreign,
            removal.directories
        ),
        (1, 0, 2, 0)
    );
    assert!(!title.join("ep-real.master.webp").exists());
    assert!(
        std::fs::symlink_metadata(title.join("ep-link.master.webp"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(title.join("ep-dir.small.webp").is_dir());
    assert_eq!(
        std::fs::read(outside.join("ep-target.master.webp")).unwrap(),
        b"outside"
    );
    assert_eq!(
        std::fs::read(outside.join("ep-behind.small.webp")).unwrap(),
        b"outside"
    );
    assert!(
        std::fs::symlink_metadata(episodes.join("series-linked"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

/// The same through the master loop: a full sweep with rows in the
/// database keeps a rowless symlink named like a master and touches nothing
/// behind a symlinked title directory.
#[cfg(unix)]
#[tokio::test]
async fn a_full_sweep_keeps_links_and_what_is_behind_them() {
    let (dir, datastore) = services().await;
    let (overlays, files, episodes) = kept_masters(&datastore, dir.path()).await;
    let outside = dir.path().join("fixture-outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("ep-behind.master.webp"), b"outside").unwrap();
    std::os::unix::fs::symlink(
        outside.join("ep-behind.master.webp"),
        episodes.join("series-a/ep-ghost.master.webp"),
    )
    .unwrap();
    std::os::unix::fs::symlink(&outside, episodes.join("series-linked")).unwrap();
    let before = tree(&episodes);

    overlays
        .run_episode_master_request(&sweep_all(), &[])
        .await
        .unwrap();

    assert_eq!(tree(&episodes), before);
    assert_eq!(
        std::fs::read(outside.join("ep-behind.master.webp")).unwrap(),
        b"outside"
    );
    // The rowless link came up for removal and was kept; nothing behind the
    // linked title directory was ever named.
    let named = files
        .removals
        .lock()
        .unwrap()
        .iter()
        .flatten()
        .map(|file| format!("{}/{}", file.title_id, file.episode_id))
        .collect::<Vec<_>>();
    assert_eq!(named, ["series-a/ep-ghost"]);
}

#[tokio::test]
async fn a_frozen_facet_keeps_its_masters_through_a_cleanup() {
    let (dir, datastore) = services().await;
    let (overlays, _files, episodes) = kept_masters(&datastore, dir.path()).await;
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-anime'",
        Vec::new(),
    )
    .await;
    overlays
        .run_episode_master_request(&cleanup(&["anime-a"]), &[MediaFacet::Anime])
        .await
        .unwrap();
    assert!(master_state(&datastore, "ep-anime").await.is_some());
    assert!(episodes.join("anime-a/ep-anime.master.webp").exists());
}

#[tokio::test]
async fn deleted_episodes_and_titles_lose_their_files_in_a_sweep() {
    let (dir, datastore) = services().await;
    let (overlays, files, episodes) = kept_masters(&datastore, dir.path()).await;
    // A master file of an episode that never had a row, and a copy of a
    // kept master in another title's folder.
    std::fs::write(episodes.join("series-a/ep-ghost.small.webp"), b"ghost").unwrap();
    std::fs::create_dir(episodes.join("plain-a")).unwrap();
    std::fs::copy(
        episodes.join("series-a/ep-ready.master.webp"),
        episodes.join("plain-a/ep-ready.master.webp"),
    )
    .unwrap();

    // A deleted title: its rows went with it, and a sweep of that title's
    // folder takes the files and then the empty folder.
    exec(
        &datastore,
        "DELETE FROM titles WHERE id = 'anime-a'",
        Vec::new(),
    )
    .await;
    overlays
        .run_episode_master_request(
            &EpisodeMasterRequest {
                sweep_titles: ["anime-a".to_string()].into(),
                ..EpisodeMasterRequest::default()
            },
            &[],
        )
        .await
        .unwrap();
    assert!(!episodes.join("anime-a").exists());
    // A named sweep lists only the named folder.
    assert!(episodes.join("series-a/ep-ghost.small.webp").exists());

    // A deleted episode: the full sweep finds its files.
    exec(
        &datastore,
        "DELETE FROM episodes WHERE id = 'ep-wanted'",
        Vec::new(),
    )
    .await;
    overlays
        .run_episode_master_request(&sweep_all(), &[])
        .await
        .unwrap();
    assert_eq!(
        tree(&episodes),
        vec![
            "plain-a/",
            "plain-a/ep-ready.master.webp",
            "series-a/",
            "series-a/ep-additional-only.master.webp",
            "series-a/ep-additional-only.small.webp",
            "series-a/ep-ready.master.webp",
            "series-a/ep-ready.small.webp",
        ]
    );
    // Every removal named only rowless files, by ids.
    let removed = files
        .removals
        .lock()
        .unwrap()
        .iter()
        .flatten()
        .map(|file| format!("{}/{}/{:?}", file.title_id, file.episode_id, file.variant))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        removed,
        [
            "anime-a/ep-anime/Master",
            "anime-a/ep-anime/Small",
            "series-a/ep-ghost/Small",
            "series-a/ep-wanted/Master",
            "series-a/ep-wanted/Small",
        ]
        .map(String::from)
        .into()
    );
}

#[tokio::test]
async fn a_failed_removal_leaves_no_row_and_a_later_sweep_takes_the_file() {
    let (dir, datastore) = services().await;
    let (overlays, files, episodes) = kept_masters(&datastore, dir.path()).await;
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-ready'",
        Vec::new(),
    )
    .await;
    files.fail_removals.store(1, Ordering::SeqCst);
    overlays
        .run_episode_master_request(&cleanup(&["series-a"]), &[])
        .await
        .unwrap();
    // The row went first; the files stayed, and nothing serves them.
    assert_eq!(master_state(&datastore, "ep-ready").await, None);
    assert!(episodes.join("series-a/ep-ready.master.webp").exists());
    assert_eq!(served(&overlays, "ep-ready", "original").await, None);

    overlays
        .run_episode_master_request(&sweep_all(), &[])
        .await
        .unwrap();
    assert!(!episodes.join("series-a/ep-ready.master.webp").exists());
    assert!(!episodes.join("series-a/ep-ready.small.webp").exists());
    assert!(episodes.join("series-a/ep-wanted.master.webp").exists());
}

#[tokio::test]
async fn an_idle_sweep_writes_nothing_and_removes_nothing() {
    let (dir, datastore) = services().await;
    let (overlays, files, _episodes) = kept_masters(&datastore, dir.path()).await;
    std::fs::write(dir.path().join("overlays/episodes/fixture-notes.txt"), b"n").unwrap();
    count_master_writes(&datastore).await;
    let rows = master_rows(&datastore).await;
    let before = tree(dir.path());

    // Every master has its file: neither a cleanup nor a sweep changes a
    // thing.
    overlays
        .run_episode_master_request(&cleanup(&["series-a", "anime-a"]), &[])
        .await
        .unwrap();
    overlays
        .run_episode_master_request(&sweep_all(), &[])
        .await
        .unwrap();
    assert_eq!(master_writes(&datastore).await, 0);
    assert_eq!(master_rows(&datastore).await, rows);
    assert_eq!(tree(dir.path()), before);
    assert!(files.removals.lock().unwrap().is_empty());

    // With no master folder at all, a sweep finds nothing.
    let empty = tempfile::tempdir().unwrap();
    let fetch = Arc::new(ScriptedFetch::default());
    let bare = held_overlays(
        PosterOverlayStore::new(datastore.clone()),
        Arc::new(HeldMasterFiles::new(empty.path(), fetch)),
    );
    bare.run_episode_master_request(&sweep_all(), &[])
        .await
        .unwrap();
    assert!(tree(empty.path()).is_empty());
}

/// Starts the master loop; returns its stop sender and task.
fn start_loop(
    overlays: &AppPosterOverlayServices,
) -> (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<()>,
) {
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let looping = overlays.clone();
    let worker = tokio::spawn(async move {
        looping
            .run_episode_master_loop(|| async { Ok(Vec::new()) }, async {
                let _ = stopped.await;
            })
            .await;
    });
    (stop, worker)
}

/// Makes every delete of a master row fail until `allow_master_deletes`.
async fn refuse_master_deletes(datastore: &StoreDatastore) {
    exec(
        datastore,
        "CREATE TRIGGER fixture_refuse_master_delete BEFORE DELETE ON poster_overlay_episode_masters
         BEGIN SELECT RAISE(ABORT, 'fixture refuses master deletes'); END",
        Vec::new(),
    )
    .await;
}

async fn allow_master_deletes(datastore: &StoreDatastore) {
    exec(
        datastore,
        "DROP TRIGGER fixture_refuse_master_delete",
        Vec::new(),
    )
    .await;
}

/// Asks the loop for a cleanup that finds nothing, and waits until it has
/// finished `runs` requests.
async fn wake_with_nothing_to_clean(
    overlays: &AppPosterOverlayServices,
    finished: &mut tokio::sync::watch::Receiver<u64>,
    runs: u64,
) {
    overlays.request_episode_master_cleanup(EpisodeMasterCleanup::FilesRemoved(&[
        "plain-a".to_string()
    ]));
    tokio::time::timeout(LOOP_WAIT, finished.wait_for(|done| *done >= runs))
        .await
        .expect("the loop finishes the request")
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_cleanup_runs_again_with_the_next_request() {
    let (dir, datastore) = services().await;
    let (overlays, _files, episodes) = kept_masters(&datastore, dir.path()).await;
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-ready'",
        Vec::new(),
    )
    .await;
    refuse_master_deletes(&datastore).await;
    let mut runs = overlays.episode_master_runs();
    let (stop, worker) = start_loop(&overlays);

    overlays.request_episode_master_cleanup(EpisodeMasterCleanup::FilesRemoved(&[
        "series-a".to_string()
    ]));
    tokio::time::timeout(LOOP_WAIT, runs.wait_for(|done| *done >= 1))
        .await
        .expect("the failed cleanup finishes")
        .unwrap();
    assert!(master_state(&datastore, "ep-ready").await.is_some());
    assert!(episodes.join("series-a/ep-ready.master.webp").exists());

    // The next request, about another title, carries the held cleanup.
    allow_master_deletes(&datastore).await;
    wake_with_nothing_to_clean(&overlays, &mut runs, 2).await;
    assert_eq!(master_state(&datastore, "ep-ready").await, None);
    assert!(!episodes.join("series-a/ep-ready.master.webp").exists());
    assert!(!episodes.join("series-a/ep-ready.small.webp").exists());
    assert!(episodes.join("series-a/ep-wanted.master.webp").exists());
    assert!(master_state(&datastore, "ep-wanted").await.is_some());

    stop.send(()).unwrap();
    tokio::time::timeout(LOOP_WAIT, worker)
        .await
        .expect("the loop stops")
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cleanup_that_keeps_failing_is_dropped_after_three_attempts() {
    let (dir, datastore) = services().await;
    let (overlays, _files, episodes) = kept_masters(&datastore, dir.path()).await;
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-ready'",
        Vec::new(),
    )
    .await;
    refuse_master_deletes(&datastore).await;
    let mut runs = overlays.episode_master_runs();
    let (stop, worker) = start_loop(&overlays);

    overlays.request_episode_master_cleanup(EpisodeMasterCleanup::FilesRemoved(&[
        "series-a".to_string()
    ]));
    tokio::time::timeout(LOOP_WAIT, runs.wait_for(|done| *done >= 1))
        .await
        .expect("the first attempt finishes")
        .unwrap();
    // Two more requests carry it and fail; the loop waits between them.
    wake_with_nothing_to_clean(&overlays, &mut runs, 2).await;
    wake_with_nothing_to_clean(&overlays, &mut runs, 3).await;
    assert_eq!(*runs.borrow(), 3);

    // The third failure dropped it: a request that would now succeed no
    // longer carries it.
    allow_master_deletes(&datastore).await;
    wake_with_nothing_to_clean(&overlays, &mut runs, 4).await;
    assert!(master_state(&datastore, "ep-ready").await.is_some());
    assert!(episodes.join("series-a/ep-ready.master.webp").exists());

    // A new removal event for the title cleans it up.
    overlays.request_episode_master_cleanup(EpisodeMasterCleanup::FilesRemoved(&[
        "series-a".to_string()
    ]));
    tokio::time::timeout(LOOP_WAIT, runs.wait_for(|done| *done >= 5))
        .await
        .expect("the new cleanup finishes")
        .unwrap();
    assert_eq!(master_state(&datastore, "ep-ready").await, None);
    assert!(!episodes.join("series-a/ep-ready.master.webp").exists());

    stop.send(()).unwrap();
    tokio::time::timeout(LOOP_WAIT, worker)
        .await
        .expect("the loop stops")
        .unwrap();
}

/// Gives `episode_id` a new primary file in place of its old one, in one
/// transaction, as an upgrade does.
async fn replace_primary_file(datastore: &StoreDatastore, episode_id: &str) {
    let episode_id = episode_id.to_string();
    SqlRuntime::run_in_transaction(datastore, "fixture_upgrade", move |tx| {
        let episode_id = episode_id.clone();
        Box::pin(async move {
            let file_id = format!("file-{episode_id}-upgrade");
            tx.execute(
                "DELETE FROM file_episode_map WHERE episode_id = {}",
                &[SqlArg::Text(episode_id.clone())],
            )
            .await?;
            tx.execute(
                "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at)
                 SELECT {}, title_id, {}, 1, {} FROM episodes WHERE id = {}",
                &[
                    SqlArg::Text(file_id.clone()),
                    SqlArg::Text(format!("/episode-fixture/{file_id}.mkv")),
                    SqlArg::Timestamp(Utc::now()),
                    SqlArg::Text(episode_id.clone()),
                ],
            )
            .await?;
            tx.execute(
                "INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot)
                 VALUES ({}, {}, 'primary', '')",
                &[SqlArg::Text(file_id), SqlArg::Text(episode_id)],
            )
            .await?;
            Ok(())
        })
    })
    .await
    .unwrap();
}

/// A cleanup dropped after failing three times is caught by the next full
/// sweep: the master row of the episode left with no file is removed and
/// committed before its files go. A replaced file keeps its master, and
/// nothing else in the folders is touched.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_sweep_clears_a_dropped_cleanup_row_first() {
    let (dir, datastore) = services().await;
    let (overlays, files, episodes) = kept_masters(&datastore, dir.path()).await;
    std::fs::write(episodes.join("series-a/fixture-notes.txt"), b"notes").unwrap();
    std::fs::write(
        episodes.join("series-a/.ep-ready.master.webp.1.2.tmp"),
        b"tmp",
    )
    .unwrap();
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-ready'",
        Vec::new(),
    )
    .await;
    replace_primary_file(&datastore, "ep-wanted").await;
    refuse_master_deletes(&datastore).await;
    let mut runs = overlays.episode_master_runs();
    let (stop, worker) = start_loop(&overlays);

    // Three failed attempts drop the cleanup; a request that would now
    // succeed no longer carries it.
    overlays.request_episode_master_cleanup(EpisodeMasterCleanup::FilesRemoved(&[
        "series-a".to_string()
    ]));
    tokio::time::timeout(LOOP_WAIT, runs.wait_for(|done| *done >= 1))
        .await
        .expect("the first attempt finishes")
        .unwrap();
    wake_with_nothing_to_clean(&overlays, &mut runs, 2).await;
    wake_with_nothing_to_clean(&overlays, &mut runs, 3).await;
    allow_master_deletes(&datastore).await;
    wake_with_nothing_to_clean(&overlays, &mut runs, 4).await;
    assert!(master_state(&datastore, "ep-ready").await.is_some());
    let before = tree(dir.path());

    // The full sweep: when it reaches the files, the row is already gone.
    files.hold_remove.store(true, Ordering::SeqCst);
    overlays.request_episode_master_cleanup(EpisodeMasterCleanup::Sweep);
    tokio::time::timeout(LOOP_WAIT, files.started.notified())
        .await
        .expect("the sweep reaches its removal");
    assert_eq!(master_state(&datastore, "ep-ready").await, None);
    assert!(episodes.join("series-a/ep-ready.master.webp").exists());
    files.release.notify_one();
    tokio::time::timeout(LOOP_WAIT, runs.wait_for(|done| *done >= 5))
        .await
        .expect("the sweep finishes")
        .unwrap();

    let expected = before
        .into_iter()
        .filter(|path| {
            path != "overlays/episodes/series-a/ep-ready.master.webp"
                && path != "overlays/episodes/series-a/ep-ready.small.webp"
        })
        .collect::<Vec<_>>();
    assert_eq!(tree(dir.path()), expected);
    let rows = master_rows(&datastore)
        .await
        .into_iter()
        .map(|(id, ..)| id)
        .collect::<Vec<_>>();
    assert_eq!(rows, vec!["ep-additional-only", "ep-anime", "ep-wanted"]);
    let removed = files
        .removals
        .lock()
        .unwrap()
        .iter()
        .flatten()
        .map(|file| format!("{}/{}", file.title_id, file.episode_id))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(removed, ["series-a/ep-ready".to_string()].into());

    stop.send(()).unwrap();
    tokio::time::timeout(LOOP_WAIT, worker)
        .await
        .expect("the loop stops")
        .unwrap();
}

/// A full sweep leaves the masters of a frozen facet as a cleanup does, and
/// a failed row removal stops it before any file goes.
#[tokio::test]
async fn a_full_sweep_keeps_frozen_masters_and_files_whose_row_stays() {
    let (dir, datastore) = services().await;
    let (overlays, files, episodes) = kept_masters(&datastore, dir.path()).await;
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id IN ('ep-anime', 'ep-ready')",
        Vec::new(),
    )
    .await;
    refuse_master_deletes(&datastore).await;
    let before = tree(dir.path());
    assert!(
        overlays
            .run_episode_master_request(&sweep_all(), &[MediaFacet::Anime])
            .await
            .is_err()
    );
    assert!(master_state(&datastore, "ep-ready").await.is_some());
    assert_eq!(tree(dir.path()), before);
    assert!(files.removals.lock().unwrap().is_empty());

    allow_master_deletes(&datastore).await;
    overlays
        .run_episode_master_request(&sweep_all(), &[MediaFacet::Anime])
        .await
        .unwrap();
    assert_eq!(master_state(&datastore, "ep-ready").await, None);
    assert!(!episodes.join("series-a/ep-ready.master.webp").exists());
    assert!(!episodes.join("series-a/ep-ready.small.webp").exists());
    assert!(master_state(&datastore, "ep-anime").await.is_some());
    assert!(episodes.join("anime-a/ep-anime.master.webp").exists());
    assert!(episodes.join("anime-a/ep-anime.small.webp").exists());
}

/// An episode whose only file is an additional one keeps its master row and
/// files through a file-removal cleanup and through a full sweep: a file's
/// role never decides a master.
#[tokio::test]
async fn an_episode_with_only_an_additional_file_keeps_its_master() {
    let (dir, datastore) = services().await;
    let (overlays, files, _episodes) = kept_masters(&datastore, dir.path()).await;
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-ready'",
        Vec::new(),
    )
    .await;
    file(&datastore, "ep-ready", "series-a", "additional").await;
    let before = tree(dir.path());

    let cleanup = EpisodeMasterRequest {
        cleanup_titles: ["series-a".to_string()].into(),
        ..EpisodeMasterRequest::default()
    };
    for request in [cleanup, sweep_all()] {
        overlays
            .run_episode_master_request(&request, &[])
            .await
            .unwrap();
        assert_eq!(
            master_state(&datastore, "ep-ready").await.as_deref(),
            Some("ready"),
            "{request:?}"
        );
        assert_eq!(tree(dir.path()), before, "{request:?}");
        assert!(files.removals.lock().unwrap().is_empty(), "{request:?}");
    }
}

/// A file-removal cleanup removes the master row and files of an episode
/// left with no file at all, and keeps an upgraded episode's master.
#[tokio::test]
async fn a_cleanup_removes_only_the_master_of_an_episode_with_no_file() {
    let (dir, datastore) = services().await;
    let (overlays, _files, episodes) = kept_masters(&datastore, dir.path()).await;
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-ready'",
        Vec::new(),
    )
    .await;
    replace_primary_file(&datastore, "ep-wanted").await;

    let cleanup = EpisodeMasterRequest {
        cleanup_titles: ["series-a".to_string()].into(),
        ..EpisodeMasterRequest::default()
    };
    overlays
        .run_episode_master_request(&cleanup, &[])
        .await
        .unwrap();
    assert_eq!(master_state(&datastore, "ep-ready").await, None);
    assert!(!episodes.join("series-a/ep-ready.master.webp").exists());
    assert!(!episodes.join("series-a/ep-ready.small.webp").exists());
    assert_eq!(
        master_state(&datastore, "ep-wanted").await.as_deref(),
        Some("ready")
    );
    assert!(episodes.join("series-a/ep-wanted.master.webp").exists());
}

/// An episode with no file linked in any role loses its master row and
/// files through a full sweep; the others keep theirs.
#[tokio::test]
async fn a_full_sweep_removes_the_master_of_an_episode_with_no_file_linked() {
    let (dir, datastore) = services().await;
    let (overlays, _files, episodes) = kept_masters(&datastore, dir.path()).await;
    exec(
        &datastore,
        "DELETE FROM file_episode_map WHERE episode_id = 'ep-wanted'",
        Vec::new(),
    )
    .await;
    let before = tree(dir.path());

    overlays
        .run_episode_master_request(&sweep_all(), &[])
        .await
        .unwrap();
    assert_eq!(master_state(&datastore, "ep-wanted").await, None);
    let expected = before
        .into_iter()
        .filter(|path| {
            path != "overlays/episodes/series-a/ep-wanted.master.webp"
                && path != "overlays/episodes/series-a/ep-wanted.small.webp"
        })
        .collect::<Vec<_>>();
    assert_eq!(tree(dir.path()), expected);
    assert!(!episodes.join("series-a/ep-wanted.master.webp").exists());
    let rows = master_rows(&datastore)
        .await
        .into_iter()
        .map(|(id, ..)| id)
        .collect::<Vec<_>>();
    assert_eq!(rows, vec!["ep-additional-only", "ep-anime", "ep-ready"]);
}

/// On a volume that ignores letter case, a name in other case is the live
/// master's own file; on one that does not, it is a file the row's id
/// names in other case. Either way a file whose id matches a row's when
/// case is ignored is kept, and a rowless one beside it still goes.
#[tokio::test]
async fn a_file_whose_id_differs_from_a_row_only_in_case_is_kept() {
    let (dir, datastore) = services().await;
    let (overlays, _files, episodes) = kept_masters(&datastore, dir.path()).await;
    let title = episodes.join("series-a");
    let master = std::fs::read(title.join("ep-ready.master.webp")).unwrap();
    std::fs::rename(
        title.join("ep-ready.master.webp"),
        title.join("EP-Ready.master.webp"),
    )
    .unwrap();
    std::fs::write(title.join("ep-ghost.small.webp"), b"ghost").unwrap();
    let names = |dir: &std::path::Path| {
        let mut names = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        names.sort();
        names
    };
    assert!(names(&title).contains(&"EP-Ready.master.webp".to_string()));

    overlays
        .run_episode_master_request(&sweep_all(), &[])
        .await
        .unwrap();

    assert_eq!(
        std::fs::read(title.join("EP-Ready.master.webp")).unwrap(),
        master
    );
    assert!(title.join("ep-ready.small.webp").exists());
    assert!(!title.join("ep-ghost.small.webp").exists());
    assert_eq!(
        master_state(&datastore, "ep-ready").await.as_deref(),
        Some("ready")
    );
}

/// The sweep listed a title folder; before its removal another folder, a
/// link to a folder outside the master tree, took the folder's name.
/// Nothing in the link's target is removed, and the moved folder keeps its
/// files too.
#[cfg(unix)]
#[tokio::test]
async fn a_title_folder_swapped_for_a_link_after_the_listing_loses_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let engine = EpisodeMasterEngine::new(dir.path(), Arc::new(ScriptedFetch::default()));
    let episodes = dir.path().join("overlays/episodes");
    let title = episodes.join("series-a");
    std::fs::create_dir_all(&title).unwrap();
    std::fs::write(title.join("ep-orphan.master.webp"), b"listed").unwrap();
    std::fs::write(title.join("ep-orphan.small.webp"), b"listed").unwrap();
    let outside = dir.path().join("fixture-outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("ep-orphan.master.webp"), b"outside").unwrap();
    std::fs::write(outside.join("ep-orphan.small.webp"), b"outside").unwrap();

    let mut sweep = engine.sweep(None);
    let listing = sweep.next_batch(10).await.unwrap().unwrap();
    assert_eq!(listing.files.len(), 2);

    let moved = dir.path().join("fixture-moved");
    std::fs::rename(&title, &moved).unwrap();
    std::os::unix::fs::symlink(&outside, &title).unwrap();

    let removal = engine.remove_master_files(listing.files).await;
    assert_eq!(
        (
            removal.removed,
            removal.failed,
            removal.foreign,
            removal.directories
        ),
        (0, 0, 2, 0)
    );
    for name in ["ep-orphan.master.webp", "ep-orphan.small.webp"] {
        assert_eq!(std::fs::read(outside.join(name)).unwrap(), b"outside");
        assert_eq!(std::fs::read(moved.join(name)).unwrap(), b"listed");
    }
    assert!(
        std::fs::symlink_metadata(&title)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sweep_never_takes_the_files_of_a_fetch_in_progress() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(640, 360);
    let files = Arc::new(HeldMasterFiles::new(dir.path(), fetch));
    *files.hold_make.lock().unwrap() = Some("ep-ready".to_string());
    let overlays = held_overlays(store, files.clone());
    let episodes = dir.path().join("overlays/episodes");
    std::fs::create_dir_all(episodes.join("series-a")).unwrap();
    std::fs::write(episodes.join("series-a/ep-ghost.master.webp"), b"ghost").unwrap();
    let mut runs = overlays.episode_master_runs();
    let (stop, worker) = start_loop(&overlays);

    // The fetch has written its files and holds before its row is saved.
    overlays.request_episode_masters(EpisodeMasterScope::Titles(&["series-a".to_string()]));
    tokio::time::timeout(LOOP_WAIT, files.started.notified())
        .await
        .expect("the fetch holds after writing");
    assert!(episodes.join("series-a/ep-ready.master.webp").exists());
    assert_eq!(master_state(&datastore, "ep-ready").await, None);
    // A sweep asked for now runs after that request has saved its rows.
    overlays.request_episode_master_cleanup(EpisodeMasterCleanup::Sweep);
    files.release.notify_one();
    tokio::time::timeout(LOOP_WAIT, runs.wait_for(|finished| *finished >= 2))
        .await
        .expect("the fetch and the sweep finish")
        .unwrap();
    assert_eq!(
        master_state(&datastore, "ep-ready").await.as_deref(),
        Some("ready")
    );
    assert!(episodes.join("series-a/ep-ready.master.webp").exists());
    assert!(episodes.join("series-a/ep-ready.small.webp").exists());
    assert!(!episodes.join("series-a/ep-ghost.master.webp").exists());
    stop.send(()).unwrap();
    tokio::time::timeout(LOOP_WAIT, worker)
        .await
        .expect("the loop stops")
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fetch_asked_for_during_a_sweep_runs_before_the_sweep_ends() {
    let (dir, datastore) = services().await;
    let (overlays, files, episodes) = kept_masters(&datastore, dir.path()).await;
    // A file for the sweep to remove, and an anime episode still to fetch.
    std::fs::write(episodes.join("series-a/ep-ghost.master.webp"), b"ghost").unwrap();
    exec(
        &datastore,
        "DELETE FROM poster_overlay_episode_masters WHERE episode_id = 'ep-anime'",
        Vec::new(),
    )
    .await;
    std::fs::remove_dir_all(episodes.join("anime-a")).unwrap();
    files.hold_remove.store(true, Ordering::SeqCst);
    let mut runs = overlays.episode_master_runs();
    let (stop, worker) = start_loop(&overlays);

    overlays.request_episode_master_cleanup(EpisodeMasterCleanup::Sweep);
    tokio::time::timeout(LOOP_WAIT, files.started.notified())
        .await
        .expect("the sweep reaches its removal");
    overlays.request_episode_masters(EpisodeMasterScope::Titles(&["anime-a".to_string()]));
    files.release.notify_one();
    tokio::time::timeout(LOOP_WAIT, runs.wait_for(|finished| *finished >= 1))
        .await
        .expect("the sweep finishes")
        .unwrap();
    // The fetch ran inside the sweep's request, between its batches.
    assert_eq!(
        master_state(&datastore, "ep-anime").await.as_deref(),
        Some("ready")
    );
    assert!(!episodes.join("series-a/ep-ghost.master.webp").exists());
    stop.send(()).unwrap();
    tokio::time::timeout(LOOP_WAIT, worker)
        .await
        .expect("the loop stops")
        .unwrap();
}

/// The cleanup read and removal (no file linked, whatever its role), and
/// the sweep's row check, as the store runs them.
const CLEANUP_READ_SQL: &str = "SELECT em.episode_id, em.title_id
   FROM episodes e
   JOIN poster_overlay_episode_masters em ON em.episode_id = e.id
   JOIN titles t ON t.id = e.title_id
  WHERE t.facet NOT IN ({}) AND e.title_id IN ({}, {})
    AND NOT EXISTS (
        SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id
    )";
const CLEANUP_DELETE_SQL: &str = "DELETE FROM poster_overlay_episode_masters
  WHERE episode_id IN ({}, {})
    AND NOT EXISTS (
        SELECT 1 FROM file_episode_map m
         WHERE m.episode_id = poster_overlay_episode_masters.episode_id
    )";
const ROW_CHECK_SQL: &str = "SELECT episode_id, title_id FROM poster_overlay_episode_masters
  WHERE lower(episode_id) IN ({}, {})";

#[tokio::test]
async fn cleanup_reads_use_indexes() {
    let (_dir, datastore) = services().await;
    seed(&datastore).await;
    let plan_of = |sql: &'static str, args: Vec<SqlArg>| {
        let datastore = datastore.clone();
        async move {
            SqlRuntime::fetch_all(
                datastore.read_exec(),
                &format!("EXPLAIN QUERY PLAN {sql}"),
                &args,
            )
            .await
            .unwrap()
            .iter()
            .map(|row| row.text("detail").unwrap())
            .collect::<Vec<_>>()
        }
    };
    let text = |value: &str| SqlArg::Text(value.into());
    let read = plan_of(
        CLEANUP_READ_SQL,
        vec![text("movie"), text("series-a"), text("anime-a")],
    )
    .await;
    for (step, index) in [
        ("SEARCH e USING", "idx_episodes_title"),
        (
            "SEARCH em USING",
            "sqlite_autoindex_poster_overlay_episode_masters_1",
        ),
        ("SEARCH m USING", "idx_file_episode_map_episode "),
    ] {
        assert!(
            read.iter()
                .any(|line| line.starts_with(step) && line.contains(index)),
            "{step} {index}: {read:?}"
        );
    }
    assert!(
        read.iter().all(|line| !line.starts_with("SCAN")),
        "{read:?}"
    );
    for (sql, indexes) in [
        (
            CLEANUP_DELETE_SQL,
            &[
                "sqlite_autoindex_poster_overlay_episode_masters_1",
                "idx_file_episode_map_episode ",
            ][..],
        ),
        (
            ROW_CHECK_SQL,
            &["idx_poster_overlay_episode_masters_id_case"][..],
        ),
    ] {
        let plan = plan_of(sql, vec![text("ep-ready"), text("ep-wanted")]).await;
        for index in indexes {
            assert!(
                plan.iter()
                    .any(|line| line.contains("SEARCH") && line.contains(index)),
                "{index}: {plan:?}"
            );
        }
        assert!(
            plan.iter().all(|line| !line.starts_with("SCAN")),
            "{plan:?}"
        );
    }
}

/// Times a sweep that finds nothing to remove over 20,000 title folders
/// holding 400,000 masters (800,000 files), each with its row, and the
/// Rust heap it peaks at, split into the folder listing and the row
/// checks. A measurement, not a check: run it on its own with
/// `--run-ignored only`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "measurement over a large synthetic master tree"]
async fn measure_a_sweep_that_finds_nothing() {
    const TITLES: usize = 20_000;
    const EPISODES_PER_TITLE: usize = 20;
    const BATCH: usize = 200;
    let (dir, datastore) = services().await;
    library(&datastore, SERIES_LIBRARY, "series").await;
    for sql in [
        format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {TITLES})
             INSERT INTO titles (id, name, facet, created_at, library_id, root_folder_id)
             SELECT printf('title-%06d', i), 'Fixture Series', 'series', '2026-01-01T00:00:00Z',
                    '{SERIES_LIBRARY}', 'root-{SERIES_LIBRARY}' FROM n"
        ),
        format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {EPISODES_PER_TITLE})
             INSERT INTO episodes (id, title_id, episode_type, created_at)
             SELECT printf('%s-e%02d', t.id, n.i), t.id, 'standard', '2026-01-01T00:00:00Z'
               FROM titles t CROSS JOIN n"
        ),
        // Every episode keeps its file, so a full sweep keeps its
        // master.
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at)
         SELECT 'file-' || e.id, e.title_id, '/episode-fixture/' || e.id || '.mkv', 1,
                '2026-01-01T00:00:00Z' FROM episodes e"
            .to_string(),
        "INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot)
         SELECT 'file-' || e.id, e.id, 'primary', '' FROM episodes e"
            .to_string(),
        "INSERT INTO poster_overlay_episode_masters
            (episode_id, title_id, master_state, source_identity, failure_count, updated_at)
         SELECT e.id, e.title_id, 'ready', 'identity', 0, '2026-01-01T00:00:00Z' FROM episodes e"
            .to_string(),
        "ANALYZE".to_string(),
    ] {
        SqlRuntime::execute_write(&datastore, "episode_master_sweep_measure", &sql, Vec::new())
            .await
            .unwrap_or_else(|error| panic!("seed failed: {error}\n{sql}"));
    }
    let data_dir = dir.path().join("data");
    let episodes = data_dir.join("overlays/episodes");
    let seeded = episodes.clone();
    tokio::task::spawn_blocking(move || {
        for title in 1..=TITLES {
            let folder = seeded.join(format!("title-{title:06}"));
            std::fs::create_dir_all(&folder).unwrap();
            for episode in 1..=EPISODES_PER_TITLE {
                for variant in ["master", "small"] {
                    std::fs::File::create(
                        folder.join(format!("title-{title:06}-e{episode:02}.{variant}.webp")),
                    )
                    .unwrap();
                }
            }
        }
    })
    .await
    .unwrap();
    let store = PosterOverlayStore::new(datastore.clone());
    let engine = EpisodeMasterEngine::new(&data_dir, Arc::new(ScriptedFetch::default()));

    fn median(mut runs: Vec<std::time::Duration>) -> String {
        runs.sort();
        format!(
            "median {:?} (fastest {:?}, slowest {:?})",
            runs[runs.len() / 2],
            runs[0],
            runs[runs.len() - 1]
        )
    }
    let (mut listing, mut checks, mut totals, mut peaks) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for _ in 0..7 {
        let baseline = HEAP_LIVE.load(Ordering::Relaxed);
        HEAP_PEAK.store(baseline, Ordering::Relaxed);
        let started = std::time::Instant::now();
        let mut sweep = engine.sweep(None);
        let (mut listed, mut checked) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
        let (mut files, mut kept) = (0, 0);
        loop {
            let at = std::time::Instant::now();
            let Some(batch) = sweep.next_batch(BATCH).await.unwrap() else {
                break;
            };
            listed += at.elapsed();
            files += batch.files.len();
            let ids = batch
                .files
                .iter()
                .map(|file| file.episode_id.clone())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            let at = std::time::Instant::now();
            kept += store
                .episode_master_titles_ignoring_case(&ids)
                .await
                .unwrap()
                .len();
            checked += at.elapsed();
        }
        totals.push(started.elapsed());
        listing.push(listed);
        checks.push(checked);
        peaks.push(HEAP_PEAK.load(Ordering::Relaxed) - baseline);
        assert_eq!(files, TITLES * EPISODES_PER_TITLE * 2);
        assert_eq!(kept, TITLES * EPISODES_PER_TITLE);
    }
    // The same sweep through the master loop's request, end to end.
    let overlays = AppPosterOverlayServices::new(
        Arc::new(store),
        Arc::new(OverlayEngine::new(&data_dir, Arc::new(ScriptedFetch::default())).unwrap()),
    )
    .with_episode_masters(Arc::new(engine));
    let mut requests = Vec::new();
    let mut request_peaks = Vec::new();
    for _ in 0..5 {
        let baseline = HEAP_LIVE.load(Ordering::Relaxed);
        HEAP_PEAK.store(baseline, Ordering::Relaxed);
        let started = std::time::Instant::now();
        overlays
            .run_episode_master_request(&sweep_all(), &[])
            .await
            .unwrap();
        requests.push(started.elapsed());
        request_peaks.push(HEAP_PEAK.load(Ordering::Relaxed) - baseline);
    }
    assert_eq!(
        tree(&episodes.join("title-000001")).len(),
        EPISODES_PER_TITLE * 2
    );
    peaks.sort();
    request_peaks.sort();
    eprintln!("sweep total: {}", median(totals));
    eprintln!("  folder listing: {}", median(listing));
    eprintln!("  row checks: {}", median(checks));
    eprintln!(
        "  heap peak above baseline: median {} bytes, largest {}",
        peaks[peaks.len() / 2],
        peaks[peaks.len() - 1]
    );
    eprintln!("request end to end: {}", median(requests));
    eprintln!(
        "  heap peak above baseline: median {} bytes, largest {}",
        request_peaks[request_peaks.len() / 2],
        request_peaks[request_peaks.len() - 1]
    );
}

/// The overlay columns of one master row: what it was drawn from, the
/// overlay it names, and its housekeeping mark.
async fn overlay_row(
    datastore: &StoreDatastore,
    episode_id: &str,
) -> Option<(Option<String>, Option<String>, Option<String>)> {
    SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT render_input_hash, render_output_digest, purge_marked_at
           FROM poster_overlay_episode_masters WHERE episode_id = {}",
        &[SqlArg::Text(episode_id.into())],
    )
    .await
    .unwrap()
    .map(|row| {
        (
            row.opt_text("render_input_hash").unwrap(),
            row.opt_text("render_output_digest").unwrap(),
            row.opt_text("purge_marked_at").unwrap(),
        )
    })
}

/// Give an episode's primary file a resolution, or none.
async fn file_resolution(datastore: &StoreDatastore, episode_id: &str, size: Option<(u32, u32)>) {
    let (resolution, width, height) = match size {
        Some((width, height)) => (
            Some(format!("{height}p")),
            Some(i64::from(width)),
            Some(i64::from(height)),
        ),
        None => (None, None, None),
    };
    exec(
        datastore,
        "UPDATE media_files SET resolution = {}, video_width = {}, video_height = {}
          WHERE id = {}",
        vec![
            SqlArg::OptText(resolution),
            SqlArg::OptI64(width),
            SqlArg::OptI64(height),
            SqlArg::Text(format!("file-{episode_id}-primary")),
        ],
    )
    .await;
}

#[tokio::test]
async fn episode_overlays_are_drawn_served_and_drawn_again_only_when_badges_change() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    file_resolution(&datastore, "ep-ready", Some((3840, 2160))).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(1920, 1080);
    let overlays = overlays(dir.path(), store, fetch.clone());
    overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    let files = dir.path().join("overlays/episodes/series-a");

    // The episode with a badge has an overlay at the master's size and an
    // in-app copy at the small copy's; it is what both routes serve.
    let (hash, digest, mark) = overlay_row(&datastore, "ep-ready").await.unwrap();
    assert!(hash.is_some() && mark.is_none());
    let digest = digest.expect("an overlay is named");
    let overlay = std::fs::read(files.join("ep-ready.overlay.webp")).unwrap();
    let overlay_small = std::fs::read(files.join("ep-ready.overlay-small.webp")).unwrap();
    assert_eq!(webp_size(&overlay), (1280, 720));
    assert_eq!(webp_size(&overlay_small), (300, 168));
    assert_ne!(
        overlay,
        std::fs::read(files.join("ep-ready.master.webp")).unwrap()
    );
    let (content_type, etag, bytes) = served(&overlays, "ep-ready", "original").await.unwrap();
    assert_eq!(content_type, "image/webp");
    assert_eq!(etag, format!("episode-overlay:{digest}:full"));
    assert_eq!(bytes, overlay);
    let (_, small_etag, bytes) = served(&overlays, "ep-ready", "w300").await.unwrap();
    assert_eq!(small_etag, format!("episode-overlay:{digest}:small"));
    assert_eq!(bytes, overlay_small);

    // An episode no badge applies to keeps serving its plain master and has
    // no overlay file.
    let (plain_hash, plain_digest, _) =
        overlay_row(&datastore, "ep-additional-only").await.unwrap();
    assert!(plain_hash.is_some() && plain_digest.is_none());
    assert!(!files.join("ep-additional-only.overlay.webp").exists());
    let (_, etag, _) = served(&overlays, "ep-additional-only", "original")
        .await
        .unwrap();
    assert!(etag.starts_with("episode-master:"), "{etag}");

    // Nothing changed: a check draws nothing and writes nothing.
    count_master_writes(&datastore).await;
    let rows = master_rows(&datastore).await;
    overlays
        .fetch_episode_masters(EpisodeMasterScope::Renders, &[])
        .await
        .unwrap();
    assert_eq!(master_writes(&datastore).await, 0);
    assert_eq!(master_rows(&datastore).await, rows);
    assert_eq!(
        std::fs::read(files.join("ep-ready.overlay.webp")).unwrap(),
        overlay
    );

    // A replaced file with another resolution draws the overlay again from
    // the same master, which is never fetched again.
    file_resolution(&datastore, "ep-ready", Some((1920, 1080))).await;
    overlays
        .fetch_episode_masters(EpisodeMasterScope::Renders, &[])
        .await
        .unwrap();
    assert_eq!(master_writes(&datastore).await, 1);
    let (_, redrawn, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    let redrawn = redrawn.expect("an overlay is named");
    assert_ne!(redrawn, digest);
    assert_ne!(
        std::fs::read(files.join("ep-ready.overlay.webp")).unwrap(),
        overlay
    );
    assert_eq!(fetch.fetches.load(Ordering::SeqCst), 4);

    // Once no badge applies, the plain master is served again.
    file_resolution(&datastore, "ep-ready", None).await;
    overlays
        .fetch_episode_masters(EpisodeMasterScope::Renders, &[])
        .await
        .unwrap();
    let (_, digest, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    assert_eq!(digest, None);
    let (_, etag, bytes) = served(&overlays, "ep-ready", "original").await.unwrap();
    assert!(etag.starts_with("episode-master:"), "{etag}");
    assert_eq!(
        bytes,
        std::fs::read(files.join("ep-ready.master.webp")).unwrap()
    );
}

/// Episode dates as the test sets them.
#[derive(Default)]
struct ScriptedEpisodeDates {
    dated: Mutex<Vec<scryer_application::overlays::ItemBadgeDate>>,
}

#[async_trait]
impl scryer_application::overlays::ItemBadgeSource for ScriptedEpisodeDates {
    async fn item_badges(
        &self,
        title_ids: &[String],
        _now: chrono::DateTime<Utc>,
    ) -> AppResult<scryer_application::overlays::ItemBadgePlan> {
        Ok(scryer_application::overlays::ItemBadgePlan {
            targets: Vec::new(),
            dated: self
                .dated
                .lock()
                .unwrap()
                .iter()
                .filter(|date| title_ids.contains(&date.title_id))
                .cloned()
                .collect(),
        })
    }
}

fn episode_dated_pass(
    source: &Arc<ScriptedEpisodeDates>,
) -> scryer_application::overlays::OverlayPass {
    scryer_application::overlays::OverlayPass {
        excluded_facets: Vec::new(),
        deletion_dates: None,
        now: Some(Utc::now()),
        item_badges: scryer_application::overlays::ItemBadges::On(source.clone()),
        countdowns: scryer_application::overlays::Countdowns::new(
            "",
            std::iter::empty(),
            "",
            std::iter::empty(),
        ),
    }
}

/// The series titles of a library with an episode overlay that shows a
/// countdown, as the day's rollover walks them.
async fn countdown_episode_titles(datastore: &StoreDatastore) -> Vec<String> {
    PosterOverlayStore::new(datastore.clone())
        .list_countdown_episode_title_ids(SERIES_LIBRARY, None, 10, &[])
        .await
        .unwrap()
}

#[tokio::test]
async fn a_dated_episode_is_drawn_with_its_countdown_and_drawn_again_without_it() {
    use scryer_application::overlays::{
        EpisodeMasterContext, ItemArtworkKind, ItemBadgeDate, OverlayCountdown,
    };
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    file_resolution(&datastore, "ep-ready", Some((3840, 2160))).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(1920, 1080);
    let overlays = overlays(dir.path(), store, fetch.clone());
    overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    let files = dir.path().join("overlays/episodes/series-a");
    let (undated_hash, undated_digest, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    let undated_digest = undated_digest.expect("the badge is drawn");
    let undated = std::fs::read(files.join("ep-ready.overlay.webp")).unwrap();
    assert!(countdown_episode_titles(&datastore).await.is_empty());

    // The episode gets a date: its stored image is drawn again with the
    // landscape countdown, and that is what the route serves.
    let source = Arc::new(ScriptedEpisodeDates::default());
    let date = |days_left: u32| ItemBadgeDate {
        title_id: "series-a".into(),
        kind: ItemArtworkKind::Episode,
        entity_id: "ep-ready".into(),
        season_number: Some(1),
        countdown: OverlayCountdown {
            date: chrono::NaiveDate::from_ymd_opt(2031, 1, 10).unwrap(),
            days_left,
        },
        state_key: format!("ep-ready.{days_left}"),
    };
    *source.dated.lock().unwrap() = vec![date(5)];
    let context = EpisodeMasterContext::of(&episode_dated_pass(&source));
    overlays
        .fetch_episode_masters_in(EpisodeMasterScope::Renders, &context)
        .await
        .unwrap();
    let (dated_hash, dated_digest, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    let dated_digest = dated_digest.expect("an overlay is named");
    assert_ne!(dated_hash, undated_hash);
    assert_ne!(dated_digest, undated_digest);
    let dated = std::fs::read(files.join("ep-ready.overlay.webp")).unwrap();
    assert_ne!(dated, undated, "the countdown is drawn");
    assert_eq!(webp_size(&dated), (1280, 720));
    let (_, etag, bytes) = served(&overlays, "ep-ready", "original").await.unwrap();
    assert_eq!(etag, format!("episode-overlay:{dated_digest}:full"));
    assert_eq!(bytes, dated);
    assert_eq!(countdown_episode_titles(&datastore).await, vec!["series-a"]);
    // A frozen facet's titles are left off the walk.
    assert!(
        PosterOverlayStore::new(datastore.clone())
            .list_countdown_episode_title_ids(SERIES_LIBRARY, None, 10, &[MediaFacet::Series])
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        PosterOverlayStore::new(datastore.clone())
            .list_countdown_episode_title_ids(SERIES_LIBRARY, None, 10, &[MediaFacet::Anime])
            .await
            .unwrap(),
        vec!["series-a"]
    );

    // An episode with no stored image is left as it is: it has no master.
    assert!(!files.join("ep-no-still.overlay.webp").exists());

    // The same day again draws and writes nothing.
    count_master_writes(&datastore).await;
    overlays
        .fetch_episode_masters_in(EpisodeMasterScope::Renders, &context)
        .await
        .unwrap();
    assert_eq!(master_writes(&datastore).await, 0);

    // A new day draws it again with the new count.
    *source.dated.lock().unwrap() = vec![date(4)];
    overlays
        .fetch_episode_masters_in(EpisodeMasterScope::Renders, &context)
        .await
        .unwrap();
    let (_, next_digest, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    assert_ne!(next_digest.as_deref(), Some(dated_digest.as_str()));

    // The date goes: the countdown comes off and the walk no longer lists
    // the title.
    source.dated.lock().unwrap().clear();
    overlays
        .fetch_episode_masters_in(EpisodeMasterScope::Renders, &context)
        .await
        .unwrap();
    let (hash, digest, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    assert_eq!(hash, undated_hash);
    assert!(digest.is_some());
    assert_ne!(digest.as_deref(), Some(dated_digest.as_str()));
    assert!(countdown_episode_titles(&datastore).await.is_empty());
}

#[tokio::test]
async fn a_turned_off_facet_draws_its_episode_countdown_off_once() {
    use scryer_application::overlays::{
        EpisodeMasterContext, ItemArtworkKind, ItemBadgeDate, OverlayCountdown,
    };
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    file_resolution(&datastore, "ep-ready", Some((3840, 2160))).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(1920, 1080);
    let overlays = overlays(dir.path(), store, fetch.clone());
    overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    let files = dir.path().join("overlays/episodes/series-a");
    let (undated_hash, _, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    let source = Arc::new(ScriptedEpisodeDates::default());
    *source.dated.lock().unwrap() = vec![ItemBadgeDate {
        title_id: "series-a".into(),
        kind: ItemArtworkKind::Episode,
        entity_id: "ep-ready".into(),
        season_number: Some(1),
        countdown: OverlayCountdown {
            date: chrono::NaiveDate::from_ymd_opt(2031, 1, 10).unwrap(),
            days_left: 5,
        },
        state_key: "ep-ready.5".into(),
    }];
    overlays
        .fetch_episode_masters_in(
            EpisodeMasterScope::Renders,
            &EpisodeMasterContext::of(&episode_dated_pass(&source)),
        )
        .await
        .unwrap();
    let (dated_hash, _, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    assert_ne!(dated_hash, undated_hash);
    assert_eq!(countdown_episode_titles(&datastore).await, vec!["series-a"]);
    let master = std::fs::read(files.join("ep-ready.master.webp")).unwrap();
    let fetches = fetch.fetches.load(Ordering::SeqCst);
    let neighbour = files.join("notes.txt");
    std::fs::write(&neighbour, b"kept").unwrap();

    // The facet goes off with the date still standing: the stored overlay
    // is drawn once without the countdown, from the same master.
    let frozen = scryer_application::overlays::OverlayPass {
        excluded_facets: vec![MediaFacet::Series],
        ..episode_dated_pass(&source)
    };
    overlays.reconcile_in(&frozen).await.unwrap();
    let (hash, digest, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    assert_eq!(hash, undated_hash);
    assert!(digest.is_some(), "the badge stays");
    assert!(countdown_episode_titles(&datastore).await.is_empty());
    assert_eq!(
        std::fs::read(files.join("ep-ready.master.webp")).unwrap(),
        master
    );
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"kept");

    // Nothing more while it stays off.
    count_master_writes(&datastore).await;
    overlays.reconcile_in(&frozen).await.unwrap();
    assert_eq!(master_writes(&datastore).await, 0);
    assert_eq!(
        fetch.fetches.load(Ordering::SeqCst),
        fetches,
        "no master is fetched again"
    );
}

/// An episode template that draws one red bar, unlike the built-in.
fn red_bar_template(id: &str) -> PosterOverlayTemplate {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 720" data-scryer-version="1"><rect x="40" y="40" width="600" height="160" fill="#d0021b"/></svg>"##;
    let now = Utc::now();
    PosterOverlayTemplate {
        id: id.into(),
        name: "Red bar".into(),
        svg: svg.into(),
        content_hash: template_digest(svg),
        shape: OverlayTemplateShape::Episode,
        countdown_style: scryer_application::overlays::PosterCountdownStyle::default(),
        created_at: now,
        updated_at: now,
    }
}

#[tokio::test]
async fn a_library_draws_its_chosen_episode_template_and_the_built_in_once_it_is_deleted() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    file_resolution(&datastore, "ep-ready", Some((3840, 2160))).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(1920, 1080);
    let overlays = overlays(dir.path(), store, fetch.clone());
    overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    let (builtin_hash, builtin_digest, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    let builtin_digest = builtin_digest.expect("the built-in draws a badge");
    let files = dir.path().join("overlays/episodes/series-a");
    let builtin_overlay = std::fs::read(files.join("ep-ready.overlay.webp")).unwrap();

    // The template keeps its shape, and is written with the library's
    // switches in one update.
    let store = PosterOverlayStore::new(datastore.clone());
    let template = red_bar_template("episode-red-bar");
    store.save_template(&template).await.unwrap();
    store
        .save_template(&PosterOverlayTemplate {
            shape: OverlayTemplateShape::Poster,
            countdown_style: scryer_application::overlays::PosterCountdownStyle::default(),
            ..template.clone()
        })
        .await
        .unwrap();
    store
        .set_library_config(&PosterOverlayLibraryUpdate {
            episode_template_id: Some(Some(&template.id)),
            ..library_switches(SERIES_LIBRARY, false, true)
        })
        .await
        .unwrap();
    let saved = store.list_templates().await.unwrap();
    assert_eq!(
        saved
            .iter()
            .map(|t| (t.id.as_str(), t.shape))
            .collect::<Vec<_>>(),
        vec![("episode-red-bar", OverlayTemplateShape::Episode)]
    );
    let config = |configs: Vec<scryer_application::overlays::PosterOverlayLibraryConfig>,
                  id: &str| {
        configs
            .into_iter()
            .find(|config| config.library_id == id)
            .expect("library row")
    };
    let series = config(store.list_library_configs().await.unwrap(), SERIES_LIBRARY);
    assert!(!series.enabled && series.episodes_enabled);
    assert_eq!(series.template_id, None);
    assert_eq!(
        series.episode_template_id.as_deref(),
        Some("episode-red-bar")
    );

    // An update that leaves the episode template out keeps it.
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, true))
        .await
        .unwrap();
    let series = config(store.list_library_configs().await.unwrap(), SERIES_LIBRARY);
    assert_eq!(
        series.episode_template_id.as_deref(),
        Some("episode-red-bar")
    );

    // A library with no row yet gets one with both switches off.
    library(&datastore, "library-fresh", "series").await;
    store
        .set_library_config(&PosterOverlayLibraryUpdate {
            episode_template_id: Some(Some(&template.id)),
            ..library_switches("library-fresh", false, false)
        })
        .await
        .unwrap();
    let fresh = config(store.list_library_configs().await.unwrap(), "library-fresh");
    assert!(!fresh.enabled && !fresh.episodes_enabled);
    assert_eq!(
        fresh.episode_template_id.as_deref(),
        Some("episode-red-bar")
    );

    // The next check draws the episode with the chosen template; the anime
    // library, which chose none, is left as it was.
    let anime_before = overlay_row(&datastore, "ep-anime").await;
    overlays
        .fetch_episode_masters(EpisodeMasterScope::Renders, &[])
        .await
        .unwrap();
    let (custom_hash, custom_digest, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    assert_ne!(custom_hash, builtin_hash);
    assert_ne!(custom_digest.as_deref(), Some(builtin_digest.as_str()));
    assert_ne!(
        std::fs::read(files.join("ep-ready.overlay.webp")).unwrap(),
        builtin_overlay
    );
    assert_eq!(overlay_row(&datastore, "ep-anime").await, anime_before);

    // Deleting the template returns every library that chose it to the
    // built-in, and the next check draws the built-in again.
    assert!(store.delete_template(&template.id).await.unwrap());
    let configs = store.list_library_configs().await.unwrap();
    assert_eq!(
        config(configs.clone(), SERIES_LIBRARY).episode_template_id,
        None
    );
    assert_eq!(config(configs, "library-fresh").episode_template_id, None);
    overlays
        .fetch_episode_masters(EpisodeMasterScope::Renders, &[])
        .await
        .unwrap();
    let (hash, _, _) = overlay_row(&datastore, "ep-ready").await.unwrap();
    assert_eq!(hash, builtin_hash);
}

#[tokio::test]
async fn a_new_master_drops_the_overlay_drawn_on_the_old_one() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    store
        .save_episode_master_fetches(&[ready("ep-ready", "series-a")])
        .await
        .unwrap();
    store
        .save_episode_overlay_renders(&[EpisodeOverlayRender {
            episode_id: "ep-ready".into(),
            master_digest: "master-ep-ready".into(),
            input_hash: "input-a".into(),
            output_digest: Some("overlay-a".into()),
            at: Utc::now(),
        }])
        .await
        .unwrap();
    // A render of a master that is no longer the ready one is not recorded.
    store
        .save_episode_overlay_renders(&[EpisodeOverlayRender {
            episode_id: "ep-ready".into(),
            master_digest: "master-other".into(),
            input_hash: "input-b".into(),
            output_digest: Some("overlay-b".into()),
            at: Utc::now(),
        }])
        .await
        .unwrap();
    assert_eq!(
        overlay_row(&datastore, "ep-ready").await.unwrap(),
        (Some("input-a".into()), Some("overlay-a".into()), None)
    );
    // The same master saved again keeps its overlay.
    store
        .save_episode_master_fetches(&[ready("ep-ready", "series-a")])
        .await
        .unwrap();
    assert_eq!(
        overlay_row(&datastore, "ep-ready").await.unwrap().1,
        Some("overlay-a".into())
    );
    // A new master does not.
    let mut replaced = ready("ep-ready", "series-a");
    if let EpisodeMasterOutcome::Ready { master, .. } = &mut replaced.outcome {
        master.digest = "master-new".into();
    }
    store
        .save_episode_master_fetches(&[replaced])
        .await
        .unwrap();
    assert_eq!(
        overlay_row(&datastore, "ep-ready").await.unwrap(),
        (None, None, None)
    );
}

#[tokio::test]
async fn switching_episode_overlays_off_marks_masters_for_housekeeping() {
    let (dir, datastore) = services().await;
    let store = seed(&datastore).await;
    file_resolution(&datastore, "ep-ready", Some((1920, 1080))).await;
    file_resolution(&datastore, "ep-anime", Some((1920, 1080))).await;
    let fetch = Arc::new(ScriptedFetch::default());
    *fetch.still.lock().unwrap() = still(640, 360);
    let overlays = overlays(dir.path(), store.clone(), fetch);
    overlays
        .fetch_episode_masters(EpisodeMasterScope::All, &[])
        .await
        .unwrap();
    let episodes = dir.path().join("overlays/episodes");
    let anime_files = vec![
        "anime-a/",
        "anime-a/ep-anime.master.webp",
        "anime-a/ep-anime.overlay-small.webp",
        "anime-a/ep-anime.overlay.webp",
        "anime-a/ep-anime.small.webp",
    ];
    assert!(episodes.join("series-a/ep-ready.overlay.webp").exists());

    // Off, then on again before housekeeping: the mark is cleared and every
    // file is reused.
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, false))
        .await
        .unwrap();
    assert!(
        overlay_row(&datastore, "ep-ready")
            .await
            .unwrap()
            .2
            .is_some()
    );
    assert!(
        overlay_row(&datastore, "ep-anime")
            .await
            .unwrap()
            .2
            .is_none()
    );
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, true))
        .await
        .unwrap();
    assert!(
        overlay_row(&datastore, "ep-ready")
            .await
            .unwrap()
            .2
            .is_none()
    );
    let before = tree(&episodes);
    assert_eq!(overlays.purge_marked_episode_masters().await.unwrap(), 0);
    assert_eq!(tree(&episodes), before);
    assert!(served(&overlays, "ep-ready", "original").await.is_some());

    // Off until housekeeping runs: the series' rows go, then their masters,
    // small copies and overlays; the anime library's stay.
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, false))
        .await
        .unwrap();
    assert_eq!(served(&overlays, "ep-ready", "original").await, None);
    assert_eq!(overlays.purge_marked_episode_masters().await.unwrap(), 3);
    assert_eq!(overlay_row(&datastore, "ep-ready").await, None);
    assert!(overlay_row(&datastore, "ep-anime").await.is_some());
    assert_eq!(tree(&episodes), anime_files);

    // With nothing marked, housekeeping reads and writes nothing more.
    count_master_writes(&datastore).await;
    assert_eq!(overlays.purge_marked_episode_masters().await.unwrap(), 0);
    assert_eq!(master_writes(&datastore).await, 0);
    assert_eq!(tree(&episodes), anime_files);
}

#[tokio::test]
async fn a_master_saved_while_its_library_is_off_is_marked() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, false))
        .await
        .unwrap();
    store
        .save_episode_master_fetches(&[ready("ep-ready", "series-a"), ready("ep-anime", "anime-a")])
        .await
        .unwrap();
    assert!(
        overlay_row(&datastore, "ep-ready")
            .await
            .unwrap()
            .2
            .is_some()
    );
    assert!(
        overlay_row(&datastore, "ep-anime")
            .await
            .unwrap()
            .2
            .is_none()
    );
    assert_eq!(
        store
            .list_purgeable_episode_masters(None, 10)
            .await
            .unwrap(),
        vec!["ep-ready".to_string()]
    );
    // Switched back on before the purge runs, the row stays.
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, true))
        .await
        .unwrap();
    assert!(
        store
            .purge_marked_episode_masters(&["ep-ready".to_string()])
            .await
            .unwrap()
            .is_empty()
    );
    assert!(overlay_row(&datastore, "ep-ready").await.is_some());
}

#[tokio::test]
async fn purgeable_masters_are_read_through_the_mark_index() {
    let (_dir, datastore) = services().await;
    seed(&datastore).await;
    let steps = SqlRuntime::fetch_all(
        datastore.read_exec(),
        "EXPLAIN QUERY PLAN
         SELECT em.episode_id
           FROM poster_overlay_episode_masters em
          WHERE em.purge_marked_at IS NOT NULL AND em.episode_id > {}
            AND NOT EXISTS (
                SELECT 1 FROM titles t
                  JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
                 WHERE t.id = em.title_id AND pol.episodes_enabled = {}
            )
            AND NOT EXISTS (
                SELECT 1 FROM poster_overlay_item_state i
                  JOIN poster_overlay_push_connections pc ON pc.connection_id = i.connection_id
                 WHERE i.entity_id = em.episode_id AND i.entity_kind = 'episode'
                   AND i.master_base = {} AND i.pushed_bytes_digest IS NOT NULL
                   AND pc.enabled = {}
            )
          ORDER BY em.episode_id
          LIMIT {}",
        &[
            SqlArg::Text(String::new()),
            SqlArg::Bool(true),
            SqlArg::Bool(true),
            SqlArg::Bool(true),
            SqlArg::I64(10),
        ],
    )
    .await
    .unwrap()
    .iter()
    .map(|row| row.text("detail").unwrap())
    .collect::<Vec<_>>();
    assert!(
        steps.iter().any(|step| step.starts_with("SEARCH em USING")
            && step.contains("idx_poster_overlay_episode_masters_purge_marked")),
        "{steps:?}"
    );
    assert!(
        steps.iter().any(|step| step.starts_with("SEARCH i USING")
            && step.contains("idx_poster_overlay_item_state_entity")),
        "{steps:?}"
    );
    assert!(
        steps
            .iter()
            .all(|step| !step.contains("TEMP B-TREE") && !step.starts_with("SCAN")),
        "{steps:?}"
    );
}

/// An item of `connection_id` drawn on the master of `episode_id`, with
/// bytes sent when `pushed`.
async fn master_item(
    datastore: &StoreDatastore,
    connection_id: &str,
    episode_id: &str,
    pushed: bool,
) {
    exec(
        datastore,
        "INSERT INTO poster_overlay_item_state
            (connection_id, entity_kind, entity_id, title_id, provider_item_id,
             pushed_bytes_digest, master_base, updated_at)
         VALUES ({}, 'episode', {}, 'series-a', {}, {}, {}, {})",
        vec![
            SqlArg::Text(connection_id.into()),
            SqlArg::Text(episode_id.into()),
            SqlArg::Text(format!("{connection_id}-{episode_id}")),
            SqlArg::OptText(pushed.then(|| "pushed".to_string())),
            SqlArg::Bool(true),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await;
}

async fn push_switch(datastore: &StoreDatastore, connection_id: &str, enabled: bool) {
    exec(
        datastore,
        "INSERT INTO media_server_connections
            (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ({}, 'jellyfin', {}, {}, {}, {})
         ON CONFLICT (id) DO NOTHING",
        vec![
            SqlArg::Text(connection_id.into()),
            SqlArg::Text(connection_id.into()),
            SqlArg::Text(format!("http://{connection_id}.local:8096")),
            SqlArg::Timestamp(Utc::now()),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await;
    exec(
        datastore,
        "INSERT INTO poster_overlay_push_connections (connection_id, enabled, updated_at)
         VALUES ({}, {}, {})
         ON CONFLICT (connection_id) DO UPDATE SET enabled = excluded.enabled",
        vec![
            SqlArg::Text(connection_id.into()),
            SqlArg::Bool(enabled),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await;
}

#[tokio::test]
async fn a_marked_master_waits_for_its_server_reverts() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    store
        .save_episode_master_fetches(&[ready("ep-ready", "series-a")])
        .await
        .unwrap();
    push_switch(&datastore, "connection-on", true).await;
    push_switch(&datastore, "connection-off", false).await;
    // A revert pending on a connection with push off, and one with nothing
    // sent: neither holds the purge.
    master_item(&datastore, "connection-off", "ep-ready", true).await;
    master_item(&datastore, "connection-on", "ep-ready", false).await;
    store
        .set_library_config(&library_switches(SERIES_LIBRARY, false, false))
        .await
        .unwrap();
    let marked = vec!["ep-ready".to_string()];
    assert_eq!(
        store
            .list_purgeable_episode_masters(None, 10)
            .await
            .unwrap(),
        marked
    );

    // Bytes sent on a connection with push on: held until the revert lands.
    exec(
        &datastore,
        "UPDATE poster_overlay_item_state SET pushed_bytes_digest = 'pushed'
          WHERE connection_id = 'connection-on'",
        Vec::new(),
    )
    .await;
    assert!(
        store
            .list_purgeable_episode_masters(None, 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        store
            .purge_marked_episode_masters(&marked)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(overlay_row(&datastore, "ep-ready").await.is_some());

    // That connection's push switched off: nothing more to revert there.
    push_switch(&datastore, "connection-on", false).await;
    assert_eq!(
        store
            .list_purgeable_episode_masters(None, 10)
            .await
            .unwrap(),
        marked
    );
    push_switch(&datastore, "connection-on", true).await;

    // The revert done, its row is released and the master goes.
    exec(
        &datastore,
        "DELETE FROM poster_overlay_item_state WHERE connection_id = 'connection-on'",
        Vec::new(),
    )
    .await;
    assert_eq!(
        store.purge_marked_episode_masters(&marked).await.unwrap(),
        vec![("ep-ready".to_string(), "series-a".to_string())]
    );
    assert_eq!(overlay_row(&datastore, "ep-ready").await, None);
}

#[tokio::test]
async fn a_full_sweep_takes_overlay_files_without_a_master() {
    let (dir, datastore) = services().await;
    let (overlays, files, episodes) = kept_masters(&datastore, dir.path()).await;
    for name in [
        "ep-ghost.overlay.webp",
        "ep-ghost.overlay-small.webp",
        "ep-ready.overlay.webp",
        "ep-ready.overlay-small.webp",
    ] {
        std::fs::write(episodes.join("series-a").join(name), b"overlay").unwrap();
    }
    overlays
        .run_episode_master_request(&sweep_all(), &[])
        .await
        .unwrap();
    assert!(!episodes.join("series-a/ep-ghost.overlay.webp").exists());
    assert!(
        !episodes
            .join("series-a/ep-ghost.overlay-small.webp")
            .exists()
    );
    assert!(episodes.join("series-a/ep-ready.overlay.webp").exists());
    assert!(
        episodes
            .join("series-a/ep-ready.overlay-small.webp")
            .exists()
    );
    let removed = files
        .removals
        .lock()
        .unwrap()
        .iter()
        .flatten()
        .map(|file| format!("{}/{}/{:?}", file.title_id, file.episode_id, file.variant))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        removed,
        [
            "series-a/ep-ghost/Overlay",
            "series-a/ep-ghost/OverlaySmall"
        ]
        .map(String::from)
        .into()
    );
}

#[tokio::test]
async fn a_preview_never_shows_an_episode_of_a_title_with_an_unreadable_facet() {
    let (_dir, datastore) = services().await;
    let store = seed(&datastore).await;
    store
        .save_episode_master_fetches(&[ready("ep-ready", "series-a")])
        .await
        .unwrap();
    let shown = |pinned: Option<&'static str>| {
        let store = store.clone();
        async move {
            store
                .preview_episode_masters(None, pinned, 8)
                .await
                .unwrap()
                .len()
        }
    };
    assert_eq!((shown(None).await, shown(Some("ep-ready")).await), (1, 1));
    exec(
        &datastore,
        "UPDATE titles SET facet = 'synthetic-facet' WHERE id = {}",
        vec![SqlArg::Text("series-a".into())],
    )
    .await;
    assert_eq!((shown(None).await, shown(Some("ep-ready")).await), (0, 0));
}
