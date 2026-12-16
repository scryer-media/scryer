use super::*;

#[tokio::test]
async fn graphql_indexers_empty() {
    let ctx = TestContext::new().await;
    let body = gql(&ctx, "{ indexers { id name } }", json!({})).await;
    assert_no_errors(&body);
    assert!(body["data"]["indexers"].is_array());
}

#[tokio::test]
async fn graphql_download_client_configs_empty() {
    let ctx = TestContext::new().await;
    let body = gql(&ctx, "{ downloadClientConfigs { id name } }", json!({})).await;
    assert_no_errors(&body);
    assert!(body["data"]["downloadClientConfigs"].is_array());
}

#[tokio::test]
async fn graphql_runtime_browse_and_download_client_permissions() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let limited = ctx
        .app
        .create_user(
            &admin,
            "runtime_limited".to_string(),
            "limited-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create limited user");
    let manage_library = ctx
        .app
        .create_user(
            &admin,
            "runtime_manage_library".to_string(),
            "library-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![scryer_domain::LibraryGrant {
                user_id: String::new(),
                library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
                permissions: LibraryPermissionMask::from_permission(
                    LibraryPermission::ManageLibrary,
                ),
            }],
        )
        .await
        .expect("create manage-library user");
    let catalog_user = ctx
        .app
        .create_user(
            &admin,
            "runtime_catalog".to_string(),
            "catalog-pass1".to_string(),
            AppPermissionMask::from_permission(scryer_domain::AppPermission::ManageCatalogSettings),
            vec![],
        )
        .await
        .expect("create catalog user");
    let system_user = ctx
        .app
        .create_user(
            &admin,
            "runtime_system".to_string(),
            "system-pass1".to_string(),
            AppPermissionMask::from_permission(scryer_domain::AppPermission::ManageSystemSettings),
            vec![],
        )
        .await
        .expect("create system user");

    let runtime_body = schema_exec(
        &ctx,
        "{ runtimeInfo { runtimePathStyle } }",
        Some(limited.clone()),
    )
    .await;
    assert_no_errors(&runtime_body);
    assert!(
        matches!(
            runtime_body["data"]["runtimeInfo"]["runtimePathStyle"].as_str(),
            Some("UNIX") | Some("WINDOWS")
        ),
        "runtimeInfo should be readable by authenticated non-admin users"
    );

    let browse_path = serde_json::to_string(&std::env::current_dir().unwrap().to_string_lossy())
        .expect("serialize current dir path");
    let browse_query = format!("{{ browsePath(path: {browse_path}) {{ path }} }}");
    let browse_body = schema_exec(&ctx, &browse_query, Some(manage_library.clone())).await;
    assert_no_errors(&browse_body);
    assert!(browse_body["data"]["browsePath"].is_array());

    let relative_browse_body = schema_exec(
        &ctx,
        "{ browsePath(path: \"relative/path\") { path } }",
        Some(catalog_user.clone()),
    )
    .await;
    let (relative_message, relative_code) =
        first_graphql_error_message_and_code(&relative_browse_body);
    assert_eq!(relative_code, "VALIDATION_ERROR");
    assert!(relative_message.contains("Path must be absolute."));

    let browse_validation_root = tempfile::tempdir().expect("browse validation root");
    let missing_path = browse_validation_root.path().join("missing");
    let missing_path_string = missing_path.to_string_lossy().into_owned();
    let missing_path_json =
        serde_json::to_string(&missing_path_string).expect("serialize missing path");
    let missing_browse_query = format!("{{ browsePath(path: {missing_path_json}) {{ path }} }}");
    let missing_browse_body =
        schema_exec(&ctx, &missing_browse_query, Some(catalog_user.clone())).await;
    let (missing_message, missing_code) =
        first_graphql_error_message_and_code(&missing_browse_body);
    assert_eq!(missing_code, "VALIDATION_ERROR");
    assert!(missing_message.contains("Directory does not exist:"));
    let missing_error = missing_browse_body["errors"][0]
        .as_object()
        .expect("missing path graphql error");
    assert!(
        missing_error
            .get("extensions")
            .and_then(|extensions| extensions.get("errorId"))
            .is_none(),
        "missing browse path should not be masked as an internal error: {missing_browse_body}"
    );

    let file_path = browse_validation_root.path().join("not-a-directory.txt");
    std::fs::write(&file_path, b"not a directory").expect("write browse validation file");
    let file_path_string = file_path.to_string_lossy().into_owned();
    let file_path_json = serde_json::to_string(&file_path_string).expect("serialize file path");
    let file_browse_query = format!("{{ browsePath(path: {file_path_json}) {{ path }} }}");
    let file_browse_body = schema_exec(&ctx, &file_browse_query, Some(catalog_user.clone())).await;
    let (file_message, file_code) = first_graphql_error_message_and_code(&file_browse_body);
    assert_eq!(file_code, "VALIDATION_ERROR");
    assert!(file_message.contains("Path is not a directory:"));

    let browse_denied = schema_exec(&ctx, &browse_query, Some(limited)).await;
    assert!(
        browse_denied.get("errors").is_some(),
        "browsePath should reject users without library-settings access: {browse_denied}"
    );

    let configs_denied = schema_exec(
        &ctx,
        "{ downloadClientConfigs { id name } }",
        Some(manage_library),
    )
    .await;
    assert!(
        configs_denied.get("errors").is_some(),
        "downloadClientConfigs should reject ManageLibrary-only users: {configs_denied}"
    );

    let catalog_configs_body = schema_exec(
        &ctx,
        "{ downloadClientConfigs { id name } }",
        Some(catalog_user.clone()),
    )
    .await;
    assert_no_errors(&catalog_configs_body);
    assert!(catalog_configs_body["data"]["downloadClientConfigs"].is_array());

    let routing_bootstrap_body = schema_exec(
        &ctx,
        r#"
        query {
            downloadClientConfigs { id name }
            indexers { id name }
            downloadClientRouting(scope: MOVIE) { clientId category }
            indexerRouting(scope: MOVIE) { indexerId categories }
        }
        "#,
        Some(catalog_user),
    )
    .await;
    assert_no_errors(&routing_bootstrap_body);
    assert!(routing_bootstrap_body["data"]["downloadClientConfigs"].is_array());
    assert!(routing_bootstrap_body["data"]["indexers"].is_array());
    assert!(routing_bootstrap_body["data"]["downloadClientRouting"].is_array());
    assert!(routing_bootstrap_body["data"]["indexerRouting"].is_array());

    let configs_body = schema_exec(
        &ctx,
        "{ downloadClientConfigs { id name } }",
        Some(system_user),
    )
    .await;
    assert_no_errors(&configs_body);
    assert!(configs_body["data"]["downloadClientConfigs"].is_array());
}

