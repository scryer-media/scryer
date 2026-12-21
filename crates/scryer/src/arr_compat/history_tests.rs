use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use scryer_application::MediaFileRole;
use scryer_domain::{Library, MediaFacet, Title};
use serde_json::{Value, json};

use crate::arr_compat::repair::tests::{
    api_key, episode, file, get, id, library, test_router, title,
};
use crate::middleware::integration_test_common::TestContext;

const BOUND: Duration = Duration::from_secs(120);

struct Fixture {
    context: TestContext,
    key: String,
    router: Router,
    shows: Library,
    series: Title,
    /// Episode Arr ids of the series, S01E01, S01E02, S01E03.
    episodes: [i64; 3],
    /// The Arr id of the S01E01 file.
    episode_file: i64,
    movie_arr_id: i64,
    movie_file: i64,
}

async fn exec(context: &TestContext, sql: &str) {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .execute(&context.db.pool)
        .await
        .unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn grab(
    context: &TestContext,
    id: &str,
    origin: &str,
    title: Option<&Title>,
    item: &str,
    episode: Option<&str>,
    submitted_at: &str,
    failed_at: Option<&str>,
) {
    exec(
        context,
        &format!(
            "INSERT INTO downloads (id, origin, created_at) VALUES ('{id}', '{origin}', '{submitted_at}')"
        ),
    )
    .await;
    let (title_id, facet) = title.map_or((String::new(), String::new()), |title| {
        (title.id.clone(), title.facet.as_str().to_owned())
    });
    let episode = episode.map_or("NULL".to_owned(), |episode| format!("'{episode}'"));
    let (state, state_at) = failed_at.map_or(("NULL".to_owned(), "NULL".to_owned()), |at| {
        ("'failed'".to_owned(), format!("'{at}'"))
    });
    exec(
        context,
        &format!(
            "INSERT INTO download_submissions
                 (id, title_id, facet, download_client_id, download_client_type,
                  download_client_item_id, source_title, submitted_at, episode_id,
                  tracked_state, tracked_state_at)
             VALUES ('{id}', '{title_id}', '{facet}', 'client-1', 'sabnzbd', '{item}',
                     'Release {id}', '{submitted_at}', {episode}, {state}, {state_at})"
        ),
    )
    .await;
}

#[allow(clippy::too_many_arguments)]
async fn import(
    context: &TestContext,
    id: &str,
    download: &str,
    item: &str,
    title: &Title,
    episode: Option<&str>,
    file_id: Option<&str>,
    result: &str,
    created_at: &str,
) {
    let episode = episode.map_or("NULL".to_owned(), |episode| format!("'{episode}'"));
    let file_id = file_id.map_or("NULL".to_owned(), |file| format!("'{file}'"));
    exec(
        context,
        &format!(
            "INSERT INTO download_import_artifacts
                 (id, source_system, source_ref, source_client_id, canonical_download_id,
                  relative_path, normalized_file_name, media_kind, title_id, episode_id, result,
                  imported_media_file_id, created_at)
             VALUES ('{id}', 'sabnzbd', '{item}', 'client-1', '{download}',
                     'dropped/{id}.mkv', '{id}.mkv', 'episode', '{}', {episode}, '{result}',
                     {file_id}, '{created_at}')",
            title.id
        ),
    )
    .await;
}

/// A series with three episodes and a movie, with grabs, a failure and
/// imports among them, plus a grab in a second series library and a download
/// Scryer did not submit. Newest first, the series history is: the second
/// library's grab, the foreign import, the pack's failure, the pack's grab,
/// the S01E01 import, the S01E01 grab.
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
    let movie = title(
        &context,
        &admin,
        &movies,
        MediaFacet::Movie,
        "Quiet Harbour",
    )
    .await;
    let e1 = episode(&context, &admin, &series, "1", "1").await;
    let e2 = episode(&context, &admin, &series, "1", "2").await;
    let e3 = episode(&context, &admin, &series, "1", "3").await;
    let e1_file = file(
        &context,
        &series,
        "Season 01/Paper Lantern S01E01.mkv",
        900,
        MediaFileRole::Primary,
    )
    .await;
    context
        .link_primary_file_to_episode(&series.id, &e1_file, &e1)
        .await
        .unwrap();
    let movie_file = file(
        &context,
        &movie,
        "Quiet Harbour (2024).mkv",
        4_000,
        MediaFileRole::Primary,
    )
    .await;

    grab(
        &context,
        "dl-ep1",
        "scryer_submission",
        Some(&series),
        "sab-ep1",
        Some(&e1),
        "2024-01-01T10:00:00Z",
        None,
    )
    .await;
    grab(
        &context,
        "dl-pack",
        "scryer_submission",
        Some(&series),
        "sab-pack",
        None,
        "2024-01-02T10:00:00Z",
        Some("2024-01-02T12:00:00Z"),
    )
    .await;
    exec(
        &context,
        &format!(
            "INSERT INTO download_submission_episode_links (download_id, episode_id)
             VALUES ('dl-pack', '{e1}'), ('dl-pack', '{e2}')"
        ),
    )
    .await;
    grab(
        &context,
        "dl-movie",
        "scryer_submission",
        Some(&movie),
        "sab-movie",
        None,
        "2024-01-03T10:00:00Z",
        None,
    )
    .await;
    grab(
        &context,
        "dl-foreign",
        "foreign_observation",
        None,
        "foreign-job",
        None,
        "2024-01-04T09:00:00Z",
        None,
    )
    .await;
    grab(
        &context,
        "dl-other",
        "scryer_submission",
        Some(&other),
        "sab-other",
        None,
        "2024-01-05T10:00:00Z",
        None,
    )
    .await;

    import(
        &context,
        "art-ep1",
        "dl-ep1",
        "sab-ep1",
        &series,
        Some(&e1),
        Some(&e1_file),
        "imported",
        "2024-01-01T11:00:00Z",
    )
    .await;
    // The import's run, with the folder the client reported.
    exec(
        &context,
        r#"INSERT INTO imports (id, source_system, source_ref, import_type, status,
                                payload_json, created_at, updated_at)
           VALUES ('imp-ep1', 'sabnzbd', 'sab-ep1', 'tv_download', 'completed',
                   '{"completed":{"dest_dir":"/fixture/downloads/tv/Release dl-ep1"}}',
                   '2024-01-01T11:00:00Z', '2024-01-01T11:00:00Z')"#,
    )
    .await;
    exec(
        &context,
        "UPDATE download_import_artifacts SET import_id = 'imp-ep1' WHERE id = 'art-ep1'",
    )
    .await;
    // A file the import passed over is no history.
    import(
        &context,
        "art-ep1-sample",
        "dl-ep1",
        "sab-ep1",
        &series,
        Some(&e1),
        None,
        "rejected",
        "2024-01-01T11:00:01Z",
    )
    .await;
    import(
        &context,
        "art-foreign",
        "dl-foreign",
        "foreign-job",
        &series,
        Some(&e3),
        None,
        "imported",
        "2024-01-04T10:00:00Z",
    )
    .await;
    import(
        &context,
        "art-movie",
        "dl-movie",
        "sab-movie",
        &movie,
        None,
        Some(&movie_file),
        "imported",
        "2024-01-03T11:00:00Z",
    )
    .await;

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
    let episode_id = |number: i64| {
        rows.iter()
            .find(|row| row["episodeNumber"] == number)
            .map(id)
            .unwrap()
    };
    let episodes = [episode_id(1), episode_id(2), episode_id(3)];
    let episode_file = rows.iter().find(|row| row["episodeNumber"] == 1).unwrap()["episodeFileId"]
        .as_i64()
        .unwrap();
    let (_, movies_list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
    let harbour = &movies_list.as_array().unwrap()[0];
    let movie_arr_id = id(harbour);
    let movie_file_arr_id = harbour["movieFileId"].as_i64().unwrap();
    Fixture {
        context,
        key,
        router,
        shows,
        series,
        episodes,
        episode_file,
        movie_arr_id,
        movie_file: movie_file_arr_id,
    }
}

