//! `finalizeExternalImport` accepts the apply as a tracked background session.
//!
//! The apply walks every warmed title (and, for Sonarr, every episode of every
//! series) and rewrites the monitored-status snapshot, which for a real catalog
//! runs far past the GraphQL execution timeout. These tests pin the contract the
//! Summary step depends on: the mutation answers immediately, progress advances
//! through the same warmup session/status machinery the warmup uses, a failure
//! is durable and readable, and a failed apply can be re-run.

use std::sync::Arc;

use super::*;
use graphql_turbo::Variables;

use scryer_application::external_import::{ArrMovie, ArrRootFolder, ArrSourceFile};
use scryer_application::{
    ArrFileEvidence, ArrFileOrigin, ExternalImportArrSourceKind,
    ExternalImportArrSourceWarmupResult, ExternalImportMonitorSnapshotChunk,
    ExternalImportMonitorSnapshotEntryKind, ExternalImportMonitorSnapshotRepository,
    ExternalImportMonitorWarmupPhase, ExternalImportMonitorWarmupStatus,
};

const ARR_ROOT: &str = "/arr-data/films";
const SCRYER_ROOT: &str = "/scryer-data/films";
const SOURCE_KEY: &str = "radarr@films-fixture";

const FINALIZE: &str = r#"
mutation Finalize($input: FinalizeExternalImportInput!) {
  finalizeExternalImport(input: $input) {
    monitorWarmupSessionId
    finalizeSessionId
    progress {
      sessionId
      status
      phase
      snapshotBuildTotalKnown
      snapshotBuildProgress { total completed failed }
      errorMessage
    }
  }
}
"#;

const WARMUP_STATUS: &str = r#"
query WarmupStatus($sessionId: ID!) {
  externalImportWarmupStatus(sessionId: $sessionId) {
    sessionId
    status
    phase
    snapshotBuildProgress { total completed failed }
    errorMessage
  }
}
"#;

async fn schema_exec(ctx: &TestContext, query: &str, variables: Value, user: &User) -> Value {
    let request = graphql_turbo::Request::new(query)
        .variables(Variables::from_json(variables))
        .data(user.clone());
    let response = ctx.schema.execute(request).await;
    serde_json::to_value(&response).expect("serialize gql response")
}

async fn create_admin(ctx: &TestContext, username: &str) -> User {
    ctx.users
        .create(User::new_admin(username), Default::default())
        .await
        .expect("test admin should create")
}

/// Point the default movie library at the Scryer-host root the mapping uses.
async fn configure_movie_library(ctx: &TestContext) -> String {
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let library = ctx
        .libraries
        .get_by_id(&library_id)
        .await
        .expect("lookup default movie library")
        .expect("default movie library exists");
    ctx.libraries
        .update(
            &library_id,
            library.name,
            library.slug,
            vec![LibraryRootDraft {
                id: None,
                path: SCRYER_ROOT.to_string(),
                is_default: true,
            }],
        )
        .await
        .expect("configure default movie library root");
    library_id
}

fn fixture_movie(id: i64, slug: &str, root_folder_path: &str) -> ArrMovie {
    ArrMovie {
        title: None,
        id,
        root_folder_path: root_folder_path.to_string(),
        path: Some(format!("{root_folder_path}/{slug}")),
        file_path: Some(format!("{root_folder_path}/{slug}/{slug}.mkv")),
        file_evidence: None,
        tmdb_id: Some(format!("90{id}")),
        imdb_id: None,
        monitored: true,
        quality_profile_id: None,
        minimum_availability: None,
        original_language: None,
        tags: Vec::new(),
    }
}

/// Release identity survives the first scan while probed media properties replace Arr's claims.
#[tokio::test]
async fn radarr_file_evidence_survives_warmup_finalize_and_mapped_library_scan() {
    tokio::time::timeout(
        std::time::Duration::from_mins(2),
        migrate_renamed_radarr_movie(false),
    )
    .await
    .expect("Arr migration completed within the test bound");
}

