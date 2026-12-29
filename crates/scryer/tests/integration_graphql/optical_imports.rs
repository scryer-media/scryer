use super::*;
use scryer_application::ImportRepository;
use scryer_infrastructure_workflow::workflow::stores::ImportStore;

const IMPORT_ID: &str = "4d1c2b3a-5e6f-4a7b-8c9d-0e1f2a3b4c5d";

/// An import in the movie library, owned by `owner`, so the movie
/// library's members see it.
async fn seed_import(ctx: &TestContext, owner: &scryer_domain::User) {
    let row = scryer_domain::OpticalImport::navigating(
        IMPORT_ID.into(),
        owner.id.clone(),
        "worker-synthetic".into(),
        "drive-synthetic".into(),
        Utc::now() + Duration::days(1),
    );
    let created = ImportStore::new(ctx.db.datastore())
        .create_optical_import(&row)
        .await
        .expect("create the import");
    assert!(created, "the import is new");
    // An import takes its library when its read starts; seeded directly.
    sqlx::query("UPDATE optical_imports SET library_id = ? WHERE id = ?")
        .bind(scryer_domain::default_library_id_for_facet(
            &MediaFacet::Movie,
        ))
        .bind(IMPORT_ID)
        .execute(ctx.db.pool())
        .await
        .expect("place the import in the movie library");
}

/// A member who may resolve imports in the movie library only.
fn member(admin: &scryer_domain::User) -> scryer_domain::User {
    let mut user = admin.clone();
    user.id = "member-synthetic".into();
    user.username = "member-synthetic".into();
    user.authorization = scryer_domain::UserAuthorization {
        app: scryer_domain::AppPermissionMask::NONE,
        libraries: HashMap::from([(
            scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS.normalized_for_storage(),
        )]),
        loaded: true,
        ..Default::default()
    };
    user
}

/// `viewerCanCancel` follows the rule the cancel applies: the owner or an
/// administrator may, anyone else sees false and is refused with its code.
#[tokio::test]
async fn an_optical_import_says_whether_its_viewer_may_cancel_it() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let member = member(&admin);

    let listing = r#"{ opticalImports { items { id viewerCanCancel } } }"#;
    let one = format!(r#"{{ opticalImport(id: "{IMPORT_ID}") {{ viewerCanCancel }} }}"#);
    for (viewer, expected) in [(&admin, true), (&member, false)] {
        let body = schema_exec(&ctx, listing, Some(viewer.clone())).await;
        assert_no_errors(&body);
        assert_eq!(
            body["data"]["opticalImports"]["items"],
            json!([{ "id": IMPORT_ID, "viewerCanCancel": expected }]),
            "{}",
            viewer.username
        );
        let body = schema_exec(&ctx, &one, Some(viewer.clone())).await;
        assert_no_errors(&body);
        assert_eq!(
            body["data"]["opticalImport"]["viewerCanCancel"],
            json!(expected),
            "{}",
            viewer.username
        );
    }

    let cancel = format!(r#"mutation {{ cancelOpticalImport(id: "{IMPORT_ID}") {{ state }} }}"#);
    let refused = schema_exec(&ctx, &cancel, Some(member.clone())).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"],
        json!(scryer_application::AuthorizationReason::ActionPermissionDenied.code()),
        "{refused}"
    );
    let state = format!(r#"{{ opticalImport(id: "{IMPORT_ID}") {{ state }} }}"#);
    let body = schema_exec(&ctx, &state, Some(admin.clone())).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["opticalImport"]["state"],
        json!("OPEN"),
        "a refused cancel leaves the import open"
    );
}

