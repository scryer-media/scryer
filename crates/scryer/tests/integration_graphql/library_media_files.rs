//! The media file page and the delete of chosen files as an API caller reads
//! them: names, permission and redaction.

use super::account_auth_users::wait_for_interactive_job;
use super::*;
use scryer_application::{JobKey, JobRunStatus};

const OTHER_LIBRARY: &str = "movies-other-library";

pub(super) fn viewer(library_ids: &[&str], permissions: &[LibraryPermission]) -> User {
    User {
        id: Id::new().0,
        username: "media-file-caller".to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: UserAuthorization {
            app: AppPermissionMask::NONE,
            libraries: library_ids
                .iter()
                .map(|library_id| {
                    (
                        (*library_id).to_string(),
                        LibraryPermissionMask::from_permissions(permissions.iter().copied()),
                    )
                })
                .collect(),
            default_library: LibraryPermissionMask::NONE,
            actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            login_status: Default::default(),
            loaded: true,
            caller: Default::default(),
        },
    }
}

async fn add_file(ctx: &TestContext, title: &Title, name: &str, group: &str, size: i64) -> String {
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: format!("/synthetic/movies/{}/{name}", title.name),
            size_bytes: size,
            quality_label: Some("1080p".into()),
            release_group: Some(group.to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file")
}

/// Two movies in two libraries, one file each. Returns the default library's
/// id and both file ids.
async fn seed(ctx: &TestContext) -> (String, String, String) {
    seed_typed_settings_definitions(ctx).await;
    let shown =
        create_catalog_title(ctx, "Emberfall", MediaFacet::Movie, vec![], vec![], true).await;
    let other =
        create_catalog_title(ctx, "Cinderwake", MediaFacet::Movie, vec![], vec![], true).await;
    sqlx::query(
        "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
         VALUES (?, 'movie', 'Other Movies', 'other-movies', '2026-01-01T00:00:00Z',
                 '2026-01-01T00:00:00Z')",
    )
    .bind(OTHER_LIBRARY)
    .execute(ctx.db.pool())
    .await
    .expect("insert the other library");
    sqlx::query("UPDATE titles SET library_id = ? WHERE id = ?")
        .bind(OTHER_LIBRARY)
        .bind(&other.id)
        .execute(ctx.db.pool())
        .await
        .expect("move the other title");
    let shown_file = add_file(ctx, &shown, "Emberfall.mkv", "QUILL", 10).await;
    let other_file = add_file(ctx, &other, "Cinderwake.mkv", "MERE", 32).await;
    (shown.library_id, shown_file, other_file)
}

const PAGE: &str = r#"{
    libraryMediaFilesPage(facet: MOVIE) {
        items {
            id titleId titleName titleYear libraryId facet episodeId seasonNumber episodeNumber
            episodeTitle episodeCount role filePath sizeBytes qualityLabel releaseGroup
            audioLanguages videoCodec videoWidth videoHeight videoHdrFormat audioCodec
            audioChannels qualityProfileName createdAt
        }
        totalCount
        totalSizeBytes
    }
    libraryMediaFileFilterOptions(facet: MOVIE) { qualityLabels releaseGroups }
}"#;

fn ids(body: &Value) -> Vec<&str> {
    body["data"]["libraryMediaFilesPage"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["id"].as_str().expect("file id"))
        .collect()
}