#[tokio::test]
async fn radarr_file_evidence_enriches_a_previously_scanned_movie() {
    tokio::time::timeout(
        std::time::Duration::from_mins(2),
        migrate_renamed_radarr_movie(true),
    )
    .await
    .unwrap();
}

async fn migrate_renamed_radarr_movie(scan_first: bool) {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = create_admin(&ctx, "file-evidence-admin").await;
    let root = tempfile::tempdir().expect("library root");
    let root_path = root.path().to_str().unwrap();
    set_default_library_root_path(&ctx, "MOVIE", root_path).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let title = create_catalog_title(
        &ctx,
        "Harbor Lantern",
        MediaFacet::Movie,
        vec![ExternalId::new("tmdb", "901")],
        vec![],
        false,
    )
    .await;
    let folder = root.path().join("Harbor Lantern (2024)");
    std::fs::create_dir(&folder).unwrap();
    let video = include_bytes!("../../../../tests/fixtures/import/h264_1080p_aac.mkv");
    std::fs::write(folder.join("Harbor Lantern.mkv"), video).unwrap();
    let size = video.len();
    std::fs::write(
        folder.join("movie.nfo"),
        r#"<movie><title>Harbor Lantern</title><tmdbid>901</tmdbid><year>2024</year></movie>"#,
    )
    .unwrap();

    let previous = if scan_first {
        assert_eq!(
            scan_mapped_library(&ctx, &admin, &library_id, Value::Null)
                .await
                .arr_files_direct,
            0
        );
        let mut files = ctx
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap();
        assert_eq!(files.len(), 1);
        let file = files.pop().unwrap();
        assert!(file.arr_file_evidence.is_none());
        Some(file)
    } else {
        None
    };
    let server = wiremock::MockServer::start().await;
    let release =
        "Harbor.Lantern.2024.Extended.Cut.2160p.UHD.BluRay.REMUX.DV.TrueHD.Atmos-OpalJetFixture";
    for (endpoint, body) in [
        ("/api", json!({"current":"v3"})),
        (
            "/api/v3/system/status",
            json!({"appName":"Radarr","version":"6.4.4"}),
        ),
        ("/api/v3/rootfolder", json!([{"id":1,"path":ARR_ROOT}])),
        (
            "/api/v3/movie",
            json!([{
                "id": 11, "tmdbId": 901, "rootFolderPath": ARR_ROOT,
                "path": format!("{ARR_ROOT}/Harbor Lantern (2024)"), "monitored":false,
                "hasFile": true, "movieFileId": 17,
                "movieFile": {"id":17, "movieId":11, "size":size,
                    "relativePath":"Harbor Lantern.mkv", "sceneName":release,
                    "releaseGroup":"OpalJetFixture",
                    "quality":{"quality":{"id":31,"name":"Remux-2160p","source":"bluray","resolution":2160,"modifier":"remux"}},
                    "mediaInfo":{"videoDynamicRangeType":"DV HDR10","resolution":"3840x2160",
                        "audioCodec":"TrueHD Atmos","audioChannels":7.1}
                }
            }]),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(&server)
            .await;
    }
    scan_warmed_library(
        &ctx,
        &admin,
        &server,
        "RADARR",
        "MOVIE",
        &library_id,
        root_path,
    )
    .await;
    let files = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap();
    let [file] = files.as_slice() else {
        panic!("expected one new catalogued file")
    };
    assert_eq!(file.video_height, Some(1080));
    assert!(
        file.audio_codec
            .as_deref()
            .is_some_and(|codec| codec.eq_ignore_ascii_case("aac"))
    );
    assert!(
        file.video_hdr_format
            .as_deref()
            .is_none_or(|hdr| !hdr.contains("Dolby Vision"))
    );
    if let Some(previous) = previous {
        assert_eq!(file.id, previous.id);
        assert_eq!(file.role, previous.role);
        assert_eq!(file.scene_name, previous.scene_name);
        let evidence = file.arr_file_evidence.as_deref().unwrap();
        assert_eq!(evidence.atmos, None);
        assert_eq!(evidence.media.video_height, None);
    } else {
        assert_eq!(file.scene_name.as_deref(), Some(release));
        assert_eq!(file.role, scryer_application::MediaFileRole::Additional);
    }
    assert_eq!(file.release_group.as_deref(), Some("OpalJetFixture"));
    assert_eq!(file.edition.as_deref(), Some("Extended Cut"));
    assert_eq!(
        file.arr_file_evidence.as_ref().unwrap().is_remux,
        Some(true)
    );
}

#[tokio::test]
async fn sonarr_file_evidence_survives_warmup_and_links_a_renamed_pack() {
    tokio::time::timeout(
        std::time::Duration::from_mins(2),
        migrate_renamed_sonarr_pack(),
    )
    .await
    .expect("Sonarr migration completed within the test bound");
}

async fn migrate_renamed_sonarr_pack() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = create_admin(&ctx, "series-evidence-admin").await;
    let root = tempfile::tempdir().unwrap();
    let name = "Beacon Crossing";
    let (title, season) = create_series_scan_title(&ctx, root.path(), name, vec![]).await;
    ctx.titles
        .replace_match_state(&title.id, vec![ExternalId::new("tvdb", "842")])
        .await
        .unwrap();
    ctx.titles
        .update_title_hydrated_metadata(
            &title.id,
            scryer_application::TitleMetadataUpdate {
                metadata_language: Some("eng".into()),
                metadata_fetched_at: Some(Utc::now().to_rfc3339()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let first = create_series_scan_episode(&ctx, &title, &season, "1", "1", "S01E01").await;
    let second = create_series_scan_episode(&ctx, &title, &season, "1", "2", "S01E02").await;
    let dir = root.path().join(name).join("Season 01");
    std::fs::create_dir_all(&dir).unwrap();
    let video = include_bytes!("../../../../tests/fixtures/import/h264_1080p_aac.mkv");
    std::fs::write(dir.join("Beacon.S01E01.mkv"), video).unwrap();
    let server = wiremock::MockServer::start().await;
    let scene = "Beacon.Crossing.S01E01E02.2160p.BluRay.REMUX-OpalJetFixture";
    let source_file = json!({"id": 71, "seriesId": 32, "relativePath":"Season 01/Beacon.S01E01.mkv",
        "size":video.len(), "sceneName":scene, "releaseGroup":"OpalJetFixture",
        "quality":{"quality":{"source":"blurayRaw","resolution":2160}}});
    let episodes = [1, 2].map(|n| {
        json!({"id":100+n, "seriesId":32,"seasonNumber":1,
        "episodeNumber":n,"hasFile":true, "episodeFileId":71, "episodeFile":source_file})
    });
    for (endpoint, response) in [
        ("/api", json!({"current":"v3"})),
        (
            "/api/v3/system/status",
            json!({"appName":"Sonarr","version":"4.0.16"}),
        ),
        ("/api/v3/rootfolder", json!([{"id":1,"path":ARR_ROOT}])),
        (
            "/api/v3/series",
            json!([{"id":32,"tvdbId":842,"rootFolderPath":ARR_ROOT,
            "path":format!("{ARR_ROOT}/{name}"),"seasons":[{"seasonNumber":1,"monitored":true}]}]),
        ),
        ("/api/v3/episode", json!(episodes)),
    ] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(response))
            .mount(&server)
            .await;
    }
    scan_warmed_library(
        &ctx,
        &admin,
        &server,
        "SONARR",
        "SERIES",
        &title.library_id,
        root.path().to_str().unwrap(),
    )
    .await;
    let files = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap();
    let file = files.first().expect("adopted Sonarr pack");
    assert!(files.iter().all(|row| row.id == file.id));
    assert_eq!(file.scene_name.as_deref(), Some(scene));
    assert_eq!(
        file.arr_file_evidence.as_ref().unwrap().is_remux,
        Some(true)
    );
    let ids = ctx
        .media_files
        .score_evaluation_episode_ids(file)
        .await
        .unwrap();
    assert_eq!(
        ids.into_iter().collect::<std::collections::BTreeSet<_>>(),
        [first.id, second.id].into_iter().collect()
    );
}

async fn scan_warmed_library(
    ctx: &TestContext,
    admin: &User,
    server: &wiremock::MockServer,
    kind: &str,
    facet: &str,
    library_id: &str,
    root_path: &str,
) {
    let started = schema_exec(
        ctx,
        include_str!(
            "../../../../skills/scryer-migrate-from-arr/operations/StartArrSourceWarmup.graphql"
        ),
        json!({"input":{"kind":kind,"connection":{"baseUrl":server.uri(),"apiKey":"fixture-key"}}}),
        admin,
    )
    .await;
    assert_no_errors(&started);
    let session = started["data"]["startExternalImportArrSourceWarmup"]["sessionId"]
        .as_str()
        .unwrap();
    let mut states = ctx
        .app
        .subscribe_external_import_monitor_warmup_progress(admin, session)
        .await
        .unwrap();
    let done = states
        .wait_for(|s| s.status.is_terminal())
        .await
        .unwrap()
        .clone();
    assert_eq!(
        done.status,
        ExternalImportMonitorWarmupStatus::Completed,
        "{done:?}"
    );
    let source = ctx
        .app
        .external_import_arr_source_warmup_result(admin, session)
        .await
        .unwrap();
    assert_eq!(source.file_evidence_direct, 1);
    assert!(
        !source.file_evidence_partial,
        "{:?}",
        source.signal_warnings
    );

    let mut input = finalize_input(session, library_id);
    input["input"]["mappings"][0]["kind"] = json!(kind);
    input["input"]["mappings"][0]["facet"] = json!(facet);
    input["input"]["mappings"][0]["scryerRootPath"] = json!(root_path);
    input["input"]["mappings"][0]["sourceKey"] = json!(source.source_key);
    let finalized = schema_exec(ctx, FINALIZE, input, admin).await;
    assert_no_errors(&finalized);
    let apply = &finalized["data"]["finalizeExternalImport"];
    let settled =
        await_settled_apply(ctx, admin, apply["finalizeSessionId"].as_str().unwrap()).await;
    assert_eq!(settled["status"], "COMPLETED", "{settled}");
    let summary = scan_mapped_library(
        ctx,
        admin,
        library_id,
        apply["monitorWarmupSessionId"].clone(),
    )
    .await;
    assert_eq!(summary.arr_files_direct, 1, "{summary:?}");
}

async fn scan_mapped_library(
    ctx: &TestContext,
    admin: &User,
    library_id: &str,
    warmup: Value,
) -> scryer_application::LibraryScanSummary {
    let scan = schema_exec(
        ctx,
        include_str!("../../../../skills/scryer-migrate-from-arr/operations/ScanLibrary.graphql"),
        json!({"input":{"libraryId":library_id,"importWarmupSessionId":warmup}}),
        admin,
    )
    .await;
    assert_no_errors(&scan);
    let id = scan["data"]["scanLibrary"]["sessionId"].as_str().unwrap();
    crate::common::wait_until("mapped Arr scan", || async {
        ctx.app
            .library_scan_session(admin, id)
            .await
            .unwrap()
            .is_some_and(|s| s.status.is_terminal())
    })
    .await;
    let session = ctx
        .app
        .library_scan_session(admin, id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        session.status,
        scryer_application::LibraryScanStatus::Completed,
        "{session:?}"
    );
    session.summary.unwrap()
}

/// Seed a completed Radarr warmup session holding `movies` in its snapshot.
async fn seed_completed_radarr_warmup(
    ctx: &TestContext,
    actor: &User,
    movies: &[ArrMovie],
) -> String {
    // Mirrors the real flow: the one-shot stale-chunk sweep runs when a warmup
    // starts, before any snapshot chunk is written.
    ctx.app
        .maintain_external_import_arr_source_sessions(actor)
        .await
        .expect("maintain import sessions");
    let begin = ctx
        .app
        .begin_external_import_monitor_warmup(actor, "arr-source=films-fixture")
        .await
        .expect("begin warmup session");
    let session_id = begin.snapshot.session_id.clone();

    ctx.app
        .set_external_import_arr_source_warmup_result(
            &session_id,
            ExternalImportArrSourceWarmupResult {
                source_key: SOURCE_KEY.to_string(),
                kind: ExternalImportArrSourceKind::Radarr,
                base_url: "http://films-fixture.invalid".to_string(),
                version: Some("5.0.0".to_string()),
                root_folders: vec![ArrRootFolder {
                    id: 1,
                    path: ARR_ROOT.to_string(),
                }],
                title_root_paths: vec![ARR_ROOT.to_string()],
                naming_config: None,
                media_management_config: None,
                metadata_providers: Vec::new(),
                quality_profiles: Vec::new(),
                signal_warnings: Vec::new(),
                file_evidence_direct: 0,
                file_evidence_from_history: 0,
                file_evidence_partial: false,
                download_clients: Vec::new(),
                indexers: Vec::new(),
            },
        )
        .await;

    write_source_snapshot(ctx, actor, &session_id, movies).await;

    let mut snapshot = begin.snapshot.clone();
    snapshot.status = ExternalImportMonitorWarmupStatus::Completed;
    snapshot.phase = ExternalImportMonitorWarmupPhase::Ready;
    snapshot.movies_total_known = true;
    snapshot.movies_progress.total = movies.len() as i32;
    snapshot.movies_progress.completed = movies.len() as i32;
    ctx.app
        .update_external_import_monitor_warmup_progress(&session_id, snapshot)
        .await;

    session_id
}

async fn write_source_snapshot(
    ctx: &TestContext,
    actor: &User,
    session_id: &str,
    movies: &[ArrMovie],
) {
    let payload_ndjson = movies
        .iter()
        .map(|movie| serde_json::to_string(movie).expect("serialize fixture movie"))
        .collect::<Vec<_>>()
        .join("\n");
    ctx.app
        .append_external_import_monitor_snapshot_chunk(
            actor,
            ExternalImportMonitorSnapshotChunk {
                session_id: session_id.to_string(),
                facet: MediaFacet::Movie,
                entry_kind: ExternalImportMonitorSnapshotEntryKind::Movie,
                chunk_index: 0,
                payload_ndjson,
                created_at: Utc::now().to_rfc3339(),
            },
        )
        .await
        .expect("append source snapshot chunk");
}

fn finalize_input(session_id: &str, library_id: &str) -> Value {
    json!({
        "input": {
            "sourceWarmupSessionIds": [session_id],
            "mappings": [{
                "sourceWarmupSessionId": session_id,
                "sourceKey": SOURCE_KEY,
                "kind": "RADARR",
                "arrRootPath": ARR_ROOT,
                "scryerRootPath": SCRYER_ROOT,
                "libraryId": library_id,
                "facet": "MOVIE"
            }]
        }
    })
}

async fn await_settled_apply(ctx: &TestContext, actor: &User, session_id: &str) -> Value {
    tokio::time::timeout(crate::common::WAIT_UNTIL_TIMEOUT, async {
        let mut progress = ctx
            .app
            .subscribe_external_import_monitor_warmup_progress(actor, session_id)
            .await
            .unwrap();
        progress
            .wait_for(|state| state.status.is_terminal())
            .await
            .unwrap();
        let body = schema_exec(
            ctx,
            WARMUP_STATUS,
            json!({ "sessionId": session_id }),
            actor,
        )
        .await;
        assert_no_errors(&body);
        body["data"]["externalImportWarmupStatus"].clone()
    })
    .await
    .expect("apply session should settle")
}

#[tokio::test]
async fn graphql_finalize_external_import_returns_before_the_apply_runs_and_reports_progress() {
    let ctx = TestContext::new().await;
    let admin = create_admin(&ctx, "finalize-async-admin").await;
    let library_id = configure_movie_library(&ctx).await;
    let movies = vec![
        fixture_movie(1, "harbor-lantern-2019", ARR_ROOT),
        fixture_movie(2, "paper-observatory-2021", ARR_ROOT),
        fixture_movie(3, "salt-cartographer-2022", ARR_ROOT),
    ];
    let source_session_id = seed_completed_radarr_warmup(&ctx, &admin, &movies).await;

    // Hold the apply guard so the spawned job cannot start. If finalize ran the
    // apply on the request future this mutation could never return.
    let apply_guard = ctx.app.acquire_external_import_apply_guard().await;

    let accepted = schema_exec(
        &ctx,
        FINALIZE,
        finalize_input(&source_session_id, &library_id),
        &admin,
    )
    .await;
    assert_no_errors(&accepted);
    let payload = &accepted["data"]["finalizeExternalImport"];
    assert_eq!(
        payload["monitorWarmupSessionId"],
        "external-import-monitor-apply"
    );
    let finalize_session_id = payload["finalizeSessionId"]
        .as_str()
        .expect("finalize session id")
        .to_string();
    assert_ne!(finalize_session_id, source_session_id);
    assert_eq!(payload["progress"]["status"], "RUNNING");
    assert_eq!(payload["progress"]["phase"], "BUILDING_SNAPSHOT");
    assert_eq!(payload["progress"]["snapshotBuildTotalKnown"], true);
    // The denominator comes from the warmed source's own title count.
    assert_eq!(payload["progress"]["snapshotBuildProgress"]["total"], 3);
    assert_eq!(payload["progress"]["snapshotBuildProgress"]["completed"], 0);

    // The source session is still intact while the apply is pending: it is only
    // consumed once the apply has fully landed.
    assert!(
        ctx.app
            .get_external_import_monitor_warmup_status(&admin, &source_session_id)
            .await
            .is_ok()
    );

    drop(apply_guard);

    let settled = await_settled_apply(&ctx, &admin, &finalize_session_id).await;
    assert_eq!(settled["status"], "COMPLETED", "settled: {settled}");
    assert_eq!(settled["phase"], "READY");
    assert_eq!(settled["snapshotBuildProgress"]["completed"], 3);
    assert_eq!(settled["snapshotBuildProgress"]["total"], 3);
    assert!(settled["errorMessage"].is_null());

    // The apply rewrote the per-library snapshot the hinted scan reads.
    let applied = ctx
        .app
        .list_external_import_monitor_snapshot_chunks_for_session(
            &admin,
            &scryer_application::external_import_monitor_apply_session_id_for_library(&library_id),
            MediaFacet::Movie,
            ExternalImportMonitorSnapshotEntryKind::Movie,
            None,
            32,
        )
        .await
        .expect("read applied snapshot chunks");
    let applied_lines = applied
        .iter()
        .flat_map(|chunk| chunk.payload_ndjson.lines())
        .filter(|line| !line.trim().is_empty())
        .count();
    assert_eq!(applied_lines, 3);

    // Consumed only after success.
    assert!(
        ctx.app
            .get_external_import_monitor_warmup_status(&admin, &source_session_id)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn graphql_finalize_external_import_reports_apply_failure_and_allows_a_re_run() {
    let ctx = TestContext::new().await;
    let admin = create_admin(&ctx, "finalize-async-retry-admin").await;
    let library_id = configure_movie_library(&ctx).await;

    // One entry sits under a root the mapping set does not cover. Validation
    // can't see it (it only knows the source's advertised roots), so the apply
    // is what fails — exactly the failure mode that used to vanish silently.
    let movies = vec![
        fixture_movie(1, "harbor-lantern-2019", ARR_ROOT),
        fixture_movie(2, "paper-observatory-2021", "/arr-data/stray"),
    ];
    let source_session_id = seed_completed_radarr_warmup(&ctx, &admin, &movies).await;

    let accepted = schema_exec(
        &ctx,
        FINALIZE,
        finalize_input(&source_session_id, &library_id),
        &admin,
    )
    .await;
    assert_no_errors(&accepted);
    let first_session_id = accepted["data"]["finalizeExternalImport"]["finalizeSessionId"]
        .as_str()
        .expect("finalize session id")
        .to_string();

    let failed = await_settled_apply(&ctx, &admin, &first_session_id).await;
    assert_eq!(failed["status"], "FAILED", "settled: {failed}");
    let message = failed["errorMessage"]
        .as_str()
        .expect("failed apply should carry an error message");
    assert!(
        message.contains("missing mapping for source"),
        "unexpected failure message: {message}"
    );

    // A failed apply keeps the warmed source, so the operator can fix and retry.
    assert!(
        ctx.app
            .get_external_import_monitor_warmup_status(&admin, &source_session_id)
            .await
            .is_ok()
    );

    // Re-stage the source with only mapped roots, then finalize again: the
    // second run must get its own session and must not wait on a stale guard.
    ctx.app
        .clear_external_import_monitor_snapshot_chunks_for_session(
            &admin,
            &source_session_id,
            MediaFacet::Movie,
        )
        .await
        .expect("clear source snapshot chunks");
    write_source_snapshot(
        &ctx,
        &admin,
        &source_session_id,
        &[fixture_movie(1, "harbor-lantern-2019", ARR_ROOT)],
    )
    .await;

    let retried = schema_exec(
        &ctx,
        FINALIZE,
        finalize_input(&source_session_id, &library_id),
        &admin,
    )
    .await;
    assert_no_errors(&retried);
    let second_session_id = retried["data"]["finalizeExternalImport"]["finalizeSessionId"]
        .as_str()
        .expect("second finalize session id")
        .to_string();
    assert_ne!(second_session_id, first_session_id);

    let settled = await_settled_apply(&ctx, &admin, &second_session_id).await;
    assert_eq!(settled["status"], "COMPLETED", "settled: {settled}");
}

struct PausedApplySnapshotStore {
    inner: Arc<dyn ExternalImportMonitorSnapshotRepository>,
    wrote_chunk: Arc<tokio::sync::Notify>,
    resume: Arc<tokio::sync::Notify>,
}

#[async_trait::async_trait]
impl ExternalImportMonitorSnapshotRepository for PausedApplySnapshotStore {
    async fn claim_external_import_monitor_snapshot(
        &self,
        session_id: &str,
        consumed_session_id: &str,
        facet: MediaFacet,
    ) -> scryer_application::AppResult<u64> {
        self.inner
            .claim_external_import_monitor_snapshot(session_id, consumed_session_id, facet)
            .await
    }

    async fn append_external_import_monitor_snapshot_chunk(
        &self,
        chunk: &ExternalImportMonitorSnapshotChunk,
    ) -> scryer_application::AppResult<()> {
        self.inner
            .append_external_import_monitor_snapshot_chunk(chunk)
            .await?;
        if scryer_application::is_external_import_monitor_apply_session_id(&chunk.session_id)
            && chunk.chunk_index == 0
        {
            self.wrote_chunk.notify_one();
            self.resume.notified().await;
        }
        Ok(())
    }

    async fn list_external_import_monitor_snapshot_chunk_batch(
        &self,
        session_id: &str,
        facet: MediaFacet,
        kind: ExternalImportMonitorSnapshotEntryKind,
        after: Option<i32>,
        limit: i32,
    ) -> scryer_application::AppResult<Vec<ExternalImportMonitorSnapshotChunk>> {
        self.inner
            .list_external_import_monitor_snapshot_chunk_batch(
                session_id, facet, kind, after, limit,
            )
            .await
    }

    async fn delete_external_import_monitor_snapshot_chunks(
        &self,
        session_id: &str,
        facet: MediaFacet,
    ) -> scryer_application::AppResult<()> {
        self.inner
            .delete_external_import_monitor_snapshot_chunks(session_id, facet)
            .await
    }

    async fn delete_external_import_monitor_snapshot_chunks_for_session_prefix(
        &self,
        prefix: &str,
        facet: MediaFacet,
    ) -> scryer_application::AppResult<()> {
        self.inner
            .delete_external_import_monitor_snapshot_chunks_for_session_prefix(prefix, facet)
            .await
    }

    async fn earliest_external_import_monitor_snapshot_chunk_time(
        &self,
        session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<Option<chrono::DateTime<Utc>>> {
        self.inner
            .earliest_external_import_monitor_snapshot_chunk_time(session_id, facet)
            .await
    }

    async fn has_external_import_monitor_snapshot_session_prefix(
        &self,
        prefix: &str,
    ) -> AppResult<bool> {
        self.inner
            .has_external_import_monitor_snapshot_session_prefix(prefix)
            .await
    }

    async fn delete_external_import_monitor_snapshot_chunks_without_title(
        &self,
        prefix: &str,
    ) -> AppResult<()> {
        self.inner
            .delete_external_import_monitor_snapshot_chunks_without_title(prefix)
            .await
    }

    async fn delete_external_import_monitor_snapshot_chunks_except_session_prefix(
        &self,
        prefix: &str,
    ) -> scryer_application::AppResult<()> {
        self.inner
            .delete_external_import_monitor_snapshot_chunks_except_session_prefix(prefix)
            .await
    }
}

#[tokio::test]
async fn graphql_canceled_external_import_finalize_clears_written_apply_chunks() {
    tokio::time::timeout(std::time::Duration::from_mins(2), async {
        let wrote_chunk = Arc::new(tokio::sync::Notify::new());
        let resume = Arc::new(tokio::sync::Notify::new());
        let paused = (wrote_chunk.clone(), resume.clone());
        let ctx = TestContext::new_with_import_snapshot_store(Box::new(move |inner| {
            Arc::new(PausedApplySnapshotStore {
                inner,
                wrote_chunk: paused.0,
                resume: paused.1,
            })
        }))
        .await;
        let admin = create_admin(&ctx, "cancel-finalize-admin").await;
        let library_id = configure_movie_library(&ctx).await;
        let mut movie = fixture_movie(1, "harbor-lantern-2019", ARR_ROOT);
        movie.file_evidence = Some(ArrSourceFile {
            id: 7,
            owner_id: movie.id,
            path: movie.file_path.clone(),
            relative_path: None,
            size_bytes: Some(128),
            facts: ArrFileEvidence {
                origin: ArrFileOrigin::Radarr,
                release_group: Some("HarborGroup".into()),
                ..Default::default()
            },
            details_loaded: true,
            history_enriched: false,
        });
        let source_session_id = seed_completed_radarr_warmup(&ctx, &admin, &[movie]).await;
        let accepted = schema_exec(
            &ctx,
            FINALIZE,
            finalize_input(&source_session_id, &library_id),
            &admin,
        )
        .await;
        assert_no_errors(&accepted);
        let session_id = accepted["data"]["finalizeExternalImport"]["finalizeSessionId"]
            .as_str()
            .expect("finalize session");
        wrote_chunk.notified().await;
        assert!(
            ctx.app
                .cancel_external_import_monitor_warmup(&admin, session_id)
                .await
                .unwrap()
        );
        resume.notify_one();
        // Cancellation status is immediate. The guard settles the job, including cleanup.
        let _finished = ctx.app.acquire_external_import_apply_guard().await;
        let settled = ctx
            .app
            .get_external_import_monitor_warmup_status(&admin, session_id)
            .await
            .expect("read settled apply");
        assert_eq!(settled.status, ExternalImportMonitorWarmupStatus::Canceled);
        let chunks = ctx
            .app
            .list_external_import_monitor_snapshot_chunks_for_session(
                &admin,
                &scryer_application::external_import_monitor_apply_session_id_for_library(
                    &library_id,
                ),
                MediaFacet::Movie,
                ExternalImportMonitorSnapshotEntryKind::Movie,
                None,
                32,
            )
            .await
            .expect("read canceled apply target");
        assert!(chunks.is_empty());
        assert!(
            ctx.app
                .get_external_import_monitor_warmup_status(&admin, &source_session_id)
                .await
                .is_ok()
        );
    })
    .await
    .expect("canceled apply settled");
}