/// An import says how far it has come and each of its titles where it
/// stands, with their counts by stage, to whoever may see it.
#[tokio::test]
async fn an_optical_import_says_how_far_it_and_its_titles_have_come() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let progress =
        |state: &str, stages: serde_json::Value| json!({ "state": state, "stageCounts": stages });
    let one = format!(
        r#"{{ opticalImport(id: "{IMPORT_ID}") {{ progress {{ state stageCounts {{ stage count }} }} }} }}"#
    );
    let body = schema_exec(&ctx, &one, Some(admin.clone())).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["opticalImport"]["progress"],
        progress("RUNNING", json!([])),
        "its disc is inspected"
    );

    for statement in [
        "INSERT INTO imports (id, source_system, source_ref, import_type, status, payload_json,
             created_at, updated_at)
         VALUES ('import-synthetic', 'optical', 'optical-synthetic', 'optical_disc', 'running',
             '{}', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        "UPDATE optical_imports SET import_id = 'import-synthetic', read_phase = 'reading',
             selection_phase = 'confirmed'",
        "INSERT INTO disc_import_titles (import_id, disc_title_id, episode_ids_json, state,
             reason_code, created_at, updated_at)
         VALUES ('import-synthetic', '00800', '[]', 'pending', NULL,
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
                ('import-synthetic', '00801', '[]', 'held', 'OPTICAL_READ_UNVOUCHED',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    ] {
        sqlx::query(statement)
            .execute(ctx.db.pool())
            .await
            .expect("seed the titles");
    }
    let expected = progress(
        "NEEDS_YOU",
        json!([
            { "stage": "WAITING_FOR_DISC", "count": 1 },
            { "stage": "HELD", "count": 1 }
        ]),
    );
    let member = member(&admin);
    let body = schema_exec(&ctx, &one, Some(member.clone())).await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["opticalImport"]["progress"], expected);
    let listing = r#"{ opticalImports { items {
        progress { state stageCounts { stage count } } } } }"#;
    let body = schema_exec(&ctx, listing, Some(member.clone())).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["opticalImports"]["items"],
        json!([{
            "progress": expected
        }])
    );
    let titles = format!(
        r#"{{ opticalImportTitles(importId: "{IMPORT_ID}") {{ discTitleId reasonCode progress {{ stage copy {{ done }} }} }} }}"#
    );
    let body = schema_exec(&ctx, &titles, Some(member)).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["opticalImportTitles"],
        json!([
            { "discTitleId": "00800", "reasonCode": null,
              "progress": { "stage": "WAITING_FOR_DISC", "copy": null } },
            { "discTitleId": "00801", "reasonCode": "OPTICAL_READ_UNVOUCHED",
              "progress": { "stage": "HELD", "copy": null } }
        ])
    );
}

/// Answering an import ahead takes the right to resolve imports in its
/// library: a member with it answers and is named, one without it and one of
/// another library are refused, and a refusal changes nothing.
#[tokio::test]
async fn an_import_is_answered_only_by_who_resolves_imports_in_its_library() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let movies = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let with = |library: String, mask: scryer_domain::LibraryPermissionMask| {
        let mut user = member(&admin);
        user.authorization.libraries = HashMap::from([(library, mask.normalized_for_storage())]);
        user
    };
    let answer = |accept: bool, files: &str| {
        format!(
            r#"mutation {{ answerOpticalImport(importId: "{IMPORT_ID}", answers: {{ acceptUnvouched: {accept}, existingFiles: {files} }}) {{ answers {{ acceptUnvouched acceptedBy existingFiles }} progress {{ state stageCounts {{ stage }} }} }} }}"#
        )
    };
    let answers = format!(
        r#"{{ opticalImport(id: "{IMPORT_ID}") {{ answers {{ acceptUnvouched acceptedBy acceptedAt existingFiles }} }} }}"#
    );
    let unanswered = json!({
        "acceptUnvouched": false, "acceptedBy": null, "acceptedAt": null, "existingFiles": null
    });

    let viewer = with(movies.clone(), scryer_domain::LibraryPermissionMask::VIEW);
    let elsewhere = with(
        scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
        scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS,
    );
    for (refused, reason) in [
        (
            viewer,
            scryer_application::IntegrationReason::LibraryAccessDenied.code(),
        ),
        (elsewhere, "OPTICAL_IMPORT_NOT_FOUND"),
    ] {
        let body = schema_exec(&ctx, &answer(true, "REPLACE"), Some(refused)).await;
        assert_eq!(
            body["errors"][0]["extensions"]["reason"],
            json!(reason),
            "{body}"
        );
        let body = schema_exec(&ctx, &answers, Some(admin.clone())).await;
        assert_eq!(body["data"]["opticalImport"]["answers"], unanswered);
    }

    let allowed = with(
        movies,
        scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS,
    );
    let body = schema_exec(&ctx, &answer(false, "KEEP"), Some(allowed)).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["answerOpticalImport"],
        json!({
            "answers": { "acceptUnvouched": false, "acceptedBy": null, "existingFiles": "KEEP" },
            "progress": { "state": "RUNNING", "stageCounts": [] }
        })
    );
    let body = schema_exec(&ctx, &answer(true, "REPLACE"), Some(admin.clone())).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["answerOpticalImport"]["answers"],
        json!({
            "acceptUnvouched": true, "acceptedBy": admin.username, "existingFiles": "REPLACE"
        })
    );
    let body = schema_exec(&ctx, &answers, Some(admin.clone())).await;
    assert!(
        body["data"]["opticalImport"]["answers"]["acceptedAt"].is_string(),
        "{body}"
    );
}

