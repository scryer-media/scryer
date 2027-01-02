use std::collections::HashSet;
use std::time::Duration;

use axum::{Router, body::Body, body::to_bytes, http::Request};
use scryer_application::{
    InsertMediaFileInput, MediaFileRepository, MediaFileRole, TitleRepository,
};
use scryer_domain::{Library, MediaFacet, Title, User};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::middleware::{
    AuthState, AuthlessWebClientProofState, WebSocketOriginPolicy,
    integration_test_common::TestContext,
};
use crate::rate_limit::ScryerRateLimiter;
use axum::http::StatusCode;

const BOUND: Duration = Duration::from_secs(120);

pub(crate) fn test_router(context: &TestContext) -> Router {
    super::super::router(AuthState {
        app: context.app.clone(),
        schema: context.schema.clone(),
        auth_runtime: context.auth_runtime.clone(),
        rate_limiter: ScryerRateLimiter::from_env(Default::default()),
        ws_origin_policy: WebSocketOriginPolicy::default(),
        list_account_origin_policy: Default::default(),
        authless_web_client_proof: AuthlessWebClientProofState::new(),
    })
}

/// A key holding everything its owner holds, so it acts as its owner does.
pub(crate) async fn api_key(context: &TestContext, admin: &User) -> String {
    let owner = context
        .app
        .attach_user_authorization(admin.clone())
        .await
        .unwrap();
    context
        .app
        .create_api_key(
            &owner,
            scryer_application::CreateApiKey::with_everything_held(
                "Repair fixture",
                scryer_application::ApiKeyExpiryPreset::Never,
                &owner,
            ),
        )
        .await
        .unwrap()
        .raw_key
}

pub(crate) async fn get(router: &Router, key: &str, uri: &str) -> (StatusCode, Value) {
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .header("X-Api-Key", key)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 4_000_000).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

pub(crate) async fn library(
    context: &TestContext,
    admin: &User,
    facet: MediaFacet,
    root: &str,
) -> Library {
    context
        .app
        .create_library(
            admin,
            facet.clone(),
            format!("{facet:?} {root}"),
            vec![scryer_application::LibraryRootDraft {
                id: None,
                path: root.into(),
                is_default: true,
            }],
            None,
        )
        .await
        .unwrap()
}

pub(crate) async fn title(
    context: &TestContext,
    admin: &User,
    library: &Library,
    facet: MediaFacet,
    name: &str,
) -> Title {
    let mut title = context
        .app
        .add_title_with_outcome_in_library(
            admin,
            scryer_domain::NewTitle {
                name: name.into(),
                facet,
                monitored: true,
                year: Some(2024),
                ..Default::default()
            },
            library.id.clone(),
        )
        .await
        .unwrap()
        .title;
    // A title gets its folder when it is first placed on disk; place it by hand.
    let folder = format!("{}/{name} (2024)", library.roots[0].path);
    context
        .titles
        .set_folder_path(&title.id, &folder)
        .await
        .unwrap();
    title.folder_path = Some(folder);
    title
}

fn folder(title: &Title) -> String {
    title
        .folder_path
        .clone()
        .expect("a title added to a library has a folder")
}

pub(crate) async fn file(
    context: &TestContext,
    title: &Title,
    name: &str,
    size: i64,
    role: MediaFileRole,
) -> String {
    context
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: format!("{}/{name}", folder(title)),
            size_bytes: size,
            role,
            ..Default::default()
        })
        .await
        .unwrap()
}

pub(crate) async fn episode(
    context: &TestContext,
    admin: &User,
    series: &Title,
    season: &str,
    number: &str,
) -> String {
    context
        .app
        .create_episode(
            admin,
            series.id.clone(),
            None,
            "standard".into(),
            Some(number.into()),
            Some(season.into()),
            Some(format!("S{season:0>2}E{number:0>2}")),
            Some("Fixture episode".into()),
            Some("2024-01-01".into()),
            Some(1440),
            false,
            false,
        )
        .await
        .unwrap()
        .id
}

pub(crate) fn id(value: &Value) -> i64 {
    value["id"].as_i64().expect("an integer id")
}