#[tokio::test]
async fn graphql_media_file_page_lists_only_what_the_caller_may_read() {
    let ctx = TestContext::new().await;
    let (library, shown, other) = seed(&ctx).await;

    let body = gql(&ctx, PAGE, json!({})).await;
    assert_no_errors(&body);
    assert_eq!(ids(&body), [other.as_str(), shown.as_str()]);
    let page = &body["data"]["libraryMediaFilesPage"];
    assert_eq!(page["totalCount"], 2);
    assert_eq!(page["totalSizeBytes"], 42);
    let row = &page["items"][1];
    assert_eq!(row["role"], "PRIMARY");
    assert_eq!(row["facet"], "MOVIE");
    assert_eq!(row["libraryId"], library.as_str());
    assert_eq!(row["filePath"], "/synthetic/movies/Emberfall/Emberfall.mkv");
    assert_eq!(row["releaseGroup"], "QUILL");
    assert_eq!(row["episodeCount"], 0);
    assert_eq!(row["audioLanguages"], json!([]));
    assert_eq!(
        body["data"]["libraryMediaFileFilterOptions"],
        json!({ "qualityLabels": ["1080p"], "releaseGroups": ["MERE", "QUILL"] })
    );

    // View on one library: that library alone, its names without its paths.
    let one = viewer(&[&library], &[LibraryPermission::View]);
    let body = schema_exec(&ctx, PAGE, Some(one.clone())).await;
    assert_no_errors(&body);
    assert_eq!(ids(&body), [shown.as_str()]);
    let page = &body["data"]["libraryMediaFilesPage"];
    assert_eq!(page["totalCount"], 1);
    assert_eq!(page["totalSizeBytes"], 10);
    assert_eq!(page["items"][0]["filePath"], "Emberfall.mkv");
    assert_eq!(page["items"][0]["releaseGroup"], Value::Null);
    assert_eq!(
        body["data"]["libraryMediaFileFilterOptions"],
        json!({ "qualityLabels": ["1080p"], "releaseGroups": [] })
    );
    // Filtering by a hidden group must not tell whether a file has it, and
    // naming the other library does not open it.
    for arguments in [
        r#"releaseGroups: ["QUILL"]"#.to_string(),
        format!(r#"libraryIds: ["{OTHER_LIBRARY}"]"#),
    ] {
        let body = schema_exec(
            &ctx,
            &format!(
                "{{ libraryMediaFilesPage(facet: MOVIE, {arguments}) {{ items {{ id }} totalCount }} }}"
            ),
            Some(one.clone()),
        )
        .await;
        assert_no_errors(&body);
        assert!(ids(&body).is_empty(), "{arguments}: {body}");
        assert_eq!(body["data"]["libraryMediaFilesPage"]["totalCount"], 0);
    }

    // No grant at all, and no caller at all.
    let body = schema_exec(&ctx, PAGE, Some(viewer(&[], &[]))).await;
    let listed = body["data"]["libraryMediaFilesPage"]["items"]
        .as_array()
        .map_or(0, Vec::len);
    assert_eq!(listed, 0, "{body}");
    let body = schema_exec(&ctx, PAGE, None).await;
    assert!(body["errors"].is_array(), "{body}");
}

#[tokio::test]
async fn graphql_media_file_page_names_a_titles_own_quality_profile() {
    let ctx = TestContext::new().await;
    let (_, shown, other) = seed(&ctx).await;
    sqlx::query(
        "UPDATE titles SET quality_profile_id = '1080p'
          WHERE id = (SELECT title_id FROM media_files WHERE id = ?)",
    )
    .bind(&shown)
    .execute(ctx.db.pool())
    .await
    .expect("give the title a profile of its own");

    let body = gql(&ctx, PAGE, json!({})).await;
    assert_no_errors(&body);
    assert_eq!(ids(&body), [other.as_str(), shown.as_str()]);
    let rows = &body["data"]["libraryMediaFilesPage"]["items"];
    assert_eq!(rows[0]["qualityProfileName"], "4K", "the inherited default");
    assert_eq!(rows[1]["qualityProfileName"], "1080P", "the title's own");
}

#[tokio::test]
async fn graphql_media_file_page_names_its_refusals() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        "{ libraryMediaFilesPage(facet: SERIES, seasonNumber: 1) { totalCount } }",
        json!({}),
    )
    .await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"], "MEDIA_FILES_SEASON_WITHOUT_TITLE",
        "{body}"
    );
}

