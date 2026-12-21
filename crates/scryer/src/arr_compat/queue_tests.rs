use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use scryer_domain::{
    DownloadQueueItem, Library, MediaFacet, Title, TrackedDownloadState, TrackedDownloadStatus,
};
use serde_json::{Value, json};

use crate::arr_compat::repair::tests::{api_key, episode, get, id, library, test_router, title};
use crate::middleware::integration_test_common::TestContext;

const BOUND: Duration = Duration::from_secs(180);

/// Canonical download ids of the fixture's grabs.
const DL_EP1: &str = "00000000-0000-4000-8000-000000000001";
const DL_PACK: &str = "00000000-0000-4000-8000-000000000002";
const DL_MOVIE: &str = "00000000-0000-4000-8000-000000000003";

struct Fixture {
    context: TestContext,
    key: String,
    router: Router,
    shows: Library,
    series: Title,
    other: Title,
    harbour: Title,
    still: Title,
    /// Scryer ids of the series' S01E01, S01E02, S01E03.
    episode_ids: [String; 3],
    /// Their Arr ids, in the same order.
    episodes: [i64; 3],
    series_arr_id: i64,
    harbour_arr_id: i64,
}

async fn exec(context: &TestContext, sql: &str) {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .execute(&context.db.pool)
        .await
        .unwrap();
}

/// A grab Scryer submitted, as history reads it.
async fn grab(context: &TestContext, id: &str, title: &Title, item: &str, episode: Option<&str>) {
    exec(
        context,
        &format!(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ('{id}', 'scryer_submission', '2024-01-01T10:00:00Z')"
        ),
    )
    .await;
    let episode = episode.map_or("NULL".to_owned(), |episode| format!("'{episode}'"));
    exec(
        context,
        &format!(
            "INSERT INTO download_submissions
                 (id, title_id, facet, download_client_id, download_client_type,
                  download_client_item_id, source_title, submitted_at, episode_id)
             VALUES ('{id}', '{}', '{}', 'client-1', 'sabnzbd', '{item}',
                     'Release {item}', '2024-01-01T10:00:00Z', {episode})",
            title.id,
            title.facet.as_str()
        ),
    )
    .await;
}

/// A download as the client reports it.
fn item(
    client_item: &str,
    client_type: &str,
    title: Option<&Title>,
    episode: Option<&str>,
    state: &str,
    remaining_seconds: Option<i64>,
) -> DownloadQueueItem {
    serde_json::from_value(json!({
        "id": format!("queue-{client_item}"),
        "title_id": title.map(|title| title.id.clone()),
        "episode_id": episode,
        "title_name": format!("Release {client_item}"),
        "facet": title.map(|title| title.facet.as_str().to_owned()),
        "client_id": "client-1",
        "client_name": "Fixture client",
        "client_type": client_type,
        "state": state,
        "progress_percent": 40,
        "size_bytes": 1_000,
        "remaining_seconds": remaining_seconds,
        "queued_at": "2024-01-01T10:00:00Z",
        "last_updated_at": "2024-01-01T10:05:00Z",
        "attention_required": false,
        "attention_reason": null,
        "download_client_item_id": client_item,
        "import_status": null,
        "import_error_code": null,
        "import_error_message": null,
        "imported_at": null,
        "is_scryer_origin": true,
    }))
    .unwrap()
}

/// Replaces the queue the app serves and waits until it is committed.
async fn stage(context: &TestContext, items: Vec<DownloadQueueItem>) {
    let mut sync = context.download_queue_snapshot.subscribe();
    let before = sync.borrow_and_update().revision;
    context.download_queue_snapshot.stage_success(items).await;
    sync.wait_for(|sync| sync.revision > before).await.unwrap();
}