#[tokio::test]
async fn arr_compat_repair_reads_titles_files_and_episodes_by_stable_ids() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let movies = library(&context, &admin, MediaFacet::Movie, "/fixture/movies").await;
        let shows = library(&context, &admin, MediaFacet::Series, "/fixture/series").await;
        let movie = title(&context, &admin, &movies, MediaFacet::Movie, "Quiet Harbour").await;
        title(&context, &admin, &movies, MediaFacet::Movie, "Empty Shelf").await;
        let series = title(&context, &admin, &shows, MediaFacet::Series, "Paper Lantern").await;
        file(&context, &movie, "Quiet Harbour (2024) sample.mkv", 50, MediaFileRole::Additional).await;
        file(&context, &movie, "Quiet Harbour (2024).mkv", 4_000, MediaFileRole::Primary).await;
        let pilot = episode(&context, &admin, &series, "1", "1").await;
        episode(&context, &admin, &series, "1", "2").await;
        episode(&context, &admin, &series, "2", "1").await;
        let pilot_file = file(&context, &series, "Season 01/Paper Lantern S01E01.mkv", 900, MediaFileRole::Primary).await;
        context
            .link_primary_file_to_episode(&series.id, &pilot_file, &pilot)
            .await
            .unwrap();
        let router = test_router(&context);

        // Movies: list, single, files.
        let (status, list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
        assert_eq!(status, StatusCode::OK);
        let rows = list.as_array().unwrap();
        assert_eq!(rows.len(), 2);
        let harbour = rows.iter().find(|row| row["title"] == "Quiet Harbour").unwrap();
        let shelf = rows.iter().find(|row| row["title"] == "Empty Shelf").unwrap();
        assert_eq!(harbour["path"], folder(&movie));
        assert_eq!(harbour["hasFile"], true);
        assert_eq!(shelf["hasFile"], false);
        assert_eq!(shelf["movieFileId"], 0);
        assert!(shelf.get("movieFile").is_none_or(Value::is_null));
        let movie_file = &harbour["movieFile"];
        assert_eq!(movie_file["id"], harbour["movieFileId"]);
        assert_eq!(movie_file["movieId"], harbour["id"]);
        assert_eq!(movie_file["relativePath"], "Quiet Harbour (2024).mkv");
        assert_eq!(movie_file["path"], format!("{}/Quiet Harbour (2024).mkv", folder(&movie)));
        assert_eq!(movie_file["size"], 4_000);

        let (status, single) = get(&router, &key, &format!("/compat/radarr/api/v3/movie/{}", id(harbour))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(&single, harbour);

        let (status, files) = get(&router, &key, &format!("/compat/radarr/api/v3/moviefile?movieId={}", id(harbour))).await;
        assert_eq!(status, StatusCode::OK);
        let movie_files = files.as_array().unwrap().clone();
        assert_eq!(movie_files.len(), 2);
        assert!(movie_files.iter().all(|row| row["movieId"] == harbour["id"]));
        let (status, by_id) = get(&router, &key, &format!("/compat/radarr/api/v3/moviefile/{}", id(movie_file))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(&by_id, movie_file);

        // Series: list, single, files, episodes.
        let (status, list) = get(&router, &key, "/compat/sonarr/api/v3/series").await;
        assert_eq!(status, StatusCode::OK);
        let lantern = list.as_array().unwrap().iter().find(|row| row["title"] == "Paper Lantern").unwrap().clone();
        assert_eq!(lantern["path"], folder(&series));
        let series_id = id(&lantern);
        let (status, single) = get(&router, &key, &format!("/compat/sonarr/api/v3/series/{series_id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(single, lantern);

        let (status, files) = get(&router, &key, &format!("/compat/sonarr/api/v3/episodefile?seriesId={series_id}")).await;
        assert_eq!(status, StatusCode::OK);
        let episode_file = files.as_array().unwrap().first().unwrap().clone();
        assert_eq!(files.as_array().unwrap().len(), 1);
        assert_eq!(episode_file["seriesId"], series_id);
        assert_eq!(episode_file["seasonNumber"], 1);
        assert_eq!(episode_file["relativePath"], "Season 01/Paper Lantern S01E01.mkv");
        assert_eq!(episode_file["size"], 900);
        let file_id = id(&episode_file);
        let (status, by_id) = get(&router, &key, &format!("/compat/sonarr/api/v3/episodefile/{file_id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(by_id, episode_file);

        let (status, episodes) = get(&router, &key, &format!("/compat/sonarr/api/v3/episode?seriesId={series_id}")).await;
        assert_eq!(status, StatusCode::OK);
        let episodes = episodes.as_array().unwrap().clone();
        let numbers: Vec<(i64, i64)> = episodes
            .iter()
            .map(|row| (row["seasonNumber"].as_i64().unwrap(), row["episodeNumber"].as_i64().unwrap()))
            .collect();
        assert_eq!(numbers, [(1, 1), (1, 2), (2, 1)]);
        assert_eq!(
            episodes[0],
            json!({
                "id": episodes[0]["id"], "seriesId": series_id, "seasonNumber": 1, "episodeNumber": 1,
                "episodeFileId": file_id, "hasFile": true, "monitored": episodes[0]["monitored"],
            })
        );
        assert!(episodes[0]["monitored"].is_boolean());
        assert_eq!(episodes[1]["hasFile"], false);
        assert_eq!(episodes[1]["episodeFileId"], 0);
        let (_, season_two) = get(&router, &key, &format!("/compat/sonarr/api/v3/episode?seriesId={series_id}&seasonNumber=2")).await;
        assert_eq!(season_two.as_array().unwrap().len(), 1);
        for uri in [
            format!("/compat/sonarr/api/v3/episode?seriesId={series_id}&episodeFileId={file_id}"),
            format!("/compat/sonarr/api/v3/episode?episodeFileId={file_id}"),
        ] {
            let (status, linked) = get(&router, &key, &uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            assert_eq!(linked, json!([episodes[0]]), "{uri}");
        }

        // Root folders, under each flavor's facets only (the context also
        // carries default libraries).
        let root = |roots: &Value, path: &str| {
            roots
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["path"] == path)
                .cloned()
                .unwrap_or_else(|| panic!("{path} listed in {roots}"))
        };
        let (status, roots) = get(&router, &key, "/compat/radarr/api/v3/rootfolder").await;
        assert_eq!(status, StatusCode::OK);
        let movie_root = root(&roots, "/fixture/movies");
        assert!(roots.to_string().find("/fixture/series").is_none());
        assert_eq!(movie_root.as_object().unwrap().len(), 2, "{movie_root}");
        let (_, series_roots) = get(&router, &key, "/compat/sonarr/api/v3/rootfolder").await;
        let series_root = root(&series_roots, "/fixture/series");
        assert!(series_roots.to_string().find("/fixture/movies").is_none());

        // Every id is distinct across kinds, and a second read returns the same ids.
        let all = [
            id(harbour), id(shelf), id(movie_file), id(&movie_files[0]), id(&movie_files[1]), series_id, file_id,
            id(&episodes[0]), id(&episodes[1]), id(&episodes[2]), id(&movie_root), id(&series_root),
        ];
        assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len() - 1, "the primary movie file appears twice");
        let (_, again) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
        assert_eq!(again, list_of(&[harbour.clone(), shelf.clone()], &again));
        let (_, episodes_again) = get(&router, &key, &format!("/compat/sonarr/api/v3/episode?seriesId={series_id}")).await;
        assert_eq!(episodes_again, json!(episodes));

        // An id of another kind, an unknown id or a malformed one is a 404;
        // a missing filter is a 400. Both carry an Arr error body.
        for uri in [
            format!("/compat/radarr/api/v3/movie/{series_id}"),
            format!("/compat/sonarr/api/v3/series/{}", id(harbour)),
            format!("/compat/radarr/api/v3/moviefile/{file_id}"),
            format!("/compat/sonarr/api/v3/episodefile/{}", id(movie_file)),
            format!("/compat/sonarr/api/v3/episodefile/{}", id(&episodes[0])),
            "/compat/radarr/api/v3/movie/999999".into(),
            "/compat/radarr/api/v3/movie/quiet".into(),
            "/compat/radarr/api/v3/moviefile?movieId=999999".into(),
            "/compat/sonarr/api/v3/episode?episodeFileId=999999".into(),
        ] {
            let (status, body) = get(&router, &key, &uri).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
            assert!(body["message"].is_string(), "{uri}");
        }
        for uri in [
            "/compat/radarr/api/v3/moviefile",
            "/compat/sonarr/api/v3/episodefile",
            "/compat/sonarr/api/v3/episode",
            "/compat/sonarr/api/v3/episode?seriesId=lantern",
        ] {
            let (status, body) = get(&router, &key, uri).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
            assert!(body["message"].is_string(), "{uri}");
        }
    })
    .await
    .expect("bounded repair fixture");
}

/// The rows of `expected` in the order `actual` lists them.
fn list_of(expected: &[Value], actual: &Value) -> Value {
    Value::Array(
        actual
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                expected
                    .iter()
                    .find(|candidate| candidate["id"] == row["id"])
                    .cloned()
                    .unwrap_or(Value::Null)
            })
            .collect(),
    )
}

#[tokio::test]
async fn arr_compat_repair_scoped_endpoints_hide_other_libraries() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let near = library(&context, &admin, MediaFacet::Movie, "/fixture/near").await;
        let far = library(&context, &admin, MediaFacet::Movie, "/fixture/far").await;
        let inside = title(&context, &admin, &near, MediaFacet::Movie, "Quiet Harbour").await;
        let outside = title(&context, &admin, &far, MediaFacet::Movie, "Paper Lantern").await;
        file(
            &context,
            &inside,
            "Quiet Harbour (2024).mkv",
            10,
            MediaFileRole::Primary,
        )
        .await;
        file(
            &context,
            &outside,
            "Paper Lantern (2024).mkv",
            20,
            MediaFileRole::Primary,
        )
        .await;
        let router = test_router(&context);

        // The unscoped endpoint hands out ids for both libraries.
        let (_, list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
        let row = |name: &str| {
            list.as_array()
                .unwrap()
                .iter()
                .find(|row| row["title"] == name)
                .unwrap()
                .clone()
        };
        let (inside_row, outside_row) = (row("Quiet Harbour"), row("Paper Lantern"));

        let scoped = format!("/compat/radarr/library/{}/api/v3", near.id);
        let (status, list) = get(&router, &key, &format!("{scoped}/movie")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(list, json!([inside_row]));
        let (_, roots) = get(&router, &key, &format!("{scoped}/rootfolder")).await;
        assert_eq!(roots.as_array().unwrap().len(), 1);
        assert_eq!(roots[0]["path"], "/fixture/near");
        for (path, inside_status) in [
            (format!("movie/{}", id(&inside_row)), StatusCode::OK),
            (
                format!("moviefile?movieId={}", id(&inside_row)),
                StatusCode::OK,
            ),
            (
                format!("moviefile/{}", inside_row["movieFileId"]),
                StatusCode::OK,
            ),
        ] {
            assert_eq!(
                get(&router, &key, &format!("{scoped}/{path}")).await.0,
                inside_status,
                "{path}"
            );
        }
        for path in [
            format!("movie/{}", id(&outside_row)),
            format!("moviefile?movieId={}", id(&outside_row)),
            format!("moviefile/{}", outside_row["movieFileId"]),
        ] {
            let (status, body) = get(&router, &key, &format!("{scoped}/{path}")).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
            assert!(body["message"].is_string());
        }
    })
    .await
    .expect("bounded scope fixture");
}

