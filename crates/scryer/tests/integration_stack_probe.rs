#![recursion_limit = "256"]
// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

mod common;

use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::json;
use tokio::time::sleep;
use wiremock::matchers::{body_string_contains, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

use common::TestContext;
use scryer_application::{
    LibraryRepository, LibraryRootDraft, MediaFileRepository, ShowRepository, TitleRepository,
};
use scryer_domain::{
    AppPermission, AppPermissionMask, LibraryPermission, LibraryPermissionMask, MediaFacet, User,
};
use scryer_infrastructure_sql::types::SettingDefinitionSeed;

const IRON_VALE_TVDB_ID: i64 = 420_424;
const IRON_VALE_SMG_ID: i64 = 9_424;
const MINIMUM_IRON_VALE_IMPORTED_FILE_COUNT: usize = 12;

fn admin() -> User {
    let mut user = User::new_admin("admin");
    user.authorization = scryer_domain::UserAuthorization {
        app: AppPermissionMask::from_permissions([AppPermission::ManageCatalogSettings]),
        default_library: LibraryPermissionMask::from_permissions([
            LibraryPermission::View,
            LibraryPermission::ManageTitles,
            LibraryPermission::ResolveImports,
            LibraryPermission::ManageLibrary,
        ]),
        actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
        loaded: true,
        ..Default::default()
    };
    user
}

#[test]
fn iron_vale_post_hydration_title_scan_subprocess_probe() {
    let exe = std::env::current_exe().expect("resolve current test executable");
    let mut child = Command::new(exe)
        .arg("--exact")
        .arg("iron_vale_post_hydration_title_scan_subprocess_probe_child")
        .arg("--ignored")
        .arg("--nocapture")
        .env("RUST_TEST_THREADS", "1")
        .env("RUST_BACKTRACE", "1")
        .env("SCRYER_STACK_PROBE_CHILD", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn subprocess stack probe");

    let deadline = Instant::now() + Duration::from_secs(90);
    loop {
        if child
            .try_wait()
            .expect("poll subprocess stack probe status")
            .is_some()
        {
            let output = child
                .wait_with_output()
                .expect("collect subprocess stack probe output");
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                output.status.success(),
                "stack probe child failed\nstatus: {:?}\nstdout:\n{}\nstderr:\n{}",
                output.status,
                stdout,
                stderr
            );
            return;
        }

        if Instant::now() >= deadline {
            let _ = child.kill();
            let output = child
                .wait_with_output()
                .expect("collect timed-out subprocess stack probe output");
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            panic!(
                "stack probe child timed out after {}s\nstdout:\n{}\nstderr:\n{}",
                deadline.elapsed().as_secs(),
                stdout,
                stderr
            );
        }

        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
#[ignore = "subprocess-only stack probe child"]
fn iron_vale_post_hydration_title_scan_subprocess_probe_child() {
    if std::env::var_os("SCRYER_STACK_PROBE_CHILD").is_none() {
        return;
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(4)
        .build()
        .expect("build tokio runtime for stack probe");

    runtime.block_on(async {
        tokio::time::timeout(Duration::from_mins(1), run_iron_vale_stack_probe())
            .await
            .expect("stack probe should finish within timeout");
    });
}

async fn run_iron_vale_stack_probe() {
    let ctx = TestContext::new().await;
    seed_media_path_settings(&ctx).await;
    install_iron_vale_metadata_fixture(&ctx).await;

    let media_root = tempfile::tempdir().expect("create anime media root");
    let show_dir = create_iron_vale_library_root(media_root.path());
    set_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;
    set_media_path(
        &ctx,
        "anime.path",
        media_root.path().to_string_lossy().as_ref(),
    )
    .await;

    let admin = ctx.app.find_or_create_default_user().await.unwrap();

    eprintln!("stack probe: first manual anime library scan");
    ctx.app
        .scan_library(&admin, MediaFacet::Anime)
        .await
        .expect("first anime library scan should succeed");
    let first_metadata_fetched_at =
        wait_for_iron_vale_scan_to_settle(&ctx, Some(MINIMUM_IRON_VALE_IMPORTED_FILE_COUNT)).await;

    eprintln!("stack probe: second manual anime library scan");
    ctx.app
        .scan_library(&admin, MediaFacet::Anime)
        .await
        .expect("second anime library scan should succeed");
    wait_for_library_scan_sessions_to_clear(&ctx).await;

    let titles = ctx
        .titles
        .list(Some(MediaFacet::Anime), None)
        .await
        .expect("list anime titles after stack probe");
    assert_eq!(titles.len(), 1, "expected exactly one anime title");
    assert_eq!(titles[0].name, "Iron Vale!!");
    assert_eq!(
        titles[0].folder_path.as_deref(),
        Some(show_dir.to_string_lossy().as_ref())
    );
    assert!(
        titles[0]
            .metadata_fetched_at
            .is_some_and(|value| value == first_metadata_fetched_at),
        "second manual scan should not force a metadata re-hydration for the same title",
    );

    eprintln!("stack probe: manually rerunning title scan for existing title");
    ctx.app
        .scan_title_library(&admin, &titles[0].id)
        .await
        .expect("post-hydration title scan should succeed");

    let series_movie_links = ctx
        .shows
        .list_series_movie_links_for_title(&titles[0].id)
        .await
        .expect("list anime series movie links after stack probe");
    assert!(
        !series_movie_links.is_empty(),
        "expected at least one series movie link to validate the complex anime shape",
    );

    let media_files = ctx
        .media_files
        .list_media_files_for_title(&titles[0].id)
        .await
        .expect("list anime media files after stack probe");
    assert!(
        media_files.len() >= MINIMUM_IRON_VALE_IMPORTED_FILE_COUNT,
        "expected most Iron Vale!! files to be inserted during the stack probe, got {}",
        media_files.len()
    );
}

async fn seed_media_path_settings(ctx: &TestContext) {
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![
            SettingDefinitionSeed {
                category: "media".into(),
                scope: "media".into(),
                key_name: "movies.path".into(),
                data_type: "string".into(),
                default_value_json: "\"/data/movies\"".into(),
                is_sensitive: false,
                validation_json: None,
            },
            SettingDefinitionSeed {
                category: "media".into(),
                scope: "media".into(),
                key_name: "series.path".into(),
                data_type: "string".into(),
                default_value_json: "\"/data/series\"".into(),
                is_sensitive: false,
                validation_json: None,
            },
            SettingDefinitionSeed {
                category: "media".into(),
                scope: "media".into(),
                key_name: "anime.path".into(),
                data_type: "string".into(),
                default_value_json: "\"/data/anime\"".into(),
                is_sensitive: false,
                validation_json: None,
            },
            SettingDefinitionSeed {
                category: "media".into(),
                scope: "media".into(),
                key_name: "anime.root_folders".into(),
                data_type: "json".into(),
                default_value_json: "[]".into(),
                is_sensitive: false,
                validation_json: None,
            },
        ])
        .await
        .expect("seed media path setting definitions");
}

async fn set_media_path(ctx: &TestContext, key_name: &str, value: &str) {
    ctx.settings_store
        .upsert_setting_value(
            "media",
            key_name,
            None,
            serde_json::to_string(value).expect("serialize setting value"),
            "integration_test",
            None,
        )
        .await
        .expect("upsert media path setting");
}

async fn set_default_library_root(ctx: &TestContext, facet: MediaFacet, root: &Path) {
    let library_id = scryer_domain::default_library_id_for_facet(&facet);
    // The new root replaces every stored one, so each is acknowledged as removed.
    let removed_root_ids = LibraryRepository::get_by_id(&ctx.libraries, &library_id)
        .await
        .expect("default library should load")
        .expect("default library should exist")
        .roots
        .into_iter()
        .map(|root| root.id)
        .collect();
    ctx.app
        .update_library_with_outcome(
            &admin(),
            &library_id,
            None,
            Some(vec![LibraryRootDraft {
                id: None,
                path: root.to_string_lossy().to_string(),
                is_default: true,
            }]),
            Some(removed_root_ids),
            None,
        )
        .await
        .expect("update default library root");
}

async fn install_iron_vale_metadata_fixture(ctx: &TestContext) {
    let fixture = build_iron_vale_metadata_fixture();
    Mock::given(method("GET"))
        .and(path("/graphql"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture.clone()))
        .mount(&ctx.smg_server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture))
        .mount(&ctx.smg_server)
        .await;
    // Series hydrate only through SMG's title surface: the TVDB id resolves to
    // an SMG title id, and `titles` answers that id with the series.
    let fixture: serde_json::Value =
        serde_json::from_str(&build_iron_vale_metadata_fixture()).expect("fixture is JSON");
    let mut series = fixture["data"]["metadataBulk"]["series"][0].clone();
    let external_ids = json!([
        { "source": "smg", "kind": "series", "id": IRON_VALE_SMG_ID.to_string(), "key": format!("smg:title:{IRON_VALE_SMG_ID}") },
        { "source": "tvdb", "kind": "series", "id": IRON_VALE_TVDB_ID.to_string(), "key": format!("tvdb:series:{IRON_VALE_TVDB_ID}") },
    ]);
    series["id"] = json!(IRON_VALE_SMG_ID);
    series["kind"] = json!("series");
    series["primary_source"] = json!("tvdb");
    series["external_ids"] = external_ids.clone();
    // A library scan finds the series folder through `searchTitlesBatch`,
    // which echoes each request with the series as its match.
    let search_result = json!({
        "title_id": IRON_VALE_SMG_ID,
        "is_adult": false,
        "kind": "series",
        "primary_source": "tvdb",
        "tvdb_id": IRON_VALE_TVDB_ID,
        "name": series["name"].clone(),
        "year": series["year"].clone(),
        "external_ids": external_ids.clone(),
        "auto_match_safe": true,
        "auto_match_signals": ["external_id:tvdb"]
    });
    Mock::given(path("/graphql"))
        .and(|request: &wiremock::Request| {
            smg_operation(request).0.as_deref() == Some("SearchTitlesBatch")
        })
        .respond_with(move |request: &wiremock::Request| {
            let (_, variables) = smg_operation(request);
            let items = variables["requests"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|request| {
                    json!({
                        "query": request["query"].clone(),
                        "type": request["type"].clone(),
                        "year": request["year"].clone(),
                        "limit": request["limit"].clone(),
                        "total_results": 1,
                        "results": [search_result.clone()]
                    })
                })
                .collect::<Vec<_>>();
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "searchTitlesBatch": items } }))
        })
        .with_priority(1)
        .mount(&ctx.smg_server)
        .await;
    let resolved = json!({ "data": { "resolveTitles": [{
        "ref_index": 0,
        "resolved": true,
        "title_id": IRON_VALE_SMG_ID,
        "kind": "series",
        "primary_source": "tvdb",
        "redirected_from": null,
        "created": false,
        "external_ids": external_ids,
        "reason": "matched external identifier"
    }] } });
    let titles = json!({ "data": { "titles": {
        "movies": [],
        "series": [series],
        "missing_ids": [],
        "redirects": []
    } } });
    for (operation, body) in [("ResolveTitles", resolved), ("Titles", titles)] {
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", operation))
            .respond_with(ResponseTemplate::new(200).set_body_json(body.clone()))
            .with_priority(1)
            .mount(&ctx.smg_server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains(format!(
                "\"operationName\":\"{operation}\""
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .with_priority(1)
            .mount(&ctx.smg_server)
            .await;
    }
}

/// The operation name and variables of an SMG request (APQ GET or POST).
fn smg_operation(request: &wiremock::Request) -> (Option<String>, serde_json::Value) {
    if request.method.as_str() == "GET" {
        let mut operation = None;
        let mut variables = serde_json::Value::Null;
        for (name, value) in request.url.query_pairs() {
            match name.as_ref() {
                "operationName" => operation = Some(value.into_owned()),
                "variables" => {
                    variables = serde_json::from_str(&value).unwrap_or(serde_json::Value::Null)
                }
                _ => {}
            }
        }
        return (operation, variables);
    }
    let body: serde_json::Value =
        serde_json::from_slice(&request.body).unwrap_or(serde_json::Value::Null);
    (
        body["operationName"].as_str().map(str::to_string),
        body["variables"].clone(),
    )
}

fn build_iron_vale_metadata_fixture() -> String {
    let seasons = vec![
        json!({ "tvdb_id": 610000, "number": 0, "label": "Specials", "episode_type": "special" }),
        json!({ "tvdb_id": 610001, "number": 1, "label": "Season 1", "episode_type": "default" }),
        json!({ "tvdb_id": 610002, "number": 2, "label": "Season 2", "episode_type": "default" }),
        json!({ "tvdb_id": 610003, "number": 3, "label": "Season 3", "episode_type": "default" }),
        json!({ "tvdb_id": 610004, "number": 4, "label": "Season 4", "episode_type": "default" }),
        json!({ "tvdb_id": 610005, "number": 5, "label": "Season 5", "episode_type": "default" }),
    ];

    let season_counts = [(0_i32, 4_i32), (1, 25), (2, 25), (3, 10), (4, 25), (5, 10)];
    let mut episodes = Vec::new();
    let mut tvdb_episode_id = 710000_i64;
    let mut absolute_number = 1_i32;
    for (season_number, count) in season_counts {
        for episode_number in 1..=count {
            let absolute = if season_number == 0 {
                String::new()
            } else {
                let value = absolute_number.to_string();
                absolute_number += 1;
                value
            };
            let aired_month = if season_number == 0 {
                1_u32
            } else {
                u32::try_from(season_number + 1).unwrap_or(1)
            };
            let aired_day = u32::try_from(((episode_number - 1) % 28) + 1).unwrap_or(1);
            episodes.push(json!({
                "tvdb_id": tvdb_episode_id,
                "episode_number": episode_number,
                "season_number": season_number,
                "name": if season_number == 0 {
                    format!("Special {episode_number}")
                } else {
                    format!("Iron Vale Episode {absolute}")
                },
                "aired": format!("2014-{aired_month:02}-{aired_day:02}"),
                "runtime_minutes": 24,
                "is_filler": false,
                "is_recap": false,
                "overview": format!("Episode {tvdb_episode_id} overview"),
                "absolute_number": absolute
            }));
            tvdb_episode_id += 1;
        }
    }

    let anime_movies = vec![
        json!({
            "movie_tvdb_id": 880001,
            "movie_tmdb_id": 770001,
            "movie_imdb_id": "tt4200001",
            "movie_mal_id": 50001,
            "movie_anidb_id": null,
            "name": "Iron Vale!! Movie 1",
            "slug": "iron-vale-movie-1",
            "year": 2015,
            "content_status": "released",
            "overview": "Series movie 1",
            "poster_url": "https://example.invalid/iron-vale-movie-1.jpg",
            "language": "eng",
            "runtime_minutes": 90,
            "sort_title": "Iron Vale Movie 1",
            "imdb_id": "tt4200001",
            "studio": "Skyline Animation",
            "digital_release_date": "2015-11-01",
            "association_confidence": "high",
            "continuity_status": "canon",
            "movie_form": "movie",
            "placement": "ordered",
            "confidence": "high",
            "signal_summary": "Mapped TVDB special to series movie 1"
        }),
        json!({
            "movie_tvdb_id": 880002,
            "movie_tmdb_id": 770002,
            "movie_imdb_id": "tt4200002",
            "movie_mal_id": 50002,
            "movie_anidb_id": null,
            "name": "Iron Vale!! Movie 2",
            "slug": "iron-vale-movie-2",
            "year": 2016,
            "content_status": "released",
            "overview": "Series movie 2",
            "poster_url": "https://example.invalid/iron-vale-movie-2.jpg",
            "language": "eng",
            "runtime_minutes": 92,
            "sort_title": "Iron Vale Movie 2",
            "imdb_id": "tt4200002",
            "studio": "Skyline Animation",
            "digital_release_date": "2016-11-01",
            "association_confidence": "high",
            "continuity_status": "canon",
            "movie_form": "movie",
            "placement": "ordered",
            "confidence": "high",
            "signal_summary": "Mapped TVDB special to series movie 2"
        }),
        json!({
            "movie_tvdb_id": 880003,
            "movie_tmdb_id": 770003,
            "movie_imdb_id": "tt4200003",
            "movie_mal_id": 50003,
            "movie_anidb_id": null,
            "name": "Iron Vale!! Movie 3",
            "slug": "iron-vale-movie-3",
            "year": 2017,
            "content_status": "released",
            "overview": "Series movie 3",
            "poster_url": "https://example.invalid/iron-vale-movie-3.jpg",
            "language": "eng",
            "runtime_minutes": 94,
            "sort_title": "Iron Vale Movie 3",
            "imdb_id": "tt4200003",
            "studio": "Skyline Animation",
            "digital_release_date": "2017-11-01",
            "association_confidence": "high",
            "continuity_status": "canon",
            "movie_form": "movie",
            "placement": "ordered",
            "confidence": "high",
            "signal_summary": "Mapped TVDB special to series movie 3"
        }),
    ];

    let anime_mappings = vec![
        json!({
            "mal_id": 50001,
            "anilist_id": null,
            "anidb_id": null,
            "kitsu_id": null,
            "thetvdb_id": 880001,
            "themoviedb_id": 770001,
            "alt_tvdb_id": 880001,
            "thetvdb_season": 0,
            "score": null,
            "anime_media_type": "MOVIE",
            "global_media_type": "movie",
            "status": "finished",
            "mapping_type": "special",
            "episode_mappings": [{ "tvdb_season": 0, "episode_start": 1, "episode_end": 1 }]
        }),
        json!({
            "mal_id": 50002,
            "anilist_id": null,
            "anidb_id": null,
            "kitsu_id": null,
            "thetvdb_id": 880002,
            "themoviedb_id": 770002,
            "alt_tvdb_id": 880002,
            "thetvdb_season": 0,
            "score": null,
            "anime_media_type": "MOVIE",
            "global_media_type": "movie",
            "status": "finished",
            "mapping_type": "special",
            "episode_mappings": [{ "tvdb_season": 0, "episode_start": 2, "episode_end": 2 }]
        }),
        json!({
            "mal_id": 50003,
            "anilist_id": null,
            "anidb_id": null,
            "kitsu_id": null,
            "thetvdb_id": 880003,
            "themoviedb_id": 770003,
            "alt_tvdb_id": 880003,
            "thetvdb_season": 0,
            "score": null,
            "anime_media_type": "MOVIE",
            "global_media_type": "movie",
            "status": "finished",
            "mapping_type": "special",
            "episode_mappings": [{ "tvdb_season": 0, "episode_start": 3, "episode_end": 3 }]
        }),
    ];

    json!({
        "data": {
            "metadataBulk": {
                "movies": [],
                "series": [{
                    "tvdb_id": IRON_VALE_TVDB_ID,
                    "name": "Iron Vale!!",
                    "sort_name": "Iron Vale!!",
                    "slug": "iron-vale",
                    "status": "Ended",
                    "year": 2014,
                    "first_aired": "2014-04-06",
                    "overview": "An invented sports-anime fixture for the stack probe.",
                    "network": "JTN",
                    "runtime_minutes": 24,
                    "poster_url": "https://example.invalid/iron-vale-poster.jpg",
                    "country": "jpn",
                    "canonical_tags": [
                        {
                            "key": "canonical:genre:animation",
                            "category": "genre",
                            "name": "Animation",
                            "confidence": 1.0
                        },
                        {
                            "key": "canonical:genre:sports",
                            "category": "genre",
                            "name": "Sports",
                            "confidence": 1.0
                        }
                    ],
                    "aliases": ["Ironvale"],
                    "tagged_aliases": [],
                    "artworks": [],
                    "seasons": seasons,
                    "episodes": episodes,
                    "anime_mappings": anime_mappings,
                    "anime_movies": anime_movies
                }]
            }
        }
    })
    .to_string()
}

fn create_iron_vale_library_root(root: &Path) -> PathBuf {
    let show_dir = root.join("Iron Vale!! [BD]");
    std::fs::create_dir_all(&show_dir).expect("create Iron Vale show dir");
    std::fs::write(
        show_dir.join("tvshow.nfo"),
        format!("<tvshow><title>Iron Vale!!</title><tvdbid>{IRON_VALE_TVDB_ID}</tvdbid></tvshow>"),
    )
    .expect("write Iron Vale tvshow.nfo");

    // Keep the metadata shape large (99 episodes plus series movies),
    // but keep the on-disk fixture smaller so the subprocess probe spends its
    // time in the complex title-scan logic instead of file analysis.
    let season_sample_episodes = [
        (0_i32, vec![1_i32, 2, 3]),
        (1, vec![1, 12, 25]),
        (2, vec![1, 12, 25]),
        (3, vec![1, 5, 10]),
        (4, vec![1, 12, 25]),
        (5, vec![1, 5, 10]),
    ];
    for (season_number, episodes) in season_sample_episodes {
        let season_dir = show_dir.join(format!("Season {season_number:02}"));
        std::fs::create_dir_all(&season_dir).expect("create Iron Vale season dir");
        for episode_number in episodes {
            let file_name = format!(
                "Iron.Vale!!.S{season_number:02}E{episode_number:02}.1080p.BluRay.x264-GRP.mkv"
            );
            std::fs::write(season_dir.join(file_name), b"not-a-real-video")
                .expect("write Iron Vale episode file");
        }
    }

    show_dir
}

async fn wait_for_iron_vale_scan_to_settle(
    ctx: &TestContext,
    minimum_media_files: Option<usize>,
) -> DateTime<Utc> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut last_log = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .unwrap_or_else(Instant::now);
    loop {
        let titles = ctx
            .titles
            .list(Some(MediaFacet::Anime), None)
            .await
            .expect("list anime titles while waiting for stack probe scan");
        let title = titles
            .iter()
            .find(|title| title.name == "Iron Vale!!")
            .cloned();
        let sessions = ctx.app.active_library_scan_sessions().await;

        if last_log.elapsed() >= Duration::from_secs(1) {
            if let Some(title) = title.as_ref() {
                let media_files = ctx
                    .media_files
                    .list_media_files_for_title(&title.id)
                    .await
                    .expect("list media files while logging stack probe wait state");
                eprintln!(
                    "stack probe: wait state metadata_fetched_at={:?} active_sessions={} media_files={}",
                    title.metadata_fetched_at,
                    sessions.len(),
                    media_files.len(),
                );
                if let Some(session) = sessions.first() {
                    eprintln!(
                        "stack probe: session status={:?} found_titles={} metadata={}/{} file={}/{} failed_files={}",
                        session.status,
                        session.found_titles,
                        session.metadata_progress.completed,
                        session.metadata_progress.total,
                        session.file_progress.completed,
                        session.file_progress.total,
                        session.file_progress.failed,
                    );
                }
            } else {
                eprintln!(
                    "stack probe: wait state title_not_found active_sessions={}",
                    sessions.len()
                );
            }
            last_log = Instant::now();
        }

        if let Some(title) = title
            && let Some(metadata_fetched_at) = title.metadata_fetched_at
        {
            let series_movie_links = ctx
                .shows
                .list_series_movie_links_for_title(&title.id)
                .await
                .expect("list series movie links while waiting for stack probe scan");
            let media_files = ctx
                .media_files
                .list_media_files_for_title(&title.id)
                .await
                .expect("list media files while waiting for stack probe scan");
            let enough_files = minimum_media_files.is_none_or(|value| media_files.len() >= value);
            let has_series_movie_links = !series_movie_links.is_empty();

            if sessions.is_empty() && enough_files && has_series_movie_links {
                return metadata_fetched_at;
            }
        }

        assert!(
            Instant::now() < deadline,
            "timed out waiting for Iron Vale!! scan to settle"
        );
        sleep(Duration::from_millis(100)).await;
    }
}

async fn wait_for_library_scan_sessions_to_clear(ctx: &TestContext) {
    let deadline = Instant::now() + common::WAIT_UNTIL_TIMEOUT;
    loop {
        if ctx.app.active_library_scan_sessions().await.is_empty() {
            return;
        }

        assert!(
            Instant::now() < deadline,
            "timed out waiting for manual library scan sessions to clear"
        );
        sleep(Duration::from_millis(50)).await;
    }
}
