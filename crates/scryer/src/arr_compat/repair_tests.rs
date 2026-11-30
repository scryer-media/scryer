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

fn test_router(context: &TestContext) -> Router {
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

async fn api_key(context: &TestContext, admin: &User) -> String {
    context
        .app
        .create_api_key(
            admin,
            scryer_application::CreateApiKey {
                label: "Repair fixture".into(),
                expiry: scryer_application::ApiKeyExpiryPreset::Never,
            },
        )
        .await
        .unwrap()
        .raw_key
}

async fn get(router: &Router, key: &str, uri: &str) -> (StatusCode, Value) {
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

async fn library(context: &TestContext, admin: &User, facet: MediaFacet, root: &str) -> Library {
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

async fn title(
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

async fn file(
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

async fn episode(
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

fn id(value: &Value) -> i64 {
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
