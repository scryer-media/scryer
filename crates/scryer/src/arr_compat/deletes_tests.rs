use std::path::{Path, PathBuf};

use axum::{Router, body::Body, body::to_bytes, http::Request, http::StatusCode};
use scryer_application::{
    FilmFileLink, FilmFileLinkState, InsertMediaFileInput, LibrarySettingsOverrideDraft,
    MediaFileRepository, MediaFileRole, ShowRepository, TitleRepository, UpdateRecycleBinSettings,
};
use scryer_domain::{AfterFileDelete, Library, MediaFacet, Title, User};
use serde_json::{Value, json};
use tower::ServiceExt;

use super::super::repair::tests::{api_key, episode, get, id, library, test_router, title};
use crate::middleware::integration_test_common::TestContext;

const BOUND: std::time::Duration = std::time::Duration::from_secs(120);
const MEDIA: &[u8] = b"synthetic media";
const NFO: &[u8] = b"<movie/>";

async fn delete(
    router: &Router,
    key: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Vec<u8>) {
    let mut request = Request::builder()
        .method("DELETE")
        .uri(uri)
        .header("X-Api-Key", key);
    let body = match body {
        Some(body) => {
            request = request.header("Content-Type", "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };
    let response = router
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    (
        status,
        to_bytes(response.into_body(), 4_000_000)
            .await
            .unwrap()
            .to_vec(),
    )
}

fn json_body(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap_or(Value::Null)
}

/// A context with the setting definitions the recycle bin reads.
async fn context() -> (TestContext, User, String) {
    let context = TestContext::new().await;
    crate::settings_bootstrap::seed_service_setting_definitions(context.settings_store.clone())
        .await
        .unwrap();
    let admin = context.app.find_or_create_default_user().await.unwrap();
    let key = api_key(&context, &admin).await;
    (context, admin, key)
}

async fn bin(context: &TestContext, admin: &User, enabled: bool) {
    context
        .app
        .update_recycle_bin_settings(
            admin,
            UpdateRecycleBinSettings {
                enabled: Some(enabled),
                ..Default::default()
            },
        )
        .await
        .unwrap();
}

async fn recycled(context: &TestContext, admin: &User) -> Vec<String> {
    context
        .app
        .list_recycled_items(admin, None)
        .await
        .unwrap()
        .into_iter()
        .map(|item| item.original_path)
        .collect()
}

/// A library on a temporary root holding one title with its folder.
struct Shelf {
    _root: tempfile::TempDir,
    library: Library,
    title: Title,
}

impl Shelf {
    async fn new(context: &TestContext, admin: &User, facet: MediaFacet, name: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let library = library(
            context,
            admin,
            facet.clone(),
            &root.path().to_string_lossy(),
        )
        .await;
        let title = title(context, admin, &library, facet, name).await;
        std::fs::create_dir_all(self_folder(&title)).unwrap();
        Self {
            _root: root,
            library,
            title,
        }
    }

    fn folder(&self) -> PathBuf {
        self_folder(&self.title)
    }

    /// Writes `name` with an `.nfo` beside it and catalogs it as a primary
    /// file: (file id, media path, nfo path).
    async fn place(&self, context: &TestContext, name: &str) -> (String, PathBuf, PathBuf) {
        let path = self.folder().join(format!("{name}.mkv"));
        let nfo = self.folder().join(format!("{name}.nfo"));
        std::fs::write(&path, MEDIA).unwrap();
        std::fs::write(&nfo, NFO).unwrap();
        let file_id = self.catalog(context, &path).await;
        (file_id, path, nfo)
    }

    async fn catalog(&self, context: &TestContext, path: &Path) -> String {
        context
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: self.title.id.clone(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: MEDIA.len() as i64,
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .unwrap()
    }
}

fn self_folder(title: &Title) -> PathBuf {
    PathBuf::from(
        title
            .folder_path
            .clone()
            .expect("a placed title has a folder"),
    )
}

async fn row_exists(context: &TestContext, file_id: &str) -> bool {
    context
        .media_files
        .get_media_file_by_id(file_id)
        .await
        .unwrap()
        .is_some()
}

/// The Arr id of the file at `path` under the title named `name`.
async fn arr_file_id(router: &Router, key: &str, flavor: &str, name: &str, path: &Path) -> i64 {
    let (titles, files) = match flavor {
        "radarr" => ("movie", "moviefile?movieId"),
        _ => ("series", "episodefile?seriesId"),
    };
    let (_, list) = get(router, key, &format!("/compat/{flavor}/api/v3/{titles}")).await;
    let title_id = id(list
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["title"] == name)
        .unwrap_or_else(|| panic!("{name} listed in {list}")));
    let (_, rows) = get(
        router,
        key,
        &format!("/compat/{flavor}/api/v3/{files}={title_id}"),
    )
    .await;
    id(rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["path"] == path.to_string_lossy().as_ref())
        .unwrap_or_else(|| panic!("{} listed in {rows}", path.display())))
}

fn assert_bytes(path: &Path, content: &[u8]) {
    assert_eq!(
        std::fs::read(path).unwrap_or_else(|error| panic!("{} kept: {error}", path.display())),
        content,
        "{} unchanged",
        path.display()
    );
}

#[tokio::test]
async fn arr_compat_movie_file_delete_with_the_bin_on_recycles_only_the_file() {
    tokio::time::timeout(BOUND, async {
        let (context, admin, key) = context().await;
        let shelf = Shelf::new(&context, &admin, MediaFacet::Movie, "Quiet Harbour").await;
        let (file_id, path, nfo) = shelf.place(&context, "Quiet.Harbour.2024.1080p").await;
        let router = test_router(&context);
        let arr_id = arr_file_id(&router, &key, "radarr", "Quiet Harbour", &path).await;
        let uri = format!("/compat/radarr/api/v3/moviefile/{arr_id}");

        let (status, body) = delete(&router, &key, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
        assert!(body.is_empty(), "Radarr answers with an empty body");
        assert!(
            std::fs::symlink_metadata(&path).is_err(),
            "the file left the folder"
        );
        assert_eq!(
            recycled(&context, &admin).await,
            [path.to_string_lossy().to_string()]
        );
        assert_bytes(&nfo, NFO);
        assert!(!row_exists(&context, &file_id).await, "the row is removed");

        // The id stays mapped to the deleted file and names nothing live.
        let (status, body) = delete(&router, &key, &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(json_body(&body)["message"].is_string());
        assert_eq!(get(&router, &key, &uri).await.0, StatusCode::NOT_FOUND);
        let _ = shelf.library;
    })
    .await
    .expect("bounded bin-on delete");
}

#[tokio::test]
async fn arr_compat_episode_file_delete_alias_with_the_bin_off_removes_only_the_file() {
    tokio::time::timeout(BOUND, async {
        let (context, admin, key) = context().await;
        bin(&context, &admin, false).await;
        let shelf = Shelf::new(&context, &admin, MediaFacet::Series, "Paper Lantern").await;
        let (file_id, path, nfo) = shelf.place(&context, "Paper.Lantern.S01E01").await;
        let pilot = episode(&context, &admin, &shelf.title, "1", "1").await;
        context
            .link_primary_file_to_episode(&shelf.title.id, &file_id, &pilot)
            .await
            .unwrap();
        let router = test_router(&context);
        let arr_id = arr_file_id(&router, &key, "sonarr", "Paper Lantern", &path).await;

        let (status, body) = delete(
            &router,
            &key,
            &format!("/compat/sonarr/api/v3/episodeFile/{arr_id}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
        assert!(body.is_empty(), "Sonarr answers with an empty body");
        assert!(
            std::fs::symlink_metadata(&path).is_err(),
            "the file is gone"
        );
        assert!(
            recycled(&context, &admin).await.is_empty(),
            "the bin is off"
        );
        assert_bytes(&nfo, NFO);
        assert!(!row_exists(&context, &file_id).await);
        assert_eq!(
            delete(
                &router,
                &key,
                &format!("/compat/sonarr/api/v3/episodefile/{arr_id}"),
                None
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
    })
    .await
    .expect("bounded bin-off delete");
}

#[tokio::test]
async fn arr_compat_file_delete_follows_the_librarys_after_file_delete_setting() {
    tokio::time::timeout(BOUND, async {
        let (context, admin, key) = context().await;
        let router = test_router(&context);
        for (name, choice, monitored) in [
            ("Quiet Harbour", AfterFileDelete::StopMonitoring, false),
            ("Paper Lantern", AfterFileDelete::KeepMonitoring, true),
        ] {
            for (facet, flavor, resource) in [
                (MediaFacet::Movie, "radarr", "moviefile"),
                (MediaFacet::Series, "sonarr", "episodefile"),
            ] {
                let case = format!("{flavor} {choice:?}");
                let shelf = Shelf::new(&context, &admin, facet, name).await;
                context
                    .app
                    .update_library_settings(
                        &admin,
                        &shelf.library.id,
                        LibrarySettingsOverrideDraft {
                            after_file_delete: Some(choice),
                            ..Default::default()
                        },
                    )
                    .await
                    .unwrap();
                let (file_id, path, _) = shelf.place(&context, name).await;
                let pilot = if flavor == "sonarr" {
                    let pilot = episode(&context, &admin, &shelf.title, "1", "1").await;
                    context
                        .link_primary_file_to_episode(&shelf.title.id, &file_id, &pilot)
                        .await
                        .unwrap();
                    Some(pilot)
                } else {
                    None
                };
                let arr_id = arr_file_id(&router, &key, flavor, name, &path).await;
                let (status, body) = delete(
                    &router,
                    &key,
                    &format!("/compat/{flavor}/api/v3/{resource}/{arr_id}"),
                    None,
                )
                .await;
                assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
                assert!(!row_exists(&context, &file_id).await, "{case}");
                let after = match pilot {
                    Some(pilot) => {
                        context
                            .shows
                            .get_episode_by_id(&pilot)
                            .await
                            .unwrap()
                            .unwrap()
                            .monitored
                    }
                    None => {
                        context
                            .titles
                            .get_by_id(&shelf.title.id)
                            .await
                            .unwrap()
                            .unwrap()
                            .monitored
                    }
                };
                assert_eq!(after, monitored, "{case}");
            }
        }
    })
    .await
    .expect("bounded deletes under both choices");
}

/// Runs `call` with `target` unreadable, then makes it readable again.
#[cfg(unix)]
async fn with_unreadable<T>(target: &Path, call: impl std::future::Future<Output = T>) -> T {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o000)).unwrap();
    let result = call.await;
    std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o644)).unwrap();
    result
}

#[cfg(unix)]
#[tokio::test]
async fn arr_compat_file_delete_removes_a_library_link_as_a_link_in_both_bin_states() {
    tokio::time::timeout(BOUND, async {
        let (context, admin, key) = context().await;
        let shelf = Shelf::new(&context, &admin, MediaFacet::Series, "Paper Lantern").await;
        // A tree apart from the library, standing in for a streaming mount.
        let mount = tempfile::tempdir().unwrap();
        let router = test_router(&context);

        for (episode_number, enabled) in [("1", true), ("2", false)] {
            bin(&context, &admin, enabled).await;
            let target = mount
                .path()
                .join(format!("Paper.Lantern.S01E0{episode_number}.source.mkv"));
            std::fs::write(&target, MEDIA).unwrap();
            let link = shelf
                .folder()
                .join(format!("Paper.Lantern.S01E0{episode_number}.mkv"));
            std::os::unix::fs::symlink(&target, &link).unwrap();
            let file_id = shelf.catalog(&context, &link).await;
            let number = episode(&context, &admin, &shelf.title, "1", episode_number).await;
            context
                .link_primary_file_to_episode(&shelf.title.id, &file_id, &number)
                .await
                .unwrap();
            let arr_id = arr_file_id(&router, &key, "sonarr", "Paper Lantern", &link).await;

            let (status, body) = with_unreadable(
                &target,
                delete(
                    &router,
                    &key,
                    &format!("/compat/sonarr/api/v3/episodefile/{arr_id}"),
                    None,
                ),
            )
            .await;
            assert_eq!(
                status,
                StatusCode::OK,
                "bin {enabled}: {}",
                String::from_utf8_lossy(&body)
            );
            assert!(
                std::fs::symlink_metadata(&link).is_err(),
                "bin {enabled}: the link left"
            );
            assert_bytes(&target, MEDIA);
            assert!(!row_exists(&context, &file_id).await);
            let in_bin = recycled(&context, &admin).await;
            assert_eq!(
                in_bin.contains(&link.to_string_lossy().to_string()),
                enabled,
                "bin {enabled}: {in_bin:?}"
            );
        }
        // The one bin entry is the link itself, still naming the mount file.
        let bin_root = Path::new(&shelf.library.roots[0].path).join(".scryer-recycle");
        let mut links = Vec::new();
        let mut pending = vec![bin_root];
        while let Some(dir) = pending.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let entry = entry.unwrap();
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    pending.push(entry.path());
                } else if kind.is_symlink() {
                    links.push(std::fs::read_link(entry.path()).unwrap());
                }
            }
        }
        assert_eq!(
            links,
            [mount.path().join("Paper.Lantern.S01E01.source.mkv")]
        );
    })
    .await
    .expect("bounded link delete");
}

#[tokio::test]
async fn arr_compat_file_delete_does_not_reach_another_scope_or_flavor() {
    tokio::time::timeout(BOUND, async {
        let (context, admin, key) = context().await;
        let near = Shelf::new(&context, &admin, MediaFacet::Movie, "Quiet Harbour").await;
        let far = Shelf::new(&context, &admin, MediaFacet::Movie, "Paper Lantern").await;
        let (far_id, far_path, _) = far.place(&context, "Paper.Lantern.2024").await;
        let router = test_router(&context);
        let arr_id = arr_file_id(&router, &key, "radarr", "Paper Lantern", &far_path).await;

        for uri in [
            format!(
                "/compat/radarr/library/{}/api/v3/moviefile/{arr_id}",
                near.library.id
            ),
            format!("/compat/sonarr/api/v3/episodefile/{arr_id}"),
            format!("/compat/sonarr/api/v3/episodeFile/{arr_id}"),
            "/compat/radarr/api/v3/moviefile/999999".into(),
            "/compat/radarr/api/v3/moviefile/quiet".into(),
        ] {
            let (status, body) = delete(&router, &key, &uri, None).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
            assert!(json_body(&body)["message"].is_string(), "{uri}");
        }
        assert_bytes(&far_path, MEDIA);
        assert!(row_exists(&context, &far_id).await);
        assert!(recycled(&context, &admin).await.is_empty());
    })
    .await
    .expect("bounded scope delete");
}

#[tokio::test]
async fn arr_compat_file_delete_needs_manage_titles() {
    tokio::time::timeout(BOUND, async {
        let (context, admin, admin_key) = context().await;
        let shelf = Shelf::new(&context, &admin, MediaFacet::Movie, "Quiet Harbour").await;
        let (file_id, path, _) = shelf.place(&context, "Quiet.Harbour.2024").await;
        let viewer = context
            .app
            .create_user(
                &admin,
                "delete-fixture-viewer".into(),
                "delete-fixture-viewer-password".into(),
                scryer_domain::AppPermissionMask::NONE,
                vec![scryer_domain::LibraryGrant {
                    user_id: String::new(),
                    library_id: shelf.library.id.clone(),
                    permissions: scryer_domain::LibraryPermissionMask::from_permissions([
                        scryer_domain::LibraryPermission::View,
                    ]),
                }],
            )
            .await
            .unwrap();
        let viewer_key = api_key(&context, &viewer).await;
        let router = test_router(&context);
        let arr_id = arr_file_id(&router, &admin_key, "radarr", "Quiet Harbour", &path).await;

        let (status, body) = delete(
            &router,
            &viewer_key,
            &format!("/compat/radarr/api/v3/moviefile/{arr_id}"),
            None,
        )
        .await;
        assert_eq!(
            status,
            StatusCode::FORBIDDEN,
            "{}",
            String::from_utf8_lossy(&body)
        );
        assert_eq!(
            json_body(&body)["reason"],
            // The key holds what its owner holds, so the refusal names the key.
            scryer_application::error_reasons::api_keys::OUTSIDE_KEY_PERMISSIONS
        );
        assert_bytes(&path, MEDIA);
        assert!(row_exists(&context, &file_id).await);
    })
    .await
    .expect("bounded permission delete");
}

#[tokio::test]
async fn arr_compat_file_delete_refuses_a_shared_film_file() {
    tokio::time::timeout(BOUND, async {
        let (context, admin, key) = context().await;
        let movie = Shelf::new(&context, &admin, MediaFacet::Movie, "Quillwater Crossing").await;
        let series = Shelf::new(&context, &admin, MediaFacet::Series, "Quillwater Harbour").await;
        let now = chrono::Utc::now();
        let link = scryer_domain::SeriesMovieLink {
            id: scryer_domain::Id::new().0,
            series_title_id: series.title.id.clone(),
            movie: scryer_domain::MovieEntity {
                id: scryer_domain::Id::new().0,
                title: "Quillwater Crossing".into(),
                sort_title: None,
                slug: None,
                year: Some(2024),
                overview: None,
                poster_url: None,
                background_url: None,
                language: None,
                runtime_minutes: Some(90),
                content_status: Some("released".into()),
                studio: None,
                digital_release_date: None,
                imdb_id: None,
                tvdb_id: None,
                tmdb_id: None,
                mal_id: None,
                anidb_id: None,
                ratings: None,
                credits: None,
                created_at: now,
                updated_at: now,
            },
            placement: None,
            narrative_order: None,
            after_season: None,
            before_season: None,
            linked_episode_id: None,
            association_confidence: None,
            continuity_status: None,
            movie_form: Some("movie".into()),
            confidence: None,
            signal_summary: None,
            source: Some("test".into()),
            monitoring_override: None,
            metadata_active: true,
            monitored: true,
            legacy_collection_id: None,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        context
            .shows
            .upsert_series_movie_link(link.clone())
            .await
            .unwrap();
        let (series_file, series_path, _) = series.place(&context, "Quillwater.Crossing").await;
        context
            .media_files
            .link_file_to_series_movie(&series_file, &link.id)
            .await
            .unwrap();
        let (movie_file, movie_path, movie_nfo) =
            movie.place(&context, "Quillwater.Crossing.2024").await;
        context
            .shows
            .set_film_file_link(&FilmFileLink {
                series_movie_link_id: link.id.clone(),
                series_title_id: series.title.id.clone(),
                movie_title_id: movie.title.id.clone(),
                state: FilmFileLinkState::Linked,
                reason: None,
                linked_at: Some(now.to_rfc3339()),
            })
            .await
            .unwrap();
        let router = test_router(&context);
        let arr_id = arr_file_id(&router, &key, "radarr", "Quillwater Crossing", &movie_path).await;

        let (status, body) = delete(
            &router,
            &key,
            &format!("/compat/radarr/api/v3/moviefile/{arr_id}"),
            None,
        )
        .await;
        assert_eq!(
            status,
            StatusCode::CONFLICT,
            "{}",
            String::from_utf8_lossy(&body)
        );
        let body = json_body(&body);
        assert_eq!(
            body["reason"],
            scryer_application::error_reasons::film_link::FILE_ONLY_DELETE_SHARED_FILE
        );
        assert!(body["message"].is_string());
        assert_bytes(&movie_path, MEDIA);
        assert_bytes(&movie_nfo, NFO);
        assert_bytes(&series_path, MEDIA);
        assert!(row_exists(&context, &movie_file).await);
        assert!(row_exists(&context, &series_file).await);
        assert!(recycled(&context, &admin).await.is_empty());
    })
    .await
    .expect("bounded shared film delete");
}

#[tokio::test]
async fn arr_compat_movie_file_bulk_delete_checks_every_id_first() {
    tokio::time::timeout(BOUND, async {
        let (context, admin, key) = context().await;
        let shelf = Shelf::new(&context, &admin, MediaFacet::Movie, "Quiet Harbour").await;
        let (first_id, first_path, first_nfo) =
            shelf.place(&context, "Quiet.Harbour.2024.1080p").await;
        let (second_id, second_path, _) = shelf.place(&context, "Quiet.Harbour.2024.720p").await;
        let router = test_router(&context);
        let first = arr_file_id(&router, &key, "radarr", "Quiet Harbour", &first_path).await;
        let second = arr_file_id(&router, &key, "radarr", "Quiet Harbour", &second_path).await;
        let uri = "/compat/radarr/api/v3/moviefile/bulk";

        // One unknown id: 404, and nothing is removed.
        let (status, _) = delete(
            &router,
            &key,
            uri,
            Some(json!({ "movieFileIds": [first, 999_999, second] })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_bytes(&first_path, MEDIA);
        assert_bytes(&second_path, MEDIA);
        assert!(row_exists(&context, &first_id).await && row_exists(&context, &second_id).await);

        // Empty and oversized lists are coded 400s.
        for (ids, code) in [
            (json!([]), "ARR_COMPAT_FILE_IDS_REQUIRED"),
            (
                json!((1..=1_001).collect::<Vec<i64>>()),
                "ARR_COMPAT_FILE_TOO_MANY_IDS",
            ),
        ] {
            let (status, body) =
                delete(&router, &key, uri, Some(json!({ "movieFileIds": ids }))).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(json_body(&body)[0]["errorCode"], code);
        }

        // Every id named, one twice: 200 with `{}` and both files gone.
        let (status, body) = delete(
            &router,
            &key,
            uri,
            Some(json!({ "movieFileIds": [first, second, first] })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
        assert_eq!(json_body(&body), json!({}));
        assert!(std::fs::symlink_metadata(&first_path).is_err());
        assert!(std::fs::symlink_metadata(&second_path).is_err());
        assert!(!row_exists(&context, &first_id).await && !row_exists(&context, &second_id).await);
        assert_bytes(&first_nfo, NFO);
        assert_eq!(recycled(&context, &admin).await.len(), 2);
    })
    .await
    .expect("bounded bulk delete");
}