// ---------------------------------------------------------------------------
// Wanted items
// ---------------------------------------------------------------------------

#[tokio::test]
async fn graphql_wanted_items_empty() {
    let ctx = TestContext::new().await;
    // `wantedItems` is the derived Missing/Upgrades view selected by
    // `wantedKind`; the state-row status/media-type filters were removed.
    let body = gql(
        &ctx,
        r#"query($wantedKind: WantedKindValue!) {
            wantedItems(wantedKind: $wantedKind) {
                items { id convergenceState indexersCovered indexersRouted recencyLane }
                totalCount
                hasMore
            }
        }"#,
        json!({ "wantedKind": "MISSING" }),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["wantedItems"]["totalCount"], 0,
        "should have no wanted items initially"
    );
    assert_eq!(body["data"]["wantedItems"]["hasMore"], false);
}

// ---------------------------------------------------------------------------
// Rule sets
// ---------------------------------------------------------------------------

#[tokio::test]
async fn graphql_rule_sets_empty() {
    let ctx = TestContext::new().await;
    let body = gql(&ctx, "{ ruleSets { id name } }", json!({})).await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["ruleSets"].as_array().unwrap().len(), 0);
}

// ---------------------------------------------------------------------------
// Import history
// ---------------------------------------------------------------------------

#[tokio::test]
async fn graphql_import_history_empty() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        "{ importHistory { id sourceTitle status } }",
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    assert!(body["data"]["importHistory"].is_array());
}

