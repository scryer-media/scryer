use std::collections::HashMap;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use scryer_application::arr_compat::{ArrCompatScope, refusal};
use scryer_domain::{
    DownloadQueueItem, Library, LibraryGrant, LibraryPermission, LibraryPermissionMask, MediaFacet,
    Title, User,
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::arr_compat::repair::tests::{api_key, episode, get, id, library, test_router, title};
use crate::middleware::integration_test_common::TestContext;

const BOUND: Duration = Duration::from_secs(180);

/// Canonical download ids of the fixture's downloads.
const DL_EP1: &str = "00000000-0000-4000-8000-0000000000a1";
const DL_MOVIE: &str = "00000000-0000-4000-8000-0000000000a2";
const DL_OTHER: &str = "00000000-0000-4000-8000-0000000000a3";
const DL_FOREIGN: &str = "00000000-0000-4000-8000-0000000000a4";

const EP1_RELEASE: &str = "Paper.Lantern.S01E01.1080p.WEB-DL-GRP";
const MEDIA: &[u8] = b"synthetic media";

struct Fixture {
    context: TestContext,
    admin: User,
    key: String,
    router: Router,
    shows: Library,
    other_shows: Library,
    series: Title,
    movie: Title,
    /// Sonarr history ids by `(eventType, downloadId)`.
    sonarr: HashMap<(String, String), i64>,
    /// Radarr history ids by `(eventType, downloadId)`.
    radarr: HashMap<(String, String), i64>,
    episode_arr_id: i64,
    /// A file on disk standing for the grab's download.
    on_disk: std::path::PathBuf,
}

async fn exec(context: &TestContext, sql: &str) {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .execute(&context.db.pool)
        .await
        .unwrap();
}

async fn scalar(context: &TestContext, sql: &str) -> Option<String> {
    sqlx::query_scalar::<_, Option<String>>(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(&context.db.pool)
        .await
        .unwrap()
}

/// A grab Scryer submitted to a client, from `indexer`.
async fn grab(context: &TestContext, id: &str, title: &Title, item: &str, release: &str) {
    exec(
        context,
        &format!(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ('{id}', 'scryer_submission', '2024-01-01T10:00:00Z')"
        ),
    )
    .await;
    exec(
        context,
        &format!(
            "INSERT INTO download_submissions
                 (id, title_id, facet, download_client_id, download_client_type,
                  download_client_item_id, source_title, submitted_at, source_provider_id)
             VALUES ('{id}', '{}', '{}', 'client-1', 'sabnzbd', '{item}', '{release}',
                     '2024-01-01T10:00:00Z', 'indexer-a')",
            title.id,
            title.facet.as_str()
        ),
    )
    .await;
}

async fn import(context: &TestContext, id: &str, download: &str, item: &str, title: &Title) {
    exec(
        context,
        &format!(
            "INSERT INTO download_import_artifacts
                 (id, source_system, source_ref, source_client_id, canonical_download_id,
                  relative_path, normalized_file_name, media_kind, title_id, result, created_at)
             VALUES ('{id}', 'sabnzbd', '{item}', 'client-1', '{download}',
                     'dropped/{id}.mkv', '{id}.mkv', 'episode', '{}', 'imported',
                     '2024-01-01T11:00:00Z')",
            title.id
        ),
    )
    .await;
}

/// A download as the client reports it.
fn queue_item(client_item: &str, title: &Title) -> DownloadQueueItem {
    serde_json::from_value(json!({
        "id": format!("queue-{client_item}"),
        "title_id": title.id,
        "episode_id": null,
        "title_name": EP1_RELEASE,
        "facet": title.facet.as_str(),
        "client_id": "client-1",
        "client_name": "Fixture client",
        "client_type": "sabnzbd",
        "state": "downloading",
        "progress_percent": 40,
        "size_bytes": 1_000,
        "remaining_seconds": 60,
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

fn history_ids(page: &Value) -> HashMap<(String, String), i64> {
    page["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| {
            (
                (
                    record["eventType"].as_str().unwrap().to_owned(),
                    record["downloadId"].as_str().unwrap().to_owned(),
                ),
                id(record),
            )
        })
        .collect()
}

/// A series with a grab and its import, a movie grab, a grab in a second
/// series library, and an import from a download Scryer did not submit; the
/// series' grab is in the client's queue.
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

    grab(&context, DL_EP1, &series, "sab-ep1", EP1_RELEASE).await;
    import(&context, "art-ep1", DL_EP1, "sab-ep1", &series).await;
    grab(
        &context,
        DL_MOVIE,
        &movie,
        "sab-movie",
        "Quiet.Harbour.2024.2160p-GRP",
    )
    .await;
    grab(
        &context,
        DL_OTHER,
        &other,
        "sab-other",
        "Hollow.Pine.S01E01.720p-GRP",
    )
    .await;
    exec(
        &context,
        &format!(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ('{DL_FOREIGN}', 'foreign_observation', '2024-01-02T10:00:00Z')"
        ),
    )
    .await;
    import(&context, "art-foreign", DL_FOREIGN, "foreign-job", &series).await;

    let mut sync = context.download_queue_snapshot.subscribe();
    let before = sync.borrow_and_update().revision;
    context
        .download_queue_snapshot
        .stage_success(vec![queue_item("sab-ep1", &series)])
        .await;
    sync.wait_for(|sync| sync.revision > before).await.unwrap();

    let on_disk = context.app_data_dir.path().join("Paper Lantern S01E01.mkv");
    std::fs::write(&on_disk, MEDIA).unwrap();

    let router = test_router(&context);
    let (_, sonarr) = get(&router, &key, "/compat/sonarr/api/v3/history?pageSize=100").await;
    let (_, radarr) = get(&router, &key, "/compat/radarr/api/v3/history?pageSize=100").await;
    let (_, episodes) = get(
        &router,
        &key,
        &format!(
            "/compat/sonarr/api/v3/episode?seriesId={}",
            arr_title_id(&router, &key, "series", "Paper Lantern").await
        ),
    )
    .await;
    let episode_arr_id = id(&episodes[0]);
    let _ = e1;
    Fixture {
        context,
        admin,
        key,
        router,
        shows,
        other_shows,
        series,
        movie,
        sonarr: history_ids(&sonarr),
        radarr: history_ids(&radarr),
        episode_arr_id,
        on_disk,
    }
}

async fn arr_title_id(router: &Router, key: &str, kind: &str, name: &str) -> i64 {
    let flavor = if kind == "series" { "sonarr" } else { "radarr" };
    let (_, list) = get(router, key, &format!("/compat/{flavor}/api/v3/{kind}")).await;
    list.as_array()
        .unwrap()
        .iter()
        .find(|row| row["title"] == name)
        .map(id)
        .unwrap()
}

async fn post(router: &Router, key: &str, uri: &str, body: Option<&str>) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method("POST")
        .uri(uri)
        .header("X-Api-Key", key);
    if body.is_some() {
        request = request.header("Content-Type", "application/json");
    }
    let response = router
        .clone()
        .oneshot(
            request
                .body(body.map_or_else(Body::empty, |body| Body::from(body.to_owned())))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 4_000_000).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

impl Fixture {
    fn sonarr_id(&self, event: &str, download: &str) -> i64 {
        self.sonarr[&(event.to_owned(), download.to_owned())]
    }

    fn radarr_id(&self, event: &str, download: &str) -> i64 {
        self.radarr[&(event.to_owned(), download.to_owned())]
    }

    async fn mark(&self, flavor: &str, arr_id: impl std::fmt::Display) -> (StatusCode, Value) {
        post(
            &self.router,
            &self.key,
            &format!("/compat/{flavor}/api/v3/history/failed/{arr_id}"),
            None,
        )
        .await
    }

    /// Every blocklist row as `title|release|normalized|indexer|hash`.
    async fn blocklist(&self) -> Vec<String> {
        sqlx::query_scalar::<_, String>(
            "SELECT title_id || '|' || COALESCE(release_name, '') || '|'
                    || normalized_release_name || '|' || indexer_id || '|'
                    || COALESCE(info_hash, '')
               FROM blocklist ORDER BY title_id, normalized_release_name",
        )
        .fetch_all(&self.context.db.pool)
        .await
        .unwrap()
    }

    /// What marking failed must leave alone: downloads, submissions, imports,
    /// wanted scope, workflow operations (search runs), release attempts,
    /// domain events and media files.
    async fn untouched_state(&self) -> Vec<Option<String>> {
        let mut state = Vec::new();
        for sql in [
            "SELECT group_concat(id || '|' || origin || '|' || COALESCE(terminal_at, ''), ';')
               FROM (SELECT * FROM downloads ORDER BY id)",
            "SELECT group_concat(id || '|' || title_id || '|' || download_client_item_id || '|'
                    || COALESCE(tracked_state, '') || '|' || COALESCE(tracked_state_at, '')
                    || '|' || COALESCE(source_title, ''), ';')
               FROM (SELECT * FROM download_submissions ORDER BY id)",
            "SELECT group_concat(id || '|' || result || '|' || canonical_download_id, ';')
               FROM (SELECT * FROM download_import_artifacts ORDER BY id)",
            "SELECT CAST(COUNT(*) AS TEXT) FROM wanted_items",
            "SELECT CAST(COUNT(*) AS TEXT) FROM workflow_operations",
            "SELECT CAST(COUNT(*) AS TEXT) FROM release_download_attempts",
            "SELECT CAST(COUNT(*) AS TEXT) FROM domain_events",
            "SELECT CAST(COUNT(*) AS TEXT) FROM media_files",
        ] {
            state.push(scalar(&self.context, sql).await);
        }
        state
    }

    fn series_scope(&self) -> ArrCompatScope {
        ArrCompatScope {
            library_ids: [self.shows.id.clone()].into_iter().collect(),
            facets: vec![MediaFacet::Series],
        }
    }
}

fn ep1_entry(fixture: &Fixture) -> String {
    format!(
        "{}|{EP1_RELEASE}|{}|indexer-a|",
        fixture.series.id,
        EP1_RELEASE.to_ascii_lowercase()
    )
}

#[tokio::test]
async fn marking_a_grab_failed_blocklists_its_release_and_nothing_else() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let state = fixture.untouched_state().await;
        let queue_revision = fixture
            .context
            .download_queue_snapshot
            .subscribe()
            .borrow()
            .revision;
        let (_, queue) = get(&fixture.router, &fixture.key, "/compat/sonarr/api/v3/queue").await;
        let (_, history) = get(
            &fixture.router,
            &fixture.key,
            "/compat/sonarr/api/v3/history?pageSize=100",
        )
        .await;
        let grab_id = fixture.sonarr_id("grabbed", "sab-ep1");

        // No body at all.
        let (status, body) = fixture.mark("sonarr", grab_id).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body, json!({}));
        assert_eq!(fixture.blocklist().await, vec![ep1_entry(&fixture)]);

        assert_eq!(fixture.untouched_state().await, state);
        assert_eq!(
            fixture
                .context
                .download_queue_snapshot
                .subscribe()
                .borrow()
                .revision,
            queue_revision
        );
        let (_, queue_after) =
            get(&fixture.router, &fixture.key, "/compat/sonarr/api/v3/queue").await;
        assert_eq!(queue_after, queue);
        // No downloadFailed record is written for it.
        let (_, history_after) = get(
            &fixture.router,
            &fixture.key,
            "/compat/sonarr/api/v3/history?pageSize=100",
        )
        .await;
        assert_eq!(history_after, history);
        assert_eq!(std::fs::read(&fixture.on_disk).unwrap(), MEDIA);

        // A repeat with a `{}` body or an empty one answers the same and
        // writes nothing.
        for body in [Some("{}"), Some("")] {
            let (status, answer) = post(
                &fixture.router,
                &fixture.key,
                &format!("/compat/sonarr/api/v3/history/failed/{grab_id}"),
                body,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body:?}: {answer}");
            assert_eq!(answer, json!({}));
        }
        assert_eq!(fixture.blocklist().await, vec![ep1_entry(&fixture)]);
        // A repeat only reads: it finishes while the single writer is held,
        // which any write would wait on.
        let held = fixture.context.db.writer_gate.clone().lock_owned().await;
        let repeat = tokio::time::timeout(
            Duration::from_secs(60),
            fixture.context.app.arr_compat_mark_history_failed(
                &fixture.admin,
                grab_id,
                &fixture.series_scope(),
            ),
        )
        .await
        .expect("a repeat must not wait for the writer")
        .unwrap();
        drop(held);
        assert!(repeat);
        assert_eq!(fixture.untouched_state().await, state);
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn an_import_record_acts_on_the_grab_of_its_download() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let import_id = fixture.sonarr_id("downloadFolderImported", "sab-ep1");
        let (status, body) = fixture.mark("sonarr", import_id).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(fixture.blocklist().await, vec![ep1_entry(&fixture)]);
        // The grab itself then finds its release already blocked.
        let (status, _) = fixture
            .mark("sonarr", fixture.sonarr_id("grabbed", "sab-ep1"))
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(fixture.blocklist().await, vec![ep1_entry(&fixture)]);

        // Radarr marks a movie's grab the same way.
        let (status, body) = fixture
            .mark("radarr", fixture.radarr_id("grabbed", "sab-movie"))
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let entries = fixture.blocklist().await;
        assert_eq!(entries.len(), 2);
        assert!(
            entries.contains(&format!(
                "{}|Quiet.Harbour.2024.2160p-GRP|quiet.harbour.2024.2160p-grp|indexer-a|",
                fixture.movie.id
            )),
            "{entries:?}"
        );
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn ids_this_endpoint_may_not_read_are_not_found() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let grab_id = fixture.sonarr_id("grabbed", "sab-ep1");
        let movie_grab = fixture.radarr_id("grabbed", "sab-movie");
        for (flavor, arr_id) in [
            ("sonarr", "999999".to_owned()),
            ("sonarr", "0".to_owned()),
            ("sonarr", "not-a-number".to_owned()),
            // An id of another kind.
            ("sonarr", fixture.episode_arr_id.to_string()),
            // The other flavour's records.
            ("radarr", grab_id.to_string()),
            ("sonarr", movie_grab.to_string()),
        ] {
            let (status, body) = fixture.mark(flavor, &arr_id).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{flavor} {arr_id}: {body}");
            assert_eq!(body, json!({ "message": "NotFound" }));
        }
        // A library endpoint reads only its own library's records.
        let other_grab = fixture.sonarr_id("grabbed", "sab-other");
        let (status, _) = post(
            &fixture.router,
            &fixture.key,
            &format!(
                "/compat/sonarr/library/{}/api/v3/history/failed/{other_grab}",
                fixture.shows.id
            ),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, body) = post(
            &fixture.router,
            &fixture.key,
            &format!(
                "/compat/sonarr/library/{}/api/v3/history/failed/{other_grab}",
                fixture.other_shows.id
            ),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");

        // A caller without a valid key learns nothing.
        let (status, _) = post(
            &fixture.router,
            "not-a-key",
            &format!("/compat/sonarr/api/v3/history/failed/{grab_id}"),
            None,
        )
        .await;
        assert!(status.is_client_error(), "{status}");
        assert_ne!(status, StatusCode::NOT_FOUND);
        assert_ne!(status, StatusCode::OK);
        let entries = fixture.blocklist().await;
        assert_eq!(
            entries.len(),
            1,
            "only the second library's grab: {entries:?}"
        );
        assert!(
            !entries
                .iter()
                .any(|entry| entry.starts_with(&fixture.series.id))
        );
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

#[tokio::test]
async fn a_record_without_a_scryer_grab_is_refused() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let foreign = fixture.sonarr_id("downloadFolderImported", "foreign-job");
        let (status, body) = fixture.mark("sonarr", foreign).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(
            body[0]["errorCode"],
            refusal::ArrCompatRefusal::HistoryNoGrab.code()
        );
        assert!(fixture.blocklist().await.is_empty());

        // A grab whose submission has since gone is refused the same way
        // through its import.
        exec(
            &fixture.context,
            &format!("DELETE FROM download_submissions WHERE id = '{DL_EP1}'"),
        )
        .await;
        let import_id = fixture.sonarr_id("downloadFolderImported", "sab-ep1");
        let (status, body) = fixture.mark("sonarr", import_id).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(
            body[0]["errorCode"],
            refusal::ArrCompatRefusal::HistoryNoGrab.code()
        );
        // The grab record itself is gone with its submission.
        let (status, _) = fixture
            .mark("sonarr", fixture.sonarr_id("grabbed", "sab-ep1"))
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(fixture.blocklist().await.is_empty());
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}

async fn user_key(fixture: &Fixture, name: &str, permissions: &[LibraryPermission]) -> String {
    let user = fixture
        .context
        .app
        .create_user(
            &fixture.admin,
            name.into(),
            format!("{name}-password"),
            scryer_domain::AppPermissionMask::NONE,
            vec![LibraryGrant {
                user_id: String::new(),
                library_id: fixture.shows.id.clone(),
                permissions: LibraryPermissionMask::from_permissions(permissions.iter().copied()),
            }],
        )
        .await
        .unwrap();
    api_key(&fixture.context, &user).await
}

#[tokio::test]
async fn marking_failed_needs_resolve_imports_and_manage_titles() {
    tokio::time::timeout(BOUND, async {
        let fixture = fixture().await;
        let grab_id = fixture.sonarr_id("grabbed", "sab-ep1");
        let uri = format!("/compat/sonarr/api/v3/history/failed/{grab_id}");
        for (name, permissions) in [
            (
                "history-manager",
                &[LibraryPermission::View, LibraryPermission::ManageTitles][..],
            ),
            (
                "history-resolver",
                &[LibraryPermission::View, LibraryPermission::ResolveImports][..],
            ),
        ] {
            let key = user_key(&fixture, name, permissions).await;
            let (status, body) = post(&fixture.router, &key, &uri, None).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{name}: {body}");
            assert_eq!(
                body["reason"],
                // The key holds what its owner holds, so the refusal names the key.
                scryer_application::error_reasons::api_keys::OUTSIDE_KEY_PERMISSIONS
            );
        }
        assert!(fixture.blocklist().await.is_empty());

        let key = user_key(
            &fixture,
            "history-repairer",
            &[
                LibraryPermission::View,
                LibraryPermission::ManageTitles,
                LibraryPermission::ResolveImports,
            ],
        )
        .await;
        let (status, body) = post(&fixture.router, &key, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(fixture.blocklist().await, vec![ep1_entry(&fixture)]);
        drop(fixture.context);
    })
    .await
    .expect("bounded");
}