/// `readerPhase` is what the worker said of its reader, not a comparison of
/// its bytes; null while no reader said anything.
#[tokio::test]
async fn an_optical_import_says_when_its_reader_has_finished() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let query = format!(
        r#"{{ opticalImport(id: "{IMPORT_ID}") {{ readerReadBytes readerTotalBytes readerPhase }} }}"#
    );
    for (read, phase, expected) in [
        (None, None, json!(null)),
        // Open, but nothing read of it yet; also as stored before the phase
        // had a name of its own.
        (Some(0), Some("preparing"), json!("PREPARING")),
        (Some(0), Some("reading"), json!("PREPARING")),
        (Some(97), Some("reading"), json!("READING")),
        (Some(97), Some("finished"), json!("FINISHED")),
        // What was read is checked: the bytes are the check's.
        (Some(0), Some("checking"), json!("CHECKING")),
        (Some(100), Some("checking"), json!("CHECKING")),
        // Rows without a phase go by their bytes.
        (Some(97), None, json!("READING")),
        (Some(100), None, json!("FINISHED")),
    ] {
        sqlx::query(
            "UPDATE optical_imports SET reader_read_bytes = ?, reader_total_bytes = ?, reader_phase = ? WHERE id = ?",
        )
        .bind(read)
        .bind(read.map(|_: i64| 100))
        .bind(phase)
        .bind(IMPORT_ID)
        .execute(ctx.db.pool())
        .await
        .expect("set the reader's progress");
        let body = schema_exec(&ctx, &query, Some(admin.clone())).await;
        assert_no_errors(&body);
        assert_eq!(
            body["data"]["opticalImport"]["readerPhase"], expected,
            "{read:?} {phase:?}"
        );
    }
}

/// Each reader a read tried says how far it got; one that did not start, and
/// one stored without its counts, says nothing.
#[tokio::test]
async fn an_optical_import_says_how_far_each_reader_got() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    sqlx::query("UPDATE optical_imports SET readers_tried_json = ? WHERE id = ?")
        .bind(
            r#"[{"reader":"dvd_css","end":"OPTICAL_READER_FAILED","cause":{"kind":"READ_DVD_KEY_NOT_FOUND"}},{"reader":"free_mkv","end":"OPTICAL_READER_CANNOT_OPEN","read_bytes":0,"total_bytes":8275587072},{"reader":"make_mkv","end":"OPTICAL_READER_REGISTRATION_REQUIRED"}]"#,
        )
        .bind(IMPORT_ID)
        .execute(ctx.db.pool())
        .await
        .expect("set the readers tried");
    let query = format!(
        r#"{{ opticalImport(id: "{IMPORT_ID}") {{ readersTried {{ reader readBytes totalBytes cause {{ kind }} }} }} }}"#
    );
    let body = schema_exec(&ctx, &query, Some(admin)).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["opticalImport"]["readersTried"],
        json!([
            {
                "reader": "DVD_CSS", "readBytes": null, "totalBytes": null,
                "cause": { "kind": "READ_DVD_KEY_NOT_FOUND" },
            },
            {
                "reader": "FREE_MKV", "readBytes": 0, "totalBytes": 8_275_587_072_u64,
                "cause": null,
            },
            { "reader": "MAKE_MKV", "readBytes": null, "totalBytes": null, "cause": null },
        ])
    );
}