// ---------------------------------------------------------------------------
// Calendar
// ---------------------------------------------------------------------------

#[tokio::test]
async fn graphql_calendar_episodes() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"query($start: Date!, $end: Date!) {
            calendarEpisodes(startDate: $start, endDate: $end) {
                episodeTitle seasonNumber episodeNumber overview imageUrl titleBackgroundUrl
            }
        }"#,
        json!({ "start": "2024-01-01", "end": "2024-12-31" }),
    )
    .await;
    assert_no_errors(&body);
    assert!(body["data"]["calendarEpisodes"].is_array());
}

/// A movie on the calendar reads as missing until it holds a file, and as
/// available with that file's quality once it does.
#[tokio::test]
async fn graphql_calendar_movie_availability_follows_its_file() {
    let ctx = TestContext::new().await;
    let title_id = add_available_test_movie(&ctx, "Quillwater Crossing").await;
    let query = r#"query($start: Date!, $end: Date!) {
        calendarEpisodes(startDate: $start, endDate: $end) {
            id titleId monitored
            mediaAvailability { state primaryQualityLabel hasPrimaryFile problemState }
        }
    }"#;
    let range = json!({ "start": "2020-01-01", "end": "2020-12-31" });

    let body = gql(&ctx, query, range.clone()).await;
    assert_no_errors(&body);
    let events = body["data"]["calendarEpisodes"]
        .as_array()
        .expect("calendar events");
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0]["titleId"], title_id);
    let without_file = if events[0]["monitored"] == true {
        "MISSING"
    } else {
        "UNMONITORED"
    };
    assert_eq!(events[0]["mediaAvailability"]["state"], without_file);

    let file_id = scryer_application::MediaFileRepository::insert_media_file(
        &ctx.media_files,
        &scryer_application::InsertMediaFileInput {
            title_id: title_id.clone(),
            file_path: "/media/movies/Quillwater Crossing (2020)/Quillwater.Crossing.1080p.mkv"
                .to_string(),
            size_bytes: 4_096,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("insert the movie's file");

    // A file still waiting for its scan reads as one, as an episode's does.
    let body = gql(&ctx, query, range.clone()).await;
    assert_no_errors(&body);
    let event = &body["data"]["calendarEpisodes"][0];
    assert_eq!(event["id"], format!("movie:{title_id}"));
    assert_eq!(event["mediaAvailability"]["state"], "PENDING_SCAN");
    assert_eq!(
        event["mediaAvailability"]["hasPrimaryFile"], false,
        "a file waiting for its scan is not usable yet"
    );
    assert_eq!(event["mediaAvailability"]["problemState"], "PENDING_SCAN");

    scryer_application::MediaFileRepository::update_media_file_analysis(
        &ctx.media_files,
        &file_id,
        scryer_application::MediaFileAnalysis {
            video_width: Some(1920),
            ..Default::default()
        },
    )
    .await
    .expect("scan the movie's file");

    let body = gql(&ctx, query, range).await;
    assert_no_errors(&body);
    let event = &body["data"]["calendarEpisodes"][0];
    assert_eq!(event["mediaAvailability"]["state"], "AVAILABLE");
    assert_eq!(event["mediaAvailability"]["primaryQualityLabel"], "1080p");
    assert_eq!(event["mediaAvailability"]["hasPrimaryFile"], true);
    assert_eq!(
        event["mediaAvailability"]["problemState"],
        serde_json::Value::Null
    );
}

// ---------------------------------------------------------------------------
// Error cases
// ---------------------------------------------------------------------------

#[tokio::test]
async fn graphql_unknown_field_returns_error() {
    let ctx = TestContext::new().await;
    let body = gql(&ctx, "{ nonExistentField }", json!({})).await;
    assert!(
        body.get("errors").is_some(),
        "unknown field should return errors"
    );
}

#[tokio::test]
async fn graphql_invalid_mutation_input() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"mutation { addTitle(input: { name: "" }) { title { id } } }"#,
        json!({}),
    )
    .await;
    assert!(
        body.get("errors").is_some(),
        "invalid input should return errors"
    );
}

