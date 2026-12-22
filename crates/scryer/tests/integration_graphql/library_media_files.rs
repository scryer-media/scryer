//! The media file page and the delete of chosen files as an API caller reads
//! them: names, permission and redaction.

use super::*;

const OTHER_LIBRARY: &str = "movies-other-library";

fn viewer(library_ids: &[&str], permissions: &[LibraryPermission]) -> User {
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
    for row in [&rows[0], &rows[1]] {
        let title = gql(
            &ctx,
            "query($id: ID!) { title(id: $id) { qualityProfiles {
                isMain qualityProfileId qualityProfileName } } }",
            json!({ "id": row["titleId"] }),
        )
        .await;
        assert_no_errors(&title);
        let main = &title["data"]["title"]["qualityProfiles"][0];
        assert_eq!(main["isMain"], true, "{title}");
        assert_eq!(
            main["qualityProfileId"] == "1080p",
            row["id"] == shown.as_str()
        );
        assert!(row["qualityProfileName"].is_string(), "{body}");
        assert_eq!(row["qualityProfileName"], main["qualityProfileName"]);
    }
    assert_ne!(rows[0]["qualityProfileName"], rows[1]["qualityProfileName"]);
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