#[tokio::test]
async fn graphql_delete_of_chosen_files_names_what_it_leaves_out() {
    let ctx = TestContext::new().await;
    let (library, shown, other) = seed(&ctx).await;
    let preview = format!(
        r#"{{ deleteMediaFilesPreview(input: {{ fileIds: ["{shown}", "{other}"] }}) {{
            preview {{ fingerprint mediaCount recycleBinEnabled }}
            items {{ fileId titleId exclusionReason }}
            fileCount failedCount
        }} }}"#
    );
    // A run records who started it, so its actor is a stored user.
    let admin = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let stored = ctx
        .app
        .create_user(
            &admin,
            "media-file-manager".into(),
            "fixture-password".into(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create the manager");
    let manager = User {
        id: stored.id,
        ..viewer(
            &[&library],
            &[LibraryPermission::View, LibraryPermission::ManageTitles],
        )
    };
    let body = schema_exec(&ctx, &preview, Some(manager.clone())).await;
    assert_no_errors(&body);
    let items = body["data"]["deleteMediaFilesPreview"]["items"]
        .as_array()
        .expect("items");
    let hidden = items
        .iter()
        .find(|item| item["fileId"] == other.as_str())
        .expect("every chosen file is answered");
    assert_eq!(hidden["exclusionReason"], "MEDIA_FILE_DELETE_NOT_FOUND");
    assert_eq!(hidden["titleId"], Value::Null);

    // Records alone: the visible file is accepted, the hidden one is named.
    let delete = format!(
        r#"mutation {{ deleteMediaFiles(input: {{
            fileIds: ["{shown}", "{other}"], deleteFromDisk: false
        }}) {{ acceptedFileIds excludedFiles {{ fileId reason }} jobRun {{ id }} }} }}"#
    );
    let viewer_only = viewer(&[&library], &[LibraryPermission::View]);
    for denied in [Some(viewer_only), None] {
        let body = schema_exec(&ctx, &delete, denied).await;
        assert!(body["errors"].is_array(), "{body}");
    }
    let body = schema_exec(&ctx, &delete, Some(manager)).await;
    assert_no_errors(&body);
    let accepted = &body["data"]["deleteMediaFiles"];
    assert_eq!(accepted["acceptedFileIds"], json!([shown]));
    assert_eq!(
        accepted["excludedFiles"],
        json!([{ "fileId": other, "reason": "MEDIA_FILE_DELETE_NOT_FOUND" }])
    );
    assert!(
        ctx.media_files
            .get_media_file_by_id(&other)
            .await
            .expect("load the hidden file")
            .is_some()
    );
}