#[tokio::test]
async fn graphql_batch_request_not_supported_via_single() {
    let ctx = TestContext::new().await;
    // Verify single requests work (batch is handled at the middleware level)
    let body = gql(&ctx, "{ titles { items { id } } }", json!({})).await;
    assert_no_errors(&body);
}

// ── Title-less interactive search (spec 0002) ────────────────────────────

#[tokio::test]
async fn graphql_query_subject_interactive_search_starts_and_polls() {
    let ctx = TestContext::new().await;

    let start = gql(
        &ctx,
        r#"mutation($input: SearchReleasesInput!) {
            startInteractiveReleaseSearch(input: $input) {
                id
                state
                results { title indexerId grabs }
                indexers { indexerId name priority status resultCount elapsedMs failureReason }
            }
        }"#,
        json!({ "input": { "query": "paperman" } }),
    )
    .await;
    assert_no_errors(&start);
    let payload = &start["data"]["startInteractiveReleaseSearch"];
    assert_eq!(payload["state"], "RUNNING");
    let job_id = payload["id"].as_str().expect("job id").to_string();

    // No indexers are configured in the shared TestContext, so the job settles
    // almost immediately.
    let mut state = payload["state"].as_str().unwrap_or_default().to_string();
    let deadline = tokio::time::Instant::now() + crate::common::WAIT_UNTIL_TIMEOUT;
    while tokio::time::Instant::now() < deadline {
        let poll = gql(
            &ctx,
            r#"query($id: ID!) {
                interactiveReleaseSearch(id: $id) {
                    id
                    state
                    results { title indexerId grabs }
                    indexers { priority elapsedMs }
                }
            }"#,
            json!({ "id": job_id }),
        )
        .await;
        assert_no_errors(&poll);
        let job = &poll["data"]["interactiveReleaseSearch"];
        assert!(!job.is_null(), "job should be pollable: {poll}");
        state = job["state"].as_str().expect("state").to_string();
        if state != "RUNNING" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!(state, "COMPLETED");
}

#[tokio::test]
async fn graphql_candidate_token_mutation_refuses_a_release_outside_the_search() {
    let ctx = TestContext::new().await;
    let title_id = add_test_title(&ctx, "Token Round Trip", "MOVIE").await;

    let start = gql(
        &ctx,
        r#"mutation($input: SearchReleasesInput!) {
            startInteractiveReleaseSearch(input: $input) { id state }
        }"#,
        json!({ "input": { "query": "paperman" } }),
    )
    .await;
    assert_no_errors(&start);
    let job_id = start["data"]["startInteractiveReleaseSearch"]["id"]
        .as_str()
        .expect("job id")
        .to_string();

    let issued = gql(
        &ctx,
        r#"mutation($input: IssueInteractiveReleaseCandidateTokenInput!) {
            issueInteractiveReleaseCandidateToken(input: $input) {
                title
                candidateToken
                queueScope { __typename }
            }
        }"#,
        json!({
            "input": {
                "searchId": job_id,
                "downloadUrl": "https://example.invalid/not-in-this-search.nzb",
                "titleId": title_id,
            }
        }),
    )
    .await;
    let errors = issued["errors"]
        .as_array()
        .expect("expected graphql errors");
    assert!(
        errors[0]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("release is no longer in this search"),
        "unexpected error: {issued}"
    );
}