/// The queue: one episode of the series, a pack of its other two episodes,
/// two movies (one by torrent, paused), a download in a second series
/// library, a failed download and one Scryer cannot place.
fn queue_items(fixture: &Fixture) -> Vec<DownloadQueueItem> {
    let [e1, _, _] = &fixture.episode_ids;
    let mut ep1 = item(
        "sab-ep1",
        "sabnzbd",
        Some(&fixture.series),
        Some(e1),
        "downloading",
        Some(300),
    );
    ep1.tracked_state = Some(TrackedDownloadState::Downloading);
    let pack = item(
        "sab-pack",
        "sabnzbd",
        Some(&fixture.series),
        None,
        "downloading",
        Some(100),
    );
    let mut harbour = item(
        "sab-movie",
        "sabnzbd",
        Some(&fixture.harbour),
        None,
        "queued",
        None,
    );
    harbour.tracked_status = Some(TrackedDownloadStatus::Warning);
    harbour.tracked_status_messages = vec!["Fixture note".into()];
    // No plugin answers for this client type here, so the protocol comes
    // from what the client reports for the job.
    let mut still = item(
        "qb-movie",
        "qbittorrent",
        Some(&fixture.still),
        None,
        "paused",
        Some(50),
    );
    still.client_job_protocol = Some(scryer_domain::ClientJobProtocol::Torrent);
    let other = item(
        "sab-other",
        "sabnzbd",
        Some(&fixture.other),
        None,
        "downloading",
        Some(10),
    );
    let mut failed = item(
        "sab-failed",
        "sabnzbd",
        Some(&fixture.series),
        Some(e1),
        "failed",
        None,
    );
    failed.tracked_state = Some(TrackedDownloadState::Failed);
    let foreign = item("foreign-job", "sabnzbd", None, None, "downloading", Some(5));
    vec![ep1, pack, harbour, still, other, failed, foreign]
}

async fn fixture() -> Fixture {
    let context = TestContext::new().await;
    let admin = context.app.find_or_create_default_user().await.unwrap();
    let key = api_key(&context, &admin).await;
    let shows = library(&context, &admin, MediaFacet::Series, "/fixture/series").await;
    let other_shows = library(&context, &admin, MediaFacet::Series, "/fixture/more-series").await;
    let movies = library(&context, &admin, MediaFacet::Movie, "/fixture/movies").await;
    let series = title(
        &context,
        &admin,
        &shows,
        MediaFacet::Series,
        "Paper Lantern",
    )
    .await;
    let other = title(
        &context,
        &admin,
        &other_shows,
        MediaFacet::Series,
        "Hollow Pine",
    )
    .await;
    let harbour = title(
        &context,
        &admin,
        &movies,
        MediaFacet::Movie,
        "Quiet Harbour",
    )
    .await;
    let still = title(&context, &admin, &movies, MediaFacet::Movie, "Still Water").await;
    let e1 = episode(&context, &admin, &series, "1", "1").await;
    let e2 = episode(&context, &admin, &series, "1", "2").await;
    let e3 = episode(&context, &admin, &series, "1", "3").await;

    grab(&context, DL_EP1, &series, "sab-ep1", Some(&e1)).await;
    grab(&context, DL_PACK, &series, "sab-pack", None).await;
    exec(
        &context,
        &format!(
            "INSERT INTO download_submission_episode_links (download_id, episode_id)
             VALUES ('{DL_PACK}', '{e3}'), ('{DL_PACK}', '{e2}')"
        ),
    )
    .await;
    grab(&context, DL_MOVIE, &harbour, "sab-movie", None).await;

    let router = test_router(&context);
    let (_, list) = get(&router, &key, "/compat/sonarr/api/v3/series").await;
    let series_arr_id = list
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["title"] == "Paper Lantern")
        .map(id)
        .unwrap();
    let (_, rows) = get(
        &router,
        &key,
        &format!("/compat/sonarr/api/v3/episode?seriesId={series_arr_id}"),
    )
    .await;
    let rows = rows.as_array().unwrap();
    let episode_arr_id = |number: i64| {
        rows.iter()
            .find(|row| row["episodeNumber"] == number)
            .map(id)
            .unwrap()
    };
    let episodes = [episode_arr_id(1), episode_arr_id(2), episode_arr_id(3)];
    let (_, movies) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
    let harbour_arr_id = movies
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["title"] == "Quiet Harbour")
        .map(id)
        .unwrap();
    let fixture = Fixture {
        context,
        key,
        router,
        shows,
        series,
        other,
        harbour,
        still,
        episode_ids: [e1, e2, e3],
        episodes,
        series_arr_id,
        harbour_arr_id,
    };
    stage(&fixture.context, queue_items(&fixture)).await;
    fixture
}