/// Collects every log line written on the test's thread.
#[derive(Clone, Default)]
struct LogLines(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for LogLines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Every table and column that holds `text` in the clear.
async fn columns_holding(ctx: &TestContext, text: &str) -> Vec<String> {
    let columns: Vec<(String, String)> = sqlx::query_as(
        "SELECT m.name, p.name FROM sqlite_master m, pragma_table_info(m.name) p
          WHERE m.type = 'table' AND m.sql NOT LIKE 'CREATE VIRTUAL%'",
    )
    .fetch_all(ctx.db.pool())
    .await
    .expect("list the columns");
    let mut holding = Vec::new();
    for (table, column) in columns {
        let found: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            r#"SELECT COUNT(*) FROM "{table}" WHERE instr(CAST("{column}" AS TEXT), ?) > 0"#
        )))
        .bind(text)
        .fetch_one(ctx.db.pool())
        .await
        .expect("search the column");
        if found > 0 {
            holding.push(format!("{table}.{column}"));
        }
    }
    holding
}

/// The MakeMKV registration key goes in and never comes out: not in a
/// response, a log line, an event or any other stored row.
#[tokio::test]
async fn the_makemkv_key_is_written_and_never_shown() {
    const KEY: &str = "T-synthetic-fixture-key";
    const SET: &str = "mutation($registrationKey: String!) {
        setOpticalMakemkvKey(registrationKey: $registrationKey) { enabled autoFallback makemkvKeySet }
    }";
    const READ: &str = "{ opticalSettings { makemkvKeySet } }";
    let ctx = TestContext::new().await;
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![
            SettingDefinitionSeed {
                category: "transcoding".into(),
                scope: "system".into(),
                key_name: scryer_application::optical::makemkv_key::SETTING.into(),
                data_type: "string".into(),
                default_value_json: "null".into(),
                is_sensitive: true,
                validation_json: None,
            },
            SettingDefinitionSeed {
                category: "transcoding".into(),
                scope: "system".into(),
                key_name: scryer_application::optical::settings::AUTO_FALLBACK.into(),
                data_type: "boolean".into(),
                default_value_json: "true".into(),
                is_sensitive: false,
                validation_json: None,
            },
        ])
        .await
        .expect("define the key's setting");
    let logs = LogLines::default();
    let _logging = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer({
                let logs = logs.clone();
                move || logs.clone()
            })
            .finish(),
    );
    tracing::info!("the log is collected");
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let run = |query: &str, key: Option<&str>, actor: scryer_domain::User| {
        let request = graphql_turbo::Request::new(query)
            .variables(graphql_turbo::Variables::from_json(key.map_or_else(
                || json!({}),
                |key| json!({ "registrationKey": key }),
            )))
            .data(actor);
        let schema = &ctx.schema;
        async move { serde_json::to_value(schema.execute(request).await).unwrap() }
    };
    let mut responses = Vec::new();

    let body = run(READ, None, admin.clone()).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["opticalSettings"]["makemkvKeySet"],
        json!(false)
    );

    let refused = run(SET, Some("T-synthetic fixture key"), admin.clone()).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"],
        json!("OPTICAL_MAKEMKV_KEY_INVALID"),
        "{refused}"
    );
    assert!(!refused.to_string().contains("T-synthetic"), "{refused}");

    let member = member(&admin);
    for (query, key) in [
        (SET, Some(KEY)),
        (
            "mutation { removeOpticalMakemkvKey { makemkvKeySet } }",
            None,
        ),
        (READ, None),
    ] {
        let refused = run(query, key, member.clone()).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["reason"],
            json!(scryer_application::AuthorizationReason::ActionPermissionDenied.code()),
            "{query}: {refused}"
        );
        responses.push(refused);
    }

    let body = run(SET, Some(KEY), admin.clone()).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["setOpticalMakemkvKey"],
        json!({ "enabled": false, "autoFallback": true, "makemkvKeySet": true })
    );
    responses.push(body);
    let body = run(READ, None, admin.clone()).await;
    assert_eq!(
        body["data"]["opticalSettings"]["makemkvKeySet"],
        json!(true)
    );
    responses.push(body);
    assert_eq!(columns_holding(&ctx, KEY).await, Vec::<String>::new());
    assert!(
        !columns_holding(&ctx, "optical_makemkv_key")
            .await
            .is_empty(),
        "the change is on record without the key"
    );

    let body = run(
        "mutation { removeOpticalMakemkvKey { autoFallback makemkvKeySet } }",
        None,
        admin.clone(),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["removeOpticalMakemkvKey"],
        json!({ "autoFallback": false, "makemkvKeySet": false })
    );
    responses.push(body);

    for response in responses {
        assert!(!response.to_string().contains(KEY), "{response}");
    }
    let logs = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(logs.contains("the log is collected"));
    assert!(!logs.contains(KEY), "a log line names the key");
}