#[tokio::test]
async fn graphql_unlinked_grab_refuses_a_release_outside_the_search() {
    let ctx = TestContext::new().await;

    let start = gql(
        &ctx,
        r#"mutation($input: SearchReleasesInput!) {
            startInteractiveReleaseSearch(input: $input) { id state }
        }"#,
        json!({ "input": { "query": "paperman" } }),
    )
    .await;
    assert_no_errors(&start);
    let job_id = start["data"]["startInteractiveReleaseSearch"]["id"]
        .as_str()
        .expect("job id")
        .to_string();

    // The release lookup runs before the client is resolved, so a release the
    // operator never saw is refused whatever download client is named.
    let grabbed = gql(
        &ctx,
        r#"mutation($input: QueueUnlinkedReleaseInput!) {
            queueUnlinkedRelease(input: $input) { downloadId clientName sourceTitle }
        }"#,
        json!({
            "input": {
                "searchId": job_id,
                "downloadUrl": "https://example.invalid/not-in-this-search.nzb",
                "downloadClientId": "dc-unknown",
            }
        }),
    )
    .await;
    let errors = grabbed["errors"]
        .as_array()
        .expect("expected graphql errors");
    assert!(
        errors[0]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("release is no longer in this search"),
        "unexpected error: {grabbed}"
    );
}

/// A grab started as a background job answers at once with its job run, and
/// the job's outcome is the very error the direct mutation raises.
#[tokio::test]
async fn graphql_background_grab_reports_what_the_direct_grab_raises() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let mut events = ctx
        .app
        .subscribe_domain_event_sequences(&admin)
        .await
        .expect("subscribe to domain events");

    let start = gql(
        &ctx,
        r#"mutation($input: SearchReleasesInput!) {
            startInteractiveReleaseSearch(input: $input) { id state }
        }"#,
        json!({ "input": { "query": "paperman" } }),
    )
    .await;
    assert_no_errors(&start);
    let search_id = start["data"]["startInteractiveReleaseSearch"]["id"]
        .as_str()
        .expect("search id")
        .to_string();
    let grab_input = json!({
        "searchId": search_id,
        "downloadUrl": "https://example.invalid/not-in-this-search.nzb",
        "downloadClientId": "dc-unknown",
    });

    let direct = gql(
        &ctx,
        r#"mutation($input: QueueUnlinkedReleaseInput!) {
            queueUnlinkedRelease(input: $input) { downloadId }
        }"#,
        json!({ "input": grab_input }),
    )
    .await;
    let direct_error = &direct["errors"][0];
    assert!(direct_error["message"].is_string(), "{direct}");

    let started = gql(
        &ctx,
        r#"mutation($input: StartGrabInput!) {
            startGrab(input: $input) { jobRun { id jobKey triggerSource } }
        }"#,
        json!({ "input": { "unlinked": grab_input } }),
    )
    .await;
    assert_no_errors(&started);
    let job_run = &started["data"]["startGrab"]["jobRun"];
    assert_eq!(job_run["jobKey"], "RELEASE_GRAB");
    let run_id = job_run["id"].as_str().expect("run id").to_string();

    let finished = tokio::time::timeout(crate::common::WAIT_UNTIL_TIMEOUT, async {
        loop {
            let run = ctx
                .app
                .list_job_runs(&admin, scryer_application::JobKey::ReleaseGrab, 10)
                .await
                .expect("list grab runs")
                .into_iter()
                .find(|run| run.id == run_id);
            if let Some(run) = run
                && run.status.is_terminal()
            {
                return run;
            }
            match events.recv().await {
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    panic!("domain events closed before the grab finished")
                }
            }
        }
    })
    .await
    .expect("the grab job should finish");
    assert_eq!(finished.status, scryer_application::JobRunStatus::Failed);
    let summary: Value =
        serde_json::from_str(finished.summary_json.as_deref().expect("summary")).unwrap();
    assert_eq!(summary["kind"], "unlinked");
    assert_eq!(summary["outcome"], "FAILED");

    let result = gql(
        &ctx,
        "query($id: ID!) { grabJobResult(id: $id) { unlinked { downloadId } } }",
        json!({ "id": run_id }),
    )
    .await;
    let job_error = &result["errors"][0];
    assert_eq!(job_error["message"], direct_error["message"], "{result}");
    assert_eq!(
        job_error["extensions"], direct_error["extensions"],
        "{result}"
    );

    // A run this instance holds no outcome for answers null, not an error.
    let unknown = gql(
        &ctx,
        "query($id: ID!) { grabJobResult(id: $id) { unlinked { downloadId } } }",
        json!({ "id": "no-such-run" }),
    )
    .await;
    assert_no_errors(&unknown);
    assert!(unknown["data"]["grabJobResult"].is_null());
}