#[tokio::test]
async fn arr_compat_repair_ids_survive_a_restart() {
    tokio::time::timeout(BOUND, async {
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("scryer.db");
        let database = database.to_str().unwrap();
        let before = {
            let context = TestContext::new_with_database_path(database).await;
            let admin = context.app.find_or_create_default_user().await.unwrap();
            let key = api_key(&context, &admin).await;
            let movies = library(&context, &admin, MediaFacet::Movie, "/fixture/movies").await;
            let movie = title(
                &context,
                &admin,
                &movies,
                MediaFacet::Movie,
                "Quiet Harbour",
            )
            .await;
            title(
                &context,
                &admin,
                &movies,
                MediaFacet::Movie,
                "Paper Lantern",
            )
            .await;
            file(
                &context,
                &movie,
                "Quiet Harbour (2024).mkv",
                10,
                MediaFileRole::Primary,
            )
            .await;
            let router = test_router(&context);
            let (status, list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
            assert_eq!(status, StatusCode::OK);
            list
        };
        let context = TestContext::new_with_database_path(database).await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let (status, after) =
            get(&test_router(&context), &key, "/compat/radarr/api/v3/movie").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(after.as_array().unwrap().len(), 2);
        assert_eq!(after, list_of(before.as_array().unwrap(), &after));
    })
    .await
    .expect("bounded restart fixture");
}

pub(crate) async fn post(
    router: &Router,
    key: &str,
    uri: &str,
    body: Value,
) -> (StatusCode, Value) {
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header("X-Api-Key", key)
                .header("Content-Type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 4_000_000).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

/// How many acquisition search runs are recorded so far.
async fn search_runs(context: &TestContext) -> usize {
    let admin = context.app.find_or_create_default_user().await.unwrap();
    context
        .app
        .list_job_runs(
            &admin,
            scryer_application::JobKey::AcquisitionSearch,
            10_000,
        )
        .await
        .unwrap()
        .len()
}

#[tokio::test]
async fn arr_compat_commands_start_one_search_per_named_item() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let movies = library(&context, &admin, MediaFacet::Movie, "/fixture/movies").await;
        let shows = library(&context, &admin, MediaFacet::Series, "/fixture/series").await;
        title(&context, &admin, &movies, MediaFacet::Movie, "Quiet Harbour").await;
        let series = title(&context, &admin, &shows, MediaFacet::Series, "Paper Lantern").await;
        episode(&context, &admin, &series, "1", "1").await;
        episode(&context, &admin, &series, "1", "2").await;
        let router = test_router(&context);
        let (_, movie_list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
        let movie_id = id(&movie_list[0]);
        let (_, series_list) = get(&router, &key, "/compat/sonarr/api/v3/series").await;
        let series_id = id(series_list
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["title"] == "Paper Lantern")
            .unwrap());
        let (_, episodes) =
            get(&router, &key, &format!("/compat/sonarr/api/v3/episode?seriesId={series_id}")).await;
        let episode_ids: Vec<i64> = episodes.as_array().unwrap().iter().map(id).collect();
        assert_eq!(episode_ids.len(), 2);

        // One movie search.
        let start = search_runs(&context).await;
        let (status, command) = post(
            &router,
            &key,
            "/compat/radarr/api/v3/command",
            json!({ "name": "MoviesSearch", "movieIds": [movie_id] }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{command}");
        assert_eq!(command["name"], "MoviesSearch");
        assert_eq!(command["commandName"], "Movies Search");
        assert_eq!(command["body"]["movieIds"], json!([movie_id]));
        assert_eq!(command["trigger"], "manual");
        assert!(["queued", "started", "completed", "failed"]
            .contains(&command["status"].as_str().unwrap()));
        assert!(chrono::DateTime::parse_from_rfc3339(command["queued"].as_str().unwrap()).is_ok());
        let (status, read) = get(
            &router,
            &key,
            &format!("/compat/radarr/api/v3/command/{}", id(&command)),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(read["id"], command["id"]);
        // Read back from the run it started: the run searched this movie.
        assert_eq!(read["body"]["movieIds"], json!([movie_id]));

        // Two episodes, one command, one search each; a repeat names the same
        // id once.
        let (status, command) = post(
            &router,
            &key,
            "/compat/sonarr/api/v3/command",
            json!({ "name": "episodeSearch", "episodeIds": [episode_ids[0], episode_ids[1], episode_ids[0]] }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{command}");
        assert_eq!(command["name"], "EpisodeSearch");
        assert_eq!(command["body"]["episodeIds"], json!(episode_ids));
        let (status, read) = get(
            &router,
            &key,
            &format!("/compat/sonarr/api/v3/command/{}", id(&command)),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let mut searched: Vec<i64> = read["body"]["episodeIds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_i64().unwrap())
            .collect();
        searched.sort_unstable();
        let mut expected = episode_ids.clone();
        expected.sort_unstable();
        assert_eq!(searched, expected);
        assert_eq!(search_runs(&context).await, start + 3, "one search per item");

        // An unknown command id is a 404; the active list is an array.
        let (status, _) = get(&router, &key, "/compat/sonarr/api/v3/command/999999").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, list) = get(&router, &key, "/compat/sonarr/api/v3/command").await;
        assert_eq!(status, StatusCode::OK);
        assert!(list.is_array());

        // Unknown, other-flavor and refused names are a coded 400; nothing starts.
        let before = search_runs(&context).await;
        for (flavor, name) in [
            ("sonarr", "RefreshMonitoredDownloads"),
            ("sonarr", "RescanSeries"),
            ("radarr", "RescanMovie"),
            ("sonarr", "MoviesSearch"),
            ("radarr", "EpisodeSearch"),
            ("radarr", "Melt"),
        ] {
            let (status, body) = post(
                &router,
                &key,
                &format!("/compat/{flavor}/api/v3/command"),
                json!({ "name": name, "movieIds": [movie_id], "episodeIds": [episode_ids[0]] }),
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{flavor} {name}");
            assert_eq!(body[0]["errorCode"], "ARR_COMPAT_COMMAND_UNSUPPORTED", "{body}");
        }
        for (ids, code) in [
            (json!([]), "ARR_COMPAT_COMMAND_IDS_REQUIRED"),
            (json!((1..=1_001).collect::<Vec<i64>>()), "ARR_COMPAT_COMMAND_TOO_MANY_IDS"),
        ] {
            let (status, body) = post(
                &router,
                &key,
                "/compat/radarr/api/v3/command",
                json!({ "name": "MoviesSearch", "movieIds": ids }),
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body[0]["errorCode"], code, "{body}");
        }
        // An id of another kind, or one unknown, starts nothing and is a 404.
        for (flavor, body) in [
            ("radarr", json!({ "name": "MoviesSearch", "movieIds": [movie_id, series_id] })),
            ("sonarr", json!({ "name": "EpisodeSearch", "episodeIds": [episode_ids[0], 999_999] })),
        ] {
            let (status, _) =
                post(&router, &key, &format!("/compat/{flavor}/api/v3/command"), body).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{flavor}");
        }
        assert_eq!(search_runs(&context).await, before);
    })
    .await
    .expect("bounded command fixture");
}

#[tokio::test]
async fn arr_compat_commands_respect_scope_permission_and_disabled_facets() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let near = library(&context, &admin, MediaFacet::Movie, "/fixture/near").await;
        let far = library(&context, &admin, MediaFacet::Movie, "/fixture/far").await;
        let inside = title(&context, &admin, &near, MediaFacet::Movie, "Quiet Harbour").await;
        title(&context, &admin, &far, MediaFacet::Movie, "Paper Lantern").await;
        let router = test_router(&context);
        let (_, list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
        let movie = |name: &str| {
            id(list
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["title"] == name)
                .unwrap())
        };
        let (inside_id, outside_id) = (movie("Quiet Harbour"), movie("Paper Lantern"));

        // A library-scoped endpoint does not reach another library's titles.
        let before = search_runs(&context).await;
        let (status, _) = post(
            &router,
            &key,
            &format!("/compat/radarr/library/{}/api/v3/command", near.id),
            json!({ "name": "MoviesSearch", "movieIds": [inside_id, outside_id] }),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(search_runs(&context).await, before);

        // Viewing a library is not enough to search it.
        let scope = scryer_application::arr_compat::ArrCompatScope {
            library_ids: HashSet::from([near.id.clone()]),
            facets: vec![MediaFacet::Movie],
        };
        let mut viewer = admin.clone();
        viewer.authorization = scryer_domain::UserAuthorization {
            loaded: true,
            ..Default::default()
        };
        viewer.authorization.libraries.insert(
            near.id.clone(),
            scryer_domain::LibraryPermissionMask::from_permissions([
                scryer_domain::LibraryPermission::View,
            ]),
        );
        let refused = context
            .app
            .arr_compat_start_command(
                &viewer,
                scryer_application::arr_compat::ArrCommandName::MoviesSearch,
                &[inside_id],
                &scope,
            )
            .await
            .unwrap_err();
        assert_eq!(
            scryer_application::AuthorizationReason::of(&refused),
            Some(scryer_application::AuthorizationReason::LibraryAccessDenied)
        );
        let response = super::arr_error(refused);
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert_eq!(search_runs(&context).await, before);

        // A facet turned off for the instance refuses the search with its code.
        crate::settings_bootstrap::seed_service_setting_definitions(context.settings_store.clone())
            .await
            .unwrap();
        context
            .settings_store
            .upsert_setting_value(
                "system",
                "ui.disabled_facets",
                None,
                r#"["movie"]"#.to_string(),
                "integration_test",
                None,
            )
            .await
            .unwrap();
        let (status, body) = post(
            &router,
            &key,
            "/compat/radarr/api/v3/command",
            json!({ "name": "MoviesSearch", "movieIds": [inside_id] }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body[0]["errorCode"], "SETTINGS_FACET_DISABLED", "{body}");
        assert_eq!(search_runs(&context).await, before);
        let _ = inside;
    })
    .await
    .expect("bounded command scope fixture");
}

#[tokio::test]
async fn arr_compat_command_reads_back_after_a_restart() {
    tokio::time::timeout(BOUND, async {
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("scryer.db");
        let database = database.to_str().unwrap();
        let (command, movie_id) = {
            let context = TestContext::new_with_database_path(database).await;
            let admin = context.app.find_or_create_default_user().await.unwrap();
            let key = api_key(&context, &admin).await;
            let movies = library(&context, &admin, MediaFacet::Movie, "/fixture/movies").await;
            title(
                &context,
                &admin,
                &movies,
                MediaFacet::Movie,
                "Quiet Harbour",
            )
            .await;
            let router = test_router(&context);
            let (_, list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
            let movie_id = id(&list[0]);
            let (status, command) = post(
                &router,
                &key,
                "/compat/radarr/api/v3/command",
                json!({ "name": "MoviesSearch", "movieIds": [movie_id] }),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{command}");
            (command, movie_id)
        };
        let context = TestContext::new_with_database_path(database).await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let (status, read) = get(
            &test_router(&context),
            &key,
            &format!("/compat/radarr/api/v3/command/{}", id(&command)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{read}");
        assert_eq!(read["id"], command["id"]);
        assert_eq!(read["name"], "MoviesSearch");
        assert_eq!(read["body"]["movieIds"], json!([movie_id]));
    })
    .await
    .expect("bounded command restart fixture");
}

/// A command belongs to the user who posted it, whoever's searches it reports.
#[tokio::test]
async fn arr_compat_command_is_read_only_by_its_poster() {
    use scryer_application::arr_compat::ArrCompatRepository;
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let admin_key = api_key(&context, &admin).await;
        let movies = library(&context, &admin, MediaFacet::Movie, "/fixture/movies").await;
        title(
            &context,
            &admin,
            &movies,
            MediaFacet::Movie,
            "Quiet Harbour",
        )
        .await;
        let poster = context
            .app
            .create_user(
                &admin,
                "repair-fixture-second".into(),
                "repair-fixture-second-password".into(),
                scryer_domain::AppPermissionMask::NONE,
                vec![scryer_domain::LibraryGrant {
                    user_id: String::new(),
                    library_id: movies.id.clone(),
                    permissions: scryer_domain::LibraryPermissionMask::from_permissions([
                        scryer_domain::LibraryPermission::View,
                        scryer_domain::LibraryPermission::ManageTitles,
                    ]),
                }],
            )
            .await
            .unwrap();
        let poster_key = api_key(&context, &poster).await;
        let router = test_router(&context);
        let (_, list) = get(&router, &admin_key, "/compat/radarr/api/v3/movie").await;
        let movie_id = id(&list[0]);
        let search = json!({ "name": "MoviesSearch", "movieIds": [movie_id] });
        let command_uri =
            |command: &Value| format!("/compat/radarr/api/v3/command/{}", id(command));

        // Both users search the same movie; each gets a command of their own,
        // and only its poster can read it.
        let (status, first) = post(
            &router,
            &admin_key,
            "/compat/radarr/api/v3/command",
            search.clone(),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{first}");
        let (status, second) = post(
            &router,
            &poster_key,
            "/compat/radarr/api/v3/command",
            search.clone(),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{second}");
        assert_ne!(first["id"], second["id"]);
        let (status, read) = get(&router, &poster_key, &command_uri(&second)).await;
        assert_eq!(status, StatusCode::OK, "{read}");
        assert_eq!(read["body"]["movieIds"], json!([movie_id]));
        assert_eq!(
            get(&router, &admin_key, &command_uri(&second)).await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            get(&router, &poster_key, &command_uri(&first)).await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            get(&router, &admin_key, &command_uri(&first)).await.0,
            StatusCode::OK
        );

        // While the first user's search is active, the second user's command
        // for the same movie reports that search. Stored as such a POST stores
        // it, the command is the second user's to read, not the first's.
        let store = scryer_infrastructure_library::media::arr_compat_store::ArrCompatStore::new(
            context.db.datastore(),
        );
        let first_runs = store.command(id(&first)).await.unwrap().unwrap().run_ids;
        let shared = store.create_command(&poster.id, &first_runs).await.unwrap();
        let shared_uri = format!("/compat/radarr/api/v3/command/{shared}");
        let (status, read) = get(&router, &poster_key, &shared_uri).await;
        assert_eq!(status, StatusCode::OK, "{read}");
        assert_eq!(read["body"]["movieIds"], json!([movie_id]));
        assert_eq!(
            get(&router, &admin_key, &shared_uri).await.0,
            StatusCode::NOT_FOUND
        );
    })
    .await
    .expect("bounded command owner fixture");
}

/// A command is read only through an endpoint whose scope holds what it
/// searches: its library, a library the caller may still read, its flavor.
#[tokio::test]
async fn arr_compat_command_reads_keep_the_endpoint_scope() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let near = library(&context, &admin, MediaFacet::Movie, "/fixture/near").await;
        let far = library(&context, &admin, MediaFacet::Movie, "/fixture/far").await;
        title(&context, &admin, &near, MediaFacet::Movie, "Quiet Harbour").await;
        let router = test_router(&context);
        let near_base = format!("/compat/radarr/library/{}/api/v3/command", near.id);
        let far_base = format!("/compat/radarr/library/{}/api/v3/command", far.id);
        let (_, list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
        let movie_id = id(&list[0]);
        let (status, command) = post(
            &router,
            &key,
            &near_base,
            json!({ "name": "MoviesSearch", "movieIds": [movie_id] }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{command}");
        let command_id = id(&command);

        // Allowed: its own library's endpoint and the unscoped one.
        for uri in [
            format!("{near_base}/{command_id}"),
            format!("/compat/radarr/api/v3/command/{command_id}"),
        ] {
            let (status, read) = get(&router, &key, &uri).await;
            assert_eq!(status, StatusCode::OK, "{uri} {read}");
            assert_eq!(read["id"], command["id"]);
        }
        // Wrong object: another library's endpoint and the other flavor.
        for uri in [
            format!("{far_base}/{command_id}"),
            format!("/compat/sonarr/api/v3/command/{command_id}"),
        ] {
            assert_eq!(
                get(&router, &key, &uri).await.0,
                StatusCode::NOT_FOUND,
                "{uri}"
            );
        }
        for uri in [
            far_base.clone(),
            "/compat/sonarr/api/v3/command".to_string(),
        ] {
            let (status, listed) = get(&router, &key, &uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            assert!(
                !listed
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row["id"] == command["id"]),
                "{uri} {listed}"
            );
        }
        // Denied: a caller who may no longer read the library reads nothing.
        let revoked = scryer_application::arr_compat::ArrCompatScope {
            library_ids: HashSet::from([far.id.clone()]),
            facets: vec![MediaFacet::Movie],
        };
        assert!(
            context
                .app
                .arr_compat_command(&admin, command_id, &revoked)
                .await
                .unwrap()
                .is_none()
        );
    })
    .await
    .expect("bounded command scope read fixture");
}

/// A started command's `Location` names it under the path it was posted to:
/// the base path, the flavor's mount and the library scope are kept, and the
/// client can read the command there.
#[tokio::test]
async fn arr_compat_command_location_keeps_the_posted_path() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let near = library(&context, &admin, MediaFacet::Movie, "/fixture/near").await;
        title(&context, &admin, &near, MediaFacet::Movie, "Quiet Harbour").await;
        let router = crate::base_path::mount_router(
            test_router(&context),
            &crate::base_path::BasePath::from_raw(Some("/synthetic-base")),
        );
        let (_, list) = get(&router, &key, "/synthetic-base/compat/radarr/api/v3/movie").await;
        let movie_id = id(&list[0]);
        let posted = format!(
            "/synthetic-base/compat/radarr/library/{}/api/v3/command",
            near.id
        );
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(&posted)
                    .header("X-Api-Key", &key)
                    .header("Content-Type", "application/json")
                    .body(Body::from(
                        json!({ "name": "MoviesSearch", "movieIds": [movie_id] }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let location = response
            .headers()
            .get(axum::http::header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string)
            .expect("a Location header");
        let body = to_bytes(response.into_body(), 4_000_000).await.unwrap();
        let command: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(location, format!("{posted}/{}", id(&command)));
        let (status, read) = get(&router, &key, &location).await;
        assert_eq!(status, StatusCode::OK, "{location} {read}");
        assert_eq!(read["id"], command["id"]);
    })
    .await
    .expect("bounded command location fixture");
}

#[tokio::test]
async fn arr_compat_episode_reads_by_id_and_camel_case_paths() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let near = library(&context, &admin, MediaFacet::Series, "/fixture/near").await;
        let far = library(&context, &admin, MediaFacet::Series, "/fixture/far").await;
        let inside = title(&context, &admin, &near, MediaFacet::Series, "Paper Lantern").await;
        let outside = title(&context, &admin, &far, MediaFacet::Series, "Quiet Harbour").await;
        let pilot = episode(&context, &admin, &inside, "1", "1").await;
        episode(&context, &admin, &inside, "1", "2").await;
        episode(&context, &admin, &outside, "1", "1").await;
        let pilot_file = file(
            &context,
            &inside,
            "Season 01/Paper Lantern S01E01.mkv",
            900,
            MediaFileRole::Primary,
        )
        .await;
        context
            .link_primary_file_to_episode(&inside.id, &pilot_file, &pilot)
            .await
            .unwrap();
        let router = test_router(&context);
        let (_, series) = get(&router, &key, "/compat/sonarr/api/v3/series").await;
        let series_id = |name: &str| {
            id(series
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["title"] == name)
                .unwrap())
        };
        let (_, inside_episodes) = get(
            &router,
            &key,
            &format!(
                "/compat/sonarr/api/v3/episode?seriesId={}",
                series_id("Paper Lantern")
            ),
        )
        .await;
        let (_, outside_episodes) = get(
            &router,
            &key,
            &format!(
                "/compat/sonarr/api/v3/episode?seriesId={}",
                series_id("Quiet Harbour")
            ),
        )
        .await;
        let first = inside_episodes[0].clone();
        let second = inside_episodes[1].clone();
        let other = outside_episodes[0].clone();

        let (status, single) = get(
            &router,
            &key,
            &format!("/compat/sonarr/api/v3/episode/{}", id(&first)),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(single, first);
        assert_eq!(single["hasFile"], true);

        // Repeated and comma-separated ids, in the order asked; unknown ids
        // and ids of other kinds are left out.
        let uri = format!(
            "/compat/sonarr/api/v3/episode?episodeIds={}&episodeIds={},999999,{}",
            id(&second),
            id(&first),
            series_id("Paper Lantern"),
        );
        let (status, listed) = get(&router, &key, &uri).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(listed, json!([second, first]));

        // Library scope: the other library's episode is left out of the list
        // and a 404 on its own.
        let scoped = format!("/compat/sonarr/library/{}/api/v3", near.id);
        let (_, listed) = get(
            &router,
            &key,
            &format!("{scoped}/episode?episodeIds={},{}", id(&first), id(&other)),
        )
        .await;
        assert_eq!(listed, json!([first]));
        let (status, _) = get(&router, &key, &format!("{scoped}/episode/{}", id(&other))).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        for uri in [
            "/compat/sonarr/api/v3/episode/999999".to_string(),
            format!(
                "/compat/sonarr/api/v3/episode/{}",
                series_id("Paper Lantern")
            ),
            "/compat/sonarr/api/v3/episode/pilot".to_string(),
        ] {
            assert_eq!(
                get(&router, &key, &uri).await.0,
                StatusCode::NOT_FOUND,
                "{uri}"
            );
        }
        let (status, _) = get(
            &router,
            &key,
            "/compat/sonarr/api/v3/episode?episodeIds=pilot",
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // The camelCase spellings starr sends serve the same reads.
        for (lower, camel) in [
            ("rootfolder".to_string(), "rootFolder".to_string()),
            (
                format!("episodefile?seriesId={}", series_id("Paper Lantern")),
                format!("episodeFile?seriesId={}", series_id("Paper Lantern")),
            ),
            (
                format!("episodefile/{}", first["episodeFileId"]),
                format!("episodeFile/{}", first["episodeFileId"]),
            ),
        ] {
            let expected = get(&router, &key, &format!("/compat/sonarr/api/v3/{lower}")).await;
            assert_eq!(expected.0, StatusCode::OK, "{lower}");
            assert_eq!(
                get(&router, &key, &format!("/compat/sonarr/api/v3/{camel}")).await,
                expected,
                "{camel}"
            );
        }
        let radarr_roots = get(&router, &key, "/compat/radarr/api/v3/rootfolder").await;
        assert_eq!(
            get(&router, &key, "/compat/radarr/api/v3/rootFolder").await,
            radarr_roots
        );
    })
    .await
    .expect("bounded episode read fixture");
}

#[tokio::test]
async fn arr_compat_movie_files_read_several_movies_in_one_request() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let key = api_key(&context, &admin).await;
        let near = library(&context, &admin, MediaFacet::Movie, "/fixture/near").await;
        let far = library(&context, &admin, MediaFacet::Movie, "/fixture/far").await;
        let harbour = title(&context, &admin, &near, MediaFacet::Movie, "Quiet Harbour").await;
        let lantern = title(&context, &admin, &near, MediaFacet::Movie, "Paper Lantern").await;
        let outside = title(&context, &admin, &far, MediaFacet::Movie, "Glass Orchard").await;
        for (movie, name, role) in [
            (&harbour, "Quiet Harbour (2024).mkv", MediaFileRole::Primary),
            (
                &harbour,
                "Quiet Harbour (2024) alt.mkv",
                MediaFileRole::Additional,
            ),
            (&lantern, "Paper Lantern (2024).mkv", MediaFileRole::Primary),
            (&outside, "Glass Orchard (2024).mkv", MediaFileRole::Primary),
        ] {
            file(&context, movie, name, 10, role).await;
        }
        let router = test_router(&context);
        let (_, list) = get(&router, &key, "/compat/radarr/api/v3/movie").await;
        let movie_id = |name: &str| {
            id(list
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["title"] == name)
                .unwrap())
        };
        let (harbour_id, lantern_id, outside_id) = (
            movie_id("Quiet Harbour"),
            movie_id("Paper Lantern"),
            movie_id("Glass Orchard"),
        );
        let rows = |files: &Value| -> Vec<(i64, String)> {
            files
                .as_array()
                .unwrap()
                .iter()
                .map(|row| {
                    (
                        row["movieId"].as_i64().unwrap(),
                        row["relativePath"].as_str().unwrap().to_owned(),
                    )
                })
                .collect()
        };
        let harbour_rows = [
            (harbour_id, "Quiet Harbour (2024) alt.mkv".to_owned()),
            (harbour_id, "Quiet Harbour (2024).mkv".to_owned()),
        ];
        let lantern_row = (lantern_id, "Paper Lantern (2024).mkv".to_owned());
        let harbour_first = [
            harbour_rows[0].clone(),
            harbour_rows[1].clone(),
            lantern_row.clone(),
        ];
        let lantern_first = [
            lantern_row.clone(),
            harbour_rows[0].clone(),
            harbour_rows[1].clone(),
        ];

        // Movies come in the order asked, whether ids repeat the parameter,
        // share one or do both; a movie named twice is listed once.
        let base = "/compat/radarr/api/v3/moviefile";
        for (query, expected) in [
            (
                format!("movieId={harbour_id}&movieId={lantern_id}"),
                &harbour_first,
            ),
            (
                format!("movieId={lantern_id}&movieId={harbour_id}"),
                &lantern_first,
            ),
            (format!("movieId={harbour_id},{lantern_id}"), &harbour_first),
            (
                format!("movieId={lantern_id},{harbour_id}&movieId={lantern_id}"),
                &lantern_first,
            ),
        ] {
            let (status, files) = get(&router, &key, &format!("{base}?{query}")).await;
            assert_eq!(status, StatusCode::OK, "{query}");
            assert_eq!(rows(&files), *expected, "{query}");
        }

        // A list leaves out ids that name nothing and movies of a library the
        // endpoint or the key does not reach.
        let scoped = format!("/compat/radarr/library/{}/api/v3/moviefile", near.id);
        let (status, files) = get(
            &router,
            &key,
            &format!("{scoped}?movieId={outside_id}&movieId={lantern_id}&movieId=999999"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(rows(&files), std::slice::from_ref(&lantern_row));
        let viewer = context
            .app
            .create_user(
                &admin,
                "moviefile-fixture-viewer".into(),
                "moviefile-fixture-viewer-password".into(),
                scryer_domain::AppPermissionMask::NONE,
                vec![scryer_domain::LibraryGrant {
                    user_id: String::new(),
                    library_id: near.id.clone(),
                    permissions: scryer_domain::LibraryPermissionMask::from_permissions([
                        scryer_domain::LibraryPermission::View,
                    ]),
                }],
            )
            .await
            .unwrap();
        let viewer_key = api_key(&context, &viewer).await;
        let (status, files) = get(
            &router,
            &viewer_key,
            &format!("{base}?movieId={outside_id}&movieId={lantern_id}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(rows(&files), [lantern_row]);
        let (status, files) = get(
            &router,
            &key,
            &format!("{base}?movieId=999998&movieId=999999"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(files, json!([]));

        // One id still answers for that movie alone, 404 when unreadable.
        let (status, files) = get(&router, &key, &format!("{base}?movieId={harbour_id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(rows(&files), harbour_rows);
        for uri in [
            format!("{base}?movieId=999999"),
            format!("{base}?movieId=999999&movieId=999999"),
            format!("{base}?movieId=999999,999999"),
            format!("{scoped}?movieId={outside_id}"),
        ] {
            assert_eq!(
                get(&router, &key, &uri).await.0,
                StatusCode::NOT_FOUND,
                "{uri}"
            );
        }

        // A repeated id counts once, however often it is named.
        let repeated = vec![harbour_id.to_string(); 1_001].join(",");
        let (status, files) = get(&router, &key, &format!("{base}?movieId={repeated}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(rows(&files), harbour_rows);

        // The list is bounded, and every id is an integer.
        let ids = |count: usize| {
            (0..count)
                .map(|offset| (1_000_000 + offset).to_string())
                .collect::<Vec<_>>()
                .join(",")
        };
        let (status, _) = get(&router, &key, &format!("{base}?movieId={}", ids(1_000))).await;
        assert_eq!(status, StatusCode::OK);
        for query in [
            format!("movieId={}", ids(1_001)),
            format!("movieId={lantern_id}&movieId=lantern"),
            "movieId=".to_owned(),
        ] {
            let (status, body) = get(&router, &key, &format!("{base}?{query}")).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert!(body["message"].is_string());
        }
    })
    .await
    .expect("bounded movie file list fixture");
}

#[test]
fn an_id_list_keeps_each_id_once_in_the_order_first_named() {
    let query = Some("ids=7,3&ids=7&other=9&ids=5,3,1");
    assert_eq!(
        super::query_ids(query, "ids", 4).expect("four distinct ids fit"),
        [7, 3, 5, 1]
    );
    assert!(super::query_ids(query, "ids", 3).is_err());
}