/// How a title is to be split is bounded before the disc is looked at, and
/// both enums of the answer are asked for by name.
#[tokio::test]
async fn a_listing_split_into_too_many_parts_is_refused() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let list = |chapters: Vec<i32>| {
        format!(
            r#"{{ opticalDiscTitles(importId: "{IMPORT_ID}",
                 pieces: [{{ titleId: "1", firstChapters: {chapters:?} }}]) {{
                 titles {{
                   partOf {{ titleId item chapters {{ first last }} }}
                   pieceOrigin unusedChapters {{ first last }}
                   chapters {{ number start cut }} splitStatus
                 }} }} }}"#
        )
    };
    let refused = schema_exec(&ctx, &list((1..=201).collect()), Some(admin.clone())).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"],
        json!("OPTICAL_SELECTION_TOO_LARGE"),
        "{refused}"
    );
    // A split within bounds is looked at once the disc is inspected.
    let refused = schema_exec(&ctx, &list(vec![1, 6]), Some(admin)).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"],
        json!("OPTICAL_IMPORT_NOT_READY"),
        "{refused}"
    );
}

/// An import that stands beside `IMPORT_ID`.
const OTHER_IMPORT_ID: &str = "5e2d3c4b-6f7a-4b8c-9d0e-1f2a3b4c5d6e";

/// A picked library title is shown only to who may see its library; the rest
/// of the draft stays.
#[tokio::test]
async fn a_draft_names_its_library_title_only_to_who_may_see_it() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let member = member(&admin);
    // One who may also view the series library, without resolving imports there.
    let mut watcher = member.clone();
    watcher.id = "watcher-synthetic".into();
    watcher.username = "watcher-synthetic".into();
    watcher.authorization.libraries.insert(
        scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
        scryer_domain::LibraryPermissionMask::VIEW,
    );
    let show = create_catalog_title(
        &ctx,
        "Synthetic Show",
        MediaFacet::Series,
        vec![],
        vec![],
        true,
    )
    .await;
    let film = create_catalog_title(
        &ctx,
        "Synthetic Film",
        MediaFacet::Movie,
        vec![],
        vec![],
        true,
    )
    .await;
    sqlx::query(
        "INSERT INTO optical_draft_titles
             (optical_import_id, disc_title_id, state, origin, asked_for)
         VALUES (?, '00800', 'cleared', 'operator', 0)",
    )
    .bind(IMPORT_ID)
    .execute(ctx.db.pool())
    .await
    .expect("a title was left out");

    let one = format!(
        r#"{{ opticalImport(id: "{IMPORT_ID}") {{
            draft {{ titleId titleName titleFacet titles {{ discTitleId state }} }}
        }} }}"#
    );
    let shown = |title: &Title, facet: &str| json!([title.id, title.name, facet]);
    let hidden = json!([null, null, null]);
    for (picked, viewer, expected) in [
        (&show, &admin, shown(&show, "SERIES")),
        (&show, &member, hidden),
        (&show, &watcher, shown(&show, "SERIES")),
        (&film, &member, shown(&film, "MOVIE")),
    ] {
        sqlx::query("UPDATE optical_imports SET draft_title_id = ? WHERE id = ?")
            .bind(&picked.id)
            .bind(IMPORT_ID)
            .execute(ctx.db.pool())
            .await
            .expect("pick the title");
        let body = schema_exec(&ctx, &one, Some(viewer.clone())).await;
        assert_no_errors(&body);
        let draft = &body["data"]["opticalImport"]["draft"];
        assert_eq!(
            json!([draft["titleId"], draft["titleName"], draft["titleFacet"]]),
            expected,
            "{} sees {}",
            viewer.username,
            picked.name
        );
        assert_eq!(
            draft["titles"],
            json!([{ "discTitleId": "00800", "state": "CLEARED" }])
        );
    }
}