#[tokio::test]
async fn graphql_one_shot_search_releases_requires_a_title() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"query($input: SearchReleasesInput!) { searchReleases(input: $input) { title } }"#,
        json!({ "input": { "season": "1", "episode": "1" } }),
    )
    .await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"], "INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED",
        "unexpected error: {body}"
    );
}

#[tokio::test]
async fn graphql_one_shot_search_releases_refuses_a_query() {
    let ctx = TestContext::new().await;
    for input in [
        json!({ "query": "paperman" }),
        json!({ "titleId": "synthetic-title", "query": "paperman" }),
    ] {
        let body = gql(
            &ctx,
            r#"query($input: SearchReleasesInput!) { searchReleases(input: $input) { title } }"#,
            json!({ "input": input }),
        )
        .await;
        assert_eq!(
            body["errors"][0]["extensions"]["reason"], "INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED",
            "unexpected error: {body}"
        );
    }

    // A blank query is no query: the search still needs its title.
    let body = gql(
        &ctx,
        r#"query($input: SearchReleasesInput!) { searchReleases(input: $input) { title } }"#,
        json!({ "input": { "query": "  " } }),
    )
    .await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"], "INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED",
        "unexpected error: {body}"
    );
}

#[tokio::test]
async fn graphql_create_folder_creates_and_refuses_with_reasons() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let limited = ctx
        .app
        .create_user(
            &admin,
            "create_folder_limited".to_string(),
            "limited-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create limited user");
    let catalog_user = ctx
        .app
        .create_user(
            &admin,
            "create_folder_catalog".to_string(),
            "catalog-pass1".to_string(),
            AppPermissionMask::from_permission(scryer_domain::AppPermission::ManageCatalogSettings),
            vec![],
        )
        .await
        .expect("create catalog user");

    let root = tempfile::tempdir().expect("create folder root");
    let parent_json =
        serde_json::to_string(&root.path().to_string_lossy()).expect("serialize parent path");
    let create = |name: &str| {
        format!(
            "mutation {{ createFolder(parentPath: {parent_json}, name: {}) {{ name path isDirectory }} }}",
            serde_json::to_string(name).expect("serialize name")
        )
    };

    let created = schema_exec(&ctx, &create(" Season Packs "), Some(catalog_user.clone())).await;
    assert_no_errors(&created);
    assert_eq!(created["data"]["createFolder"]["name"], "Season Packs");
    assert_eq!(created["data"]["createFolder"]["isDirectory"], true);
    assert!(root.path().join("Season Packs").is_dir());

    for (name, reason) in [
        ("Season Packs", "FOLDER_CREATE_ALREADY_EXISTS"),
        ("a/b", "FOLDER_CREATE_NAME_INVALID_CHARACTERS"),
        ("", "FOLDER_CREATE_NAME_REQUIRED"),
    ] {
        let body = schema_exec(&ctx, &create(name), Some(catalog_user.clone())).await;
        let (_, code) = first_graphql_error_message_and_code(&body);
        assert_eq!(code, "VALIDATION_ERROR", "{name:?}: {body}");
        assert_eq!(
            body["errors"][0]["extensions"]["reason"], reason,
            "{name:?}: {body}"
        );
    }

    let denied = schema_exec(&ctx, &create("Denied"), Some(limited)).await;
    assert!(
        denied["errors"].is_array(),
        "limited user must be refused: {denied}"
    );
    assert!(!root.path().join("Denied").exists());
}