/// The bulk preview says what the files' libraries do to monitoring, and a
/// delete takes the request's own choice over them.
#[tokio::test]
async fn graphql_bulk_delete_names_and_takes_the_monitoring_choice() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    seed_library_settings_definitions(&ctx).await;
    // A delete refuses symlinked ancestors, and macOS links its temp folder.
    let base = std::fs::canonicalize(std::env::temp_dir()).expect("temp dir");
    let mut files = Vec::new();
    let admin = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    for name in ["Emberfall", "Cinderwake"] {
        let root = tempfile::tempdir_in(&base).expect("library root");
        let library = ctx
            .app
            .create_library(
                &admin,
                MediaFacet::Movie,
                format!("{name} films"),
                vec![LibraryRootDraft {
                    id: None,
                    path: root.path().to_string_lossy().into_owned(),
                    is_default: true,
                }],
                None,
            )
            .await
            .expect("create the library");
        let mut title =
            create_catalog_title(&ctx, name, MediaFacet::Movie, vec![], vec![], true).await;
        sqlx::query("UPDATE titles SET library_id = ? WHERE id = ?")
            .bind(&library.id)
            .bind(&title.id)
            .execute(ctx.db.pool())
            .await
            .expect("move the film to its library");
        title.library_id = library.id;
        let folder = root.path().join(name);
        std::fs::create_dir_all(&folder).expect("create the title folder");
        set_title_folder_path(&ctx, &title.id, &folder).await;
        let path = folder.join(format!("{name}.mkv"));
        std::fs::write(&path, b"synthetic").expect("write the file");
        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path.to_string_lossy().into_owned(),
                size_bytes: 9,
                ..Default::default()
            })
            .await
            .expect("insert media file");
        files.push((root, title, path, file_id));
    }
    let (_, film, film_path, film_file) = &files[0];
    let (_, _, _, other_file) = &files[1];

    let preview = |file_ids: Vec<String>| {
        let ctx = &ctx;
        async move {
            let body = gql(
                ctx,
                "query($ids: [ID!]!) {
                    deleteMediaFilesPreview(input: { fileIds: $ids }) {
                        stopMonitoringDefault
                        preview { fingerprint }
                        items { exclusionReason }
                    }
                }",
                json!({ "ids": file_ids }),
            )
            .await;
            assert_no_errors(&body);
            body["data"]["deleteMediaFilesPreview"].clone()
        }
    };
    let both = vec![film_file.clone(), other_file.clone()];
    let answered = preview(both.clone()).await;
    assert_eq!(answered["stopMonitoringDefault"], "STOP", "{answered}");
    let saved = gql(
        &ctx,
        "mutation($input: UpdateLibraryInput!) { updateLibrary(input: $input) { id } }",
        json!({"input": {
            "libraryId": film.library_id,
            "settings": { "afterFileDelete": "KEEP_MONITORING" }
        }}),
    )
    .await;
    assert_no_errors(&saved);
    for (file_ids, expected) in [
        (vec![other_file.clone()], "STOP"),
        (both, "MIXED"),
        (vec![film_file.clone()], "KEEP"),
    ] {
        let answered = preview(file_ids).await;
        assert_eq!(answered["stopMonitoringDefault"], expected, "{answered}");
    }

    let confirmed = preview(vec![film_file.clone()]).await;
    let deleted = gql(
        &ctx,
        "mutation($input: DeleteMediaFilesInput!) {
            deleteMediaFiles(input: $input) { acceptedFileIds jobRun { id } }
        }",
        json!({"input": {
            "fileIds": [film_file],
            "deleteFromDisk": true,
            "previewFingerprint": confirmed["preview"]["fingerprint"],
            "stopMonitoring": true
        }}),
    )
    .await;
    assert_no_errors(&deleted);
    let run_id = deleted["data"]["deleteMediaFiles"]["jobRun"]["id"]
        .as_str()
        .expect("run id");
    let run = wait_for_interactive_job(&ctx, &admin, JobKey::MediaFileDeletion, run_id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(!film_path.exists());
    assert!(
        !ctx.titles
            .get_by_id(&film.id)
            .await
            .expect("read the film")
            .expect("the film stays")
            .monitored,
        "the request's choice beats the library's"
    );
}

/// One library's override, what applies there, and what clearing it returns
/// to.
#[tokio::test]
async fn graphql_library_after_file_delete_overrides_the_facet() {
    let ctx = TestContext::new().await;
    let (library, _, _) = seed(&ctx).await;
    seed_library_settings_definitions(&ctx).await;
    let facet = gql(
        &ctx,
        "mutation { updateMediaSettings(input: { scope: MOVIE, afterFileDelete: KEEP_MONITORING }) {
            afterFileDelete
        } }",
        json!({}),
    )
    .await;
    assert_no_errors(&facet);
    assert_eq!(
        facet["data"]["updateMediaSettings"]["afterFileDelete"],
        "KEEP_MONITORING"
    );
    for (settings, over, applies) in [
        (json!({}), Value::Null, "KEEP_MONITORING"),
        (
            json!({ "afterFileDelete": "STOP_MONITORING" }),
            json!("STOP_MONITORING"),
            "STOP_MONITORING",
        ),
        (json!({}), Value::Null, "KEEP_MONITORING"),
    ] {
        let saved = gql(
            &ctx,
            "mutation($input: UpdateLibraryInput!) { updateLibrary(input: $input) { id } }",
            json!({"input": { "libraryId": library, "settings": settings }}),
        )
        .await;
        assert_no_errors(&saved);
        let read = gql(
            &ctx,
            "query($id: ID!) { librarySettings(libraryId: $id) {
                afterFileDeleteOverride afterFileDelete
            } }",
            json!({ "id": library }),
        )
        .await;
        assert_no_errors(&read);
        assert_eq!(
            read["data"]["librarySettings"],
            json!({ "afterFileDeleteOverride": over, "afterFileDelete": applies })
        );
    }
}