/// The import an inspection went on as is named only to who may open it.
#[tokio::test]
async fn an_inspection_names_the_import_it_went_on_as_only_to_who_may_open_it() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let member = member(&admin);
    let other = scryer_domain::OpticalImport::navigating(
        OTHER_IMPORT_ID.into(),
        admin.id.clone(),
        "worker-synthetic".into(),
        "drive-other".into(),
        Utc::now() + Duration::days(1),
    );
    assert!(
        ImportStore::new(ctx.db.datastore())
            .create_optical_import(&other)
            .await
            .expect("create the other import")
    );
    sqlx::query("UPDATE optical_imports SET same_disc_import_id = ? WHERE id = ?")
        .bind(OTHER_IMPORT_ID)
        .bind(IMPORT_ID)
        .execute(ctx.db.pool())
        .await
        .expect("the inspection went on as the other import");

    let one = format!(r#"{{ opticalImport(id: "{IMPORT_ID}") {{ sameDiscImportId }} }}"#);
    let library = |facet: MediaFacet| Some(scryer_domain::default_library_id_for_facet(&facet));
    for (library, owner, member_sees) in [
        // With no library yet, its owner decides.
        (None, &admin.id, false),
        (None, &member.id, true),
        (library(MediaFacet::Series), &admin.id, false),
        (library(MediaFacet::Movie), &admin.id, true),
    ] {
        sqlx::query("UPDATE optical_imports SET library_id = ?, created_by = ? WHERE id = ?")
            .bind(&library)
            .bind(owner)
            .bind(OTHER_IMPORT_ID)
            .execute(ctx.db.pool())
            .await
            .expect("place the other import");
        for (viewer, sees) in [(&admin, true), (&member, member_sees)] {
            let body = schema_exec(&ctx, &one, Some(viewer.clone())).await;
            assert_no_errors(&body);
            assert_eq!(
                body["data"]["opticalImport"]["sameDiscImportId"],
                if sees {
                    json!(OTHER_IMPORT_ID)
                } else {
                    json!(null)
                },
                "{} with library {library:?}",
                viewer.username
            );
        }
    }
}

/// An edit gives a title only episodes of the library title picked.
#[tokio::test]
async fn an_edit_takes_only_episodes_of_the_picked_title() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_import(&ctx, &admin).await;
    let mut shows = Vec::new();
    for name in ["Synthetic Show", "Other Synthetic Show"] {
        let show = create_catalog_title(&ctx, name, MediaFacet::Series, vec![], vec![], true).await;
        let season = ctx
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: show.id.clone(),
                collection_type: scryer_domain::CollectionType::Season,
                collection_index: "1".to_string(),
                label: Some("Season 1".to_string()),
                ordered_path: None,
                narrative_order: None,
                first_episode_number: Some("1".to_string()),
                last_episode_number: Some("1".to_string()),
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .expect("create the season");
        let episode = create_series_scan_episode(&ctx, &show, &season, "1", "1", "S01E01").await;
        shows.push((show, episode));
    }
    let edit = |episode: &str| {
        format!(
            r#"mutation {{ editOpticalImportTitles(importId: "{IMPORT_ID}", origin: OPERATOR,
                titles: [{{ discTitleId: "00800", state: CHOSEN, episodeIds: ["{episode}"] }}])
                {{ draft {{ titles {{ episodeIds }} }} }} }}"#
        )
    };
    let refused = |body: &serde_json::Value| body["errors"][0]["extensions"]["reason"].clone();
    let own = edit(&shows[0].1.id);

    let body = schema_exec(&ctx, &own, Some(admin.clone())).await;
    assert_eq!(
        refused(&body),
        json!("OPTICAL_EPISODE_NOT_IN_TITLE"),
        "no library title is picked: {body}"
    );
    sqlx::query("UPDATE optical_imports SET draft_title_id = ? WHERE id = ?")
        .bind(&shows[0].0.id)
        .bind(IMPORT_ID)
        .execute(ctx.db.pool())
        .await
        .expect("pick the title");
    for foreign in [shows[1].1.id.as_str(), "episode-of-none"] {
        let body = schema_exec(&ctx, &edit(foreign), Some(admin.clone())).await;
        assert_eq!(
            refused(&body),
            json!("OPTICAL_EPISODE_NOT_IN_TITLE"),
            "{body}"
        );
    }
    let body = schema_exec(&ctx, &own, Some(admin.clone())).await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["editOpticalImportTitles"]["draft"]["titles"],
        json!([{ "episodeIds": [shows[0].1.id] }])
    );
}