impl Fixture {
    async fn history(&self, uri: &str) -> Value {
        let (status, body) = get(&self.router, &self.key, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }
}

/// `(eventType, downloadId)` of each record, in order.
fn events(page: &Value) -> Vec<(String, String)> {
    page["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| {
            (
                record["eventType"].as_str().unwrap().to_owned(),
                record["downloadId"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter()
        .map(|(event, download)| ((*event).to_owned(), (*download).to_owned()))
        .collect()
}

const SERIES_HISTORY: [(&str, &str); 6] = [
    ("grabbed", "sab-other"),
    ("downloadFolderImported", "foreign-job"),
    ("downloadFailed", "sab-pack"),
    ("grabbed", "sab-pack"),
    ("downloadFolderImported", "sab-ep1"),
    ("grabbed", "sab-ep1"),
];

#[tokio::test]
async fn history_answers_in_the_sonarr_envelope_newest_first() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let page = fixture.history("/compat/sonarr/api/v3/history").await;
        assert_eq!(page["page"], 1);
        assert_eq!(page["pageSize"], 10);
        assert_eq!(page["sortKey"], "date");
        assert_eq!(page["sortDirection"], "descending");
        assert_eq!(page["totalRecords"], 6);
        assert_eq!(events(&page), pairs(&SERIES_HISTORY));

        let records = page["records"].as_array().unwrap();
        let imported = &records[4];
        assert_eq!(imported["episodeId"], fixture.episodes[0]);
        assert_eq!(imported["sourceTitle"], "Release dl-ep1");
        assert_eq!(imported["date"], "2024-01-01T11:00:00Z");
        assert_eq!(imported["data"]["fileId"], fixture.episode_file.to_string());
        // Like an Arr, the dropped path is where the client put the file.
        assert_eq!(
            imported["data"]["droppedPath"],
            "/fixture/downloads/tv/Release dl-ep1/dropped/art-ep1.mkv"
        );
        assert_eq!(
            imported["data"]["importedPath"],
            format!(
                "{}/Season 01/Paper Lantern S01E01.mkv",
                fixture.series.folder_path.as_deref().unwrap()
            )
        );
        assert!(imported.get("movieId").is_none());
        let grabbed = &records[5];
        assert_eq!(grabbed["episodeId"], fixture.episodes[0]);
        assert_eq!(grabbed["sourceTitle"], "Release dl-ep1");
        assert_eq!(grabbed["date"], "2024-01-01T10:00:00Z");
        assert_eq!(grabbed["data"], serde_json::json!({}));
        let failed = &records[2];
        assert_eq!(failed["date"], "2024-01-02T12:00:00Z");
        // A pack read without an episode filter names no single episode.
        assert!(failed.get("episodeId").is_none());
        // The foreign download's import has no file left to report, and
        // without its run's folder only the file's path inside the download.
        assert_eq!(
            records[1]["data"],
            serde_json::json!({ "droppedPath": "dropped/art-foreign.mkv" })
        );

        // Every record has its own id, and a second read serves the same ids.
        let ids: Vec<i64> = records.iter().map(id).collect();
        let mut distinct = ids.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), ids.len());
        let again = fixture.history("/compat/sonarr/api/v3/history").await;
        assert_eq!(again["records"], page["records"]);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn history_filters_by_event_type_episode_download_and_movie() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let sonarr = |query: &str| format!("/compat/sonarr/api/v3/history?{query}");

        let imports = fixture.history(&sonarr("eventType=3")).await;
        assert_eq!(imports["totalRecords"], 2);
        assert_eq!(
            events(&imports),
            pairs(&[SERIES_HISTORY[1], SERIES_HISTORY[4]])
        );
        let grabs = fixture.history(&sonarr("eventType=1")).await;
        assert_eq!(
            events(&grabs),
            pairs(&[SERIES_HISTORY[0], SERIES_HISTORY[3], SERIES_HISTORY[5]])
        );
        let failures = fixture.history(&sonarr("eventType=4")).await;
        assert_eq!(events(&failures), pairs(&[SERIES_HISTORY[2]]));
        let both = fixture.history(&sonarr("eventType=1&eventType=4")).await;
        assert_eq!(both["totalRecords"], 4);
        let listed = fixture.history(&sonarr("eventType=1,4")).await;
        assert_eq!(listed["records"], both["records"]);
        // Types Scryer does not record read as an empty page.
        for unserved in ["eventType=2", "eventType=5&eventType=6"] {
            let empty = fixture.history(&sonarr(unserved)).await;
            assert_eq!(empty["totalRecords"], 0);
            assert_eq!(empty["records"], serde_json::json!([]));
        }

        // An episode finds its own grab, the pack that holds it (grab and
        // failure), and its import; each reports the episode asked for.
        let [e1, e2, e3] = fixture.episodes;
        let by_episode = fixture.history(&sonarr(&format!("episodeId={e1}"))).await;
        assert_eq!(
            events(&by_episode),
            pairs(&[
                SERIES_HISTORY[2],
                SERIES_HISTORY[3],
                SERIES_HISTORY[4],
                SERIES_HISTORY[5]
            ])
        );
        assert!(
            by_episode["records"]
                .as_array()
                .unwrap()
                .iter()
                .all(|record| record["episodeId"] == e1)
        );
        let pack = fixture
            .history(&sonarr(&format!("episodeId={e2}&eventType=1")))
            .await;
        assert_eq!(events(&pack), pairs(&[SERIES_HISTORY[3]]));
        assert_eq!(pack["records"][0]["episodeId"], e2);
        let newest_grab = fixture
            .history(&sonarr(&format!("episodeId={e1}&eventType=1&pageSize=1")))
            .await;
        assert_eq!(events(&newest_grab), pairs(&[SERIES_HISTORY[3]]));
        assert_eq!(newest_grab["totalRecords"], 2);
        let foreign = fixture.history(&sonarr(&format!("episodeId={e3}"))).await;
        assert_eq!(events(&foreign), pairs(&[SERIES_HISTORY[1]]));
        let unknown = fixture.history(&sonarr("episodeId=999999")).await;
        assert_eq!(unknown["totalRecords"], 0);

        // A download Scryer grabbed is found by its job id, grab and import;
        // the same record ids come back as in the unfiltered read.
        let all = fixture.history(&sonarr("")).await;
        let by_download = fixture.history(&sonarr("downloadId=sab-ep1")).await;
        assert_eq!(
            events(&by_download),
            pairs(&[SERIES_HISTORY[4], SERIES_HISTORY[5]])
        );
        assert_eq!(by_download["records"][0], all["records"][4]);
        assert_eq!(by_download["records"][1], all["records"][5]);
        let imported = fixture
            .history(&sonarr("downloadId=sab-ep1&eventType=3&pageSize=1000"))
            .await;
        assert_eq!(events(&imported), pairs(&[SERIES_HISTORY[4]]));
        let failed = fixture
            .history(&sonarr("downloadId=sab-pack&eventType=4&pageSize=1"))
            .await;
        assert_eq!(events(&failed), pairs(&[SERIES_HISTORY[2]]));
        // A download Scryer did not grab is not found by its job id.
        let foreign = fixture.history(&sonarr("downloadId=foreign-job")).await;
        assert_eq!(foreign["totalRecords"], 0);

        // Radarr: movieIds, and the movie id on each record.
        let radarr = fixture
            .history(&format!(
                "/compat/radarr/api/v3/history?movieIds={}",
                fixture.movie_arr_id
            ))
            .await;
        assert_eq!(
            events(&radarr),
            pairs(&[
                ("downloadFolderImported", "sab-movie"),
                ("grabbed", "sab-movie")
            ])
        );
        let records = radarr["records"].as_array().unwrap();
        assert!(
            records
                .iter()
                .all(|record| record["movieId"] == fixture.movie_arr_id)
        );
        assert!(
            records
                .iter()
                .all(|record| record.get("episodeId").is_none())
        );
        assert_eq!(records[0]["data"]["fileId"], fixture.movie_file.to_string());
        let unknown = fixture
            .history("/compat/radarr/api/v3/history?movieIds=999999")
            .await;
        assert_eq!(unknown["totalRecords"], 0);
        // movieIds is not a Sonarr filter, and episodeId is not a Radarr one.
        let ignored = fixture
            .history(&sonarr(&format!("movieIds={}", fixture.movie_arr_id)))
            .await;
        assert_eq!(ignored["records"], all["records"]);
        let radarr_all = fixture.history("/compat/radarr/api/v3/history").await;
        let radarr_ignored = fixture
            .history(&format!("/compat/radarr/api/v3/history?episodeId={e1}"))
            .await;
        assert_eq!(radarr_ignored["records"], radarr_all["records"]);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn history_pages_in_bounds_and_ignores_unknown_parameters() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let all = fixture.history("/compat/sonarr/api/v3/history").await;
        let second = fixture
            .history("/compat/sonarr/api/v3/history?page=2&pageSize=4")
            .await;
        assert_eq!(second["page"], 2);
        assert_eq!(second["pageSize"], 4);
        assert_eq!(second["totalRecords"], 6);
        assert_eq!(
            second["records"].as_array().unwrap().as_slice(),
            &all["records"].as_array().unwrap()[4..]
        );
        // Unfiltered reads are not counted: one past what has been reached
        // while more follow, exact on the last page, 0 past the end.
        let first = fixture
            .history("/compat/sonarr/api/v3/history?page=1&pageSize=4")
            .await;
        assert_eq!(first["totalRecords"], 5);
        let past_the_end = fixture
            .history("/compat/sonarr/api/v3/history?page=3&pageSize=4")
            .await;
        assert_eq!(past_the_end["totalRecords"], 0);
        assert_eq!(past_the_end["records"], serde_json::json!([]));
        let capped = fixture
            .history("/compat/sonarr/api/v3/history?pageSize=5000")
            .await;
        assert_eq!(capped["pageSize"], 1000);
        assert_eq!(capped["records"], all["records"]);
        let defaults = fixture
            .history("/compat/sonarr/api/v3/history?page=0&pageSize=0")
            .await;
        assert_eq!(defaults["page"], 1);
        assert_eq!(defaults["pageSize"], 10);

        let (status, _) = get(
            &fixture.router,
            &fixture.key,
            "/compat/sonarr/api/v3/history?pageSize=ten",
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let unknown = fixture
            .history(
                "/compat/sonarr/api/v3/history?sortKey=sourceTitle&sortDirection=ascending\
                 &seriesIds=1&includeSeries=true&mystery=1",
            )
            .await;
        assert_eq!(unknown["records"], all["records"]);
        assert_eq!(unknown["totalRecords"], 6);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn history_stays_inside_the_endpoint_library_and_flavor() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        // A library endpoint leaves out the other series library's grab.
        let scoped = fixture
            .history(&format!(
                "/compat/sonarr/library/{}/api/v3/history",
                fixture.shows.id
            ))
            .await;
        assert_eq!(scoped["totalRecords"], 5);
        assert_eq!(events(&scoped), pairs(&SERIES_HISTORY[1..]));
        let scoped_grabs = fixture
            .history(&format!(
                "/compat/sonarr/library/{}/api/v3/history?eventType=1",
                fixture.shows.id
            ))
            .await;
        assert_eq!(
            events(&scoped_grabs),
            pairs(&[SERIES_HISTORY[3], SERIES_HISTORY[5]])
        );
        // Radarr sees only the movie, Sonarr never sees it.
        let radarr = fixture.history("/compat/radarr/api/v3/history").await;
        assert_eq!(
            events(&radarr),
            pairs(&[
                ("downloadFolderImported", "sab-movie"),
                ("grabbed", "sab-movie")
            ])
        );
        let sonarr_movie = fixture
            .history("/compat/sonarr/api/v3/history?downloadId=sab-movie")
            .await;
        assert_eq!(sonarr_movie["totalRecords"], 0);
        // A series episode is not readable through Radarr either way.
        let radarr_series = fixture
            .history("/compat/radarr/api/v3/history?downloadId=sab-ep1")
            .await;
        assert_eq!(radarr_series["totalRecords"], 0);

        let (status, _) = get(
            &fixture.router,
            "not-a-key",
            "/compat/sonarr/api/v3/history",
        )
        .await;
        assert!(status.is_client_error(), "{status}");
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

/// How a client decides it has read every page.
#[derive(Clone, Copy, Debug)]
enum Stop {
    /// Until a page shorter than the page size.
    ShortPage,
    /// Until it has read `totalRecords` records.
    ReachedTotal,
}

/// Every record a client reads from `base` page by page.
async fn walk(fixture: &Fixture, base: &str, page_size: usize, stop: Stop) -> Vec<Value> {
    let separator = if base.contains('?') { '&' } else { '?' };
    let mut records = Vec::new();
    for page in 1..=20 {
        let body = fixture
            .history(&format!(
                "{base}{separator}page={page}&pageSize={page_size}"
            ))
            .await;
        let rows = body["records"].as_array().unwrap();
        records.extend(rows.iter().cloned());
        let done = match stop {
            Stop::ShortPage => rows.len() < page_size,
            Stop::ReachedTotal => records.len() as i64 >= body["totalRecords"].as_i64().unwrap(),
        };
        if done {
            return records;
        }
    }
    panic!("{base} with {page_size} per page did not end");
}

#[tokio::test]
async fn unfiltered_history_pages_through_every_record_once() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let library = format!("/compat/sonarr/library/{}/api/v3/history", fixture.shows.id);
        for base in [
            "/compat/sonarr/api/v3/history",
            "/compat/sonarr/api/v3/history?eventType=1,4",
            "/compat/radarr/api/v3/history",
            library.as_str(),
        ] {
            let all = fixture
                .history(&format!(
                    "{base}{}",
                    if base.contains('?') {
                        "&pageSize=1000"
                    } else {
                        "?pageSize=1000"
                    }
                ))
                .await;
            let all = all["records"].as_array().unwrap().clone();
            assert!(!all.is_empty(), "{base}");
            // A page size that divides the records and ones that do not.
            let mut sizes = vec![1, all.len(), all.len() + 1];
            if all.len() > 2 {
                sizes.push(all.len() / 2);
                sizes.push(all.len() - 1);
            }
            for size in sizes {
                for stop in [Stop::ShortPage, Stop::ReachedTotal] {
                    let read = walk(&fixture, base, size, stop).await;
                    assert_eq!(read, all, "{base} by {size} until {stop:?}");
                }
            }
        }

        // The library endpoint and the flavor still bound what is walked.
        let scoped = walk(&fixture, &library, 2, Stop::ReachedTotal).await;
        assert_eq!(
            events(&json!({ "records": scoped })),
            pairs(&SERIES_HISTORY[1..])
        );
        let movies = walk(
            &fixture,
            "/compat/radarr/api/v3/history",
            1,
            Stop::ShortPage,
        )
        .await;
        assert_eq!(
            events(&json!({ "records": movies })),
            pairs(&[
                ("downloadFolderImported", "sab-movie"),
                ("grabbed", "sab-movie")
            ])
        );

        // A filtered read keeps its exact count on every page.
        for page in 1..=3 {
            let body = fixture
                .history(&format!(
                    "/compat/sonarr/api/v3/history?downloadId=sab-ep1&page={page}&pageSize=1"
                ))
                .await;
            assert_eq!(body["totalRecords"], 2, "page {page}");
        }
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn a_grab_with_its_episode_on_it_and_in_a_link_is_read_once() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let uri = format!(
            "/compat/sonarr/api/v3/history?episodeId={}",
            fixture.episodes[0]
        );
        let before = fixture.history(&uri).await;
        exec(
            &fixture.context,
            "INSERT INTO download_submission_episode_links (download_id, episode_id)
             SELECT id, episode_id FROM download_submissions WHERE id = 'dl-ep1'",
        )
        .await;
        let after = fixture.history(&uri).await;
        assert_eq!(after["totalRecords"], 4);
        assert_eq!(after["records"], before["records"]);
    })
    .await
    .expect("bounded");
}