impl Fixture {
    async fn read(&self, uri: &str) -> Value {
        let (status, body) = get(&self.router, &self.key, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }
}

/// Each record as (downloadId, episodeId or movieId).
fn records(body: &Value) -> Vec<(String, i64)> {
    let rows = body.get("records").unwrap_or(body);
    rows.as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let owner = row
                .get("episodeId")
                .or_else(|| row.get("movieId"))
                .and_then(Value::as_i64)
                .unwrap_or(0);
            (row["downloadId"].as_str().unwrap().to_owned(), owner)
        })
        .collect()
}

fn pairs(expected: &[(&str, i64)]) -> Vec<(String, i64)> {
    expected
        .iter()
        .map(|(download, owner)| ((*download).to_owned(), *owner))
        .collect()
}

#[tokio::test]
async fn the_queue_lists_each_flavors_downloads_in_sonarrs_envelope() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let [e1, e2, e3] = fixture.episodes;

        let sonarr = fixture.read("/compat/sonarr/api/v3/queue").await;
        assert_eq!(sonarr["page"], 1);
        assert_eq!(sonarr["pageSize"], 10);
        assert_eq!(sonarr["sortKey"], "timeleft");
        assert_eq!(sonarr["sortDirection"], "ascending");
        assert_eq!(sonarr["totalRecords"], 4);
        // Soonest to finish first; the pack is one record per episode, in
        // episode order. The failed download and the one with no title are
        // not in the queue; the movies are Radarr's.
        let other_record = &sonarr["records"][0];
        assert_eq!(other_record["downloadId"], "sab-other");
        assert!(other_record.get("episodeId").is_none());
        assert_eq!(
            records(&sonarr)[1..],
            pairs(&[("sab-pack", e2), ("sab-pack", e3), ("sab-ep1", e1)])
        );
        let ep1 = &sonarr["records"][3];
        assert_eq!(ep1["seriesId"], fixture.series_arr_id);
        assert_eq!(ep1["title"], "Release sab-ep1");
        assert_eq!(ep1["downloadClient"], "Fixture client");
        assert_eq!(ep1["protocol"], "usenet");
        assert_eq!(ep1["status"], "downloading");
        assert_eq!(ep1["trackedDownloadState"], "downloading");
        assert_eq!(ep1["trackedDownloadStatus"], "ok");
        assert_eq!(ep1["statusMessages"], json!([]));
        assert!(ep1.get("movieId").is_none());
        let ids: std::collections::HashSet<i64> = sonarr["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(id)
            .collect();
        assert_eq!(ids.len(), 4, "every record has its own id");

        let radarr = fixture.read("/compat/radarr/api/v3/queue").await;
        assert_eq!(radarr["totalRecords"], 2);
        let still = &radarr["records"][0];
        assert_eq!(still["downloadId"], "qb-movie");
        assert_eq!(still["protocol"], "torrent");
        assert_eq!(still["status"], "paused");
        assert_eq!(still["trackedDownloadState"], "downloading");
        assert!(still.get("seriesId").is_none() && still.get("episodeId").is_none());
        let harbour = &radarr["records"][1];
        assert_eq!(harbour["downloadId"], "sab-movie");
        assert_eq!(harbour["movieId"], fixture.harbour_arr_id);
        assert_eq!(harbour["status"], "queued");
        assert_eq!(harbour["trackedDownloadStatus"], "warning");
        assert_eq!(
            harbour["statusMessages"],
            json!([{ "title": "Release sab-movie", "messages": ["Fixture note"] }])
        );

        // Ids hold from one read to the next.
        assert_eq!(fixture.read("/compat/sonarr/api/v3/queue").await, sonarr);

        // Unknown parameters change nothing; an unknown protocol is ignored.
        assert_eq!(
            fixture
                .read(
                    "/compat/sonarr/api/v3/queue?includeUnknownSeriesItems=true\
                     &includeSeries=true&sortKey=progress&sortDirection=descending\
                     &protocol=carrier-pigeon&status=paused"
                )
                .await,
            sonarr
        );
        for protocol in ["torrent", "Torrent", "2"] {
            let torrent = fixture
                .read(&format!("/compat/radarr/api/v3/queue?protocol={protocol}"))
                .await;
            assert_eq!(torrent["totalRecords"], 1, "{protocol}");
            assert_eq!(torrent["records"][0]["downloadId"], "qb-movie");
        }

        // The download id is the one history reports for the same grab.
        let history = fixture
            .read("/compat/sonarr/api/v3/history?downloadId=sab-ep1")
            .await;
        assert_eq!(history["records"][0]["eventType"], "grabbed");
        assert_eq!(history["records"][0]["downloadId"], ep1["downloadId"]);

        let (status, _) = get(&fixture.router, "not-a-key", "/compat/sonarr/api/v3/queue").await;
        assert!(status.is_client_error(), "{status}");
        let (status, _) = get(
            &fixture.router,
            "not-a-key",
            "/compat/radarr/api/v3/queue/details",
        )
        .await;
        assert!(status.is_client_error(), "{status}");
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn queue_pages_are_exact_and_cut_to_the_maximum() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let all = records(&fixture.read("/compat/sonarr/api/v3/queue").await);

        let mut walked = Vec::new();
        for page in 1..=2 {
            let body = fixture
                .read(&format!(
                    "/compat/sonarr/api/v3/queue?page={page}&pageSize=3"
                ))
                .await;
            assert_eq!(body["page"], page);
            assert_eq!(body["pageSize"], 3);
            assert_eq!(body["totalRecords"], 4, "page {page}");
            walked.extend(records(&body));
        }
        assert_eq!(walked, all);

        let past = fixture
            .read("/compat/sonarr/api/v3/queue?page=9&pageSize=3")
            .await;
        assert_eq!(past["records"], json!([]));
        assert_eq!(past["totalRecords"], 4);
        assert_eq!(past["page"], 9);

        let huge = fixture
            .read("/compat/sonarr/api/v3/queue?pageSize=50000")
            .await;
        assert_eq!(huge["pageSize"], 5_000);
        assert_eq!(records(&huge), all);

        let defaults = fixture
            .read("/compat/sonarr/api/v3/queue?page=0&pageSize=-4")
            .await;
        assert_eq!(
            (defaults["page"].clone(), defaults["pageSize"].clone()),
            (json!(1), json!(10))
        );

        let (status, _) = get(
            &fixture.router,
            &fixture.key,
            "/compat/sonarr/api/v3/queue?page=two",
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn queue_details_return_only_the_named_items() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let [e1, e2, e3] = fixture.episodes;
        let details = |query: String| {
            let fixture = &fixture;
            async move {
                let body = fixture
                    .read(&format!("/compat/sonarr/api/v3/queue/details{query}"))
                    .await;
                assert!(body.is_array(), "{body}");
                records(&body)
            }
        };

        // A pack is found by any one of its episodes, and only that
        // episode's record comes back.
        assert_eq!(
            details(format!("?episodeIds={e3}")).await,
            pairs(&[("sab-pack", e3)])
        );
        let comma = details(format!("?episodeIds={e1},{e3}")).await;
        assert_eq!(comma, pairs(&[("sab-pack", e3), ("sab-ep1", e1)]));
        assert_eq!(
            details(format!("?episodeIds={e1}&episodeIds={e3}")).await,
            comma
        );
        assert_eq!(
            details(format!("?episodeIds={e3},{e1}&episodeIds={e3}")).await,
            comma
        );
        assert_eq!(details("?episodeIds=999999".into()).await, Vec::new());

        let series = details(format!("?seriesId={}", fixture.series_arr_id)).await;
        assert_eq!(
            series,
            pairs(&[("sab-pack", e2), ("sab-pack", e3), ("sab-ep1", e1)])
        );
        // The series wins over episodes, as in Sonarr; unknown ids name nothing.
        assert_eq!(
            details(format!(
                "?seriesId={}&episodeIds={e1}",
                fixture.series_arr_id
            ))
            .await,
            series
        );
        assert_eq!(details("?seriesId=999999".into()).await, Vec::new());
        // Without a filter, every record; other parameters are ignored.
        assert_eq!(
            details("?includeSeries=true&includeEpisode=true".into()).await,
            records(
                &fixture
                    .read("/compat/sonarr/api/v3/queue?pageSize=100")
                    .await
            )
        );

        let too_many = (1..=1_001)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let (status, _) = get(
            &fixture.router,
            &fixture.key,
            &format!("/compat/sonarr/api/v3/queue/details?episodeIds={too_many}"),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let movie = fixture
            .read(&format!(
                "/compat/radarr/api/v3/queue/details?movieId={}",
                fixture.harbour_arr_id
            ))
            .await;
        assert_eq!(
            records(&movie),
            pairs(&[("sab-movie", fixture.harbour_arr_id)])
        );
        assert_eq!(movie[0]["title"], "Release sab-movie");

        // Each flavor reads only its own: a series id names nothing on
        // Radarr, a movie id nothing on Sonarr.
        let radarr = fixture.read("/compat/radarr/api/v3/queue/details").await;
        assert_eq!(
            records(&radarr)
                .iter()
                .map(|(download, _)| download.as_str())
                .collect::<Vec<_>>(),
            ["qb-movie", "sab-movie"]
        );
        let radarr_series = fixture
            .read(&format!(
                "/compat/radarr/api/v3/queue/details?movieId={}",
                fixture.series_arr_id
            ))
            .await;
        assert_eq!(radarr_series, json!([]));
        assert_eq!(
            details(format!("?seriesId={}", fixture.harbour_arr_id)).await,
            Vec::new()
        );
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn a_library_endpoint_serves_only_its_librarys_queue() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let base = format!("/compat/sonarr/library/{}/api/v3", fixture.shows.id);
        let queue = fixture.read(&format!("{base}/queue")).await;
        assert_eq!(queue["totalRecords"], 3);
        assert!(
            records(&queue)
                .iter()
                .all(|(download, _)| download != "sab-other"),
            "{queue}"
        );
        let details = fixture.read(&format!("{base}/queue/details")).await;
        assert_eq!(records(&details), records(&queue));
        // The other library's series is not readable through this one.
        let unscoped = fixture.read("/compat/sonarr/api/v3/queue").await;
        let other_series = unscoped["records"][0]["seriesId"].as_i64().unwrap();
        let narrowed = fixture
            .read(&format!("{base}/queue/details?seriesId={other_series}"))
            .await;
        assert_eq!(narrowed, json!([]));
        let _ = &fixture.other;
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

async fn queue_ids(context: &TestContext) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT scryer_id FROM arr_compat_ids WHERE kind = 'queue' ORDER BY scryer_id",
    )
    .fetch_all(&context.db.pool)
    .await
    .unwrap()
}

/// Housekeeping drops the ids of downloads that left the queue, keeps the
/// rest, and with nothing gone takes no write.
#[tokio::test]
async fn queue_ids_of_finished_downloads_are_pruned() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let sonarr = fixture.read("/compat/sonarr/api/v3/queue").await;
        fixture.read("/compat/radarr/api/v3/queue").await;
        assert_eq!(queue_ids(&fixture.context).await.len(), 6);

        // The pack and a movie finish; everything else is still queued.
        let left: Vec<DownloadQueueItem> = queue_items(&fixture)
            .into_iter()
            .filter(|item| {
                !matches!(
                    item.download_client_item_id.as_str(),
                    "sab-pack" | "qb-movie"
                )
            })
            .collect();
        stage(&fixture.context, left).await;
        assert_eq!(
            fixture
                .context
                .app
                .prune_arr_compat_queue_ids()
                .await
                .unwrap(),
            3
        );
        let kept = queue_ids(&fixture.context).await;
        assert_eq!(kept.len(), 3);
        assert!(
            kept.iter()
                .all(|key| !key.contains("sab-pack") && !key.contains("qb-movie")),
            "{kept:?}"
        );
        // The records still queued keep their ids.
        let after = fixture.read("/compat/sonarr/api/v3/queue").await;
        let ids = |body: &Value, download: &str| -> Vec<i64> {
            body["records"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|row| row["downloadId"] == download)
                .map(id)
                .collect()
        };
        for download in ["sab-ep1", "sab-other"] {
            assert_eq!(ids(&after, download), ids(&sonarr, download), "{download}");
        }

        // With nothing gone the pass only reads: it finishes while the single
        // writer is held, which any write would wait on.
        let held = fixture.context.db.writer_gate.clone().lock_owned().await;
        let pruned = tokio::time::timeout(
            Duration::from_secs(60),
            fixture.context.app.prune_arr_compat_queue_ids(),
        )
        .await
        .expect("a pass with nothing to prune must not wait for the writer")
        .unwrap();
        drop(held);
        assert_eq!(pruned, 0);
        assert_eq!(queue_ids(&fixture.context).await, kept);
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}
