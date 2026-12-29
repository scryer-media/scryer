//! What a title's overview page asks for, answered to callers with different
//! library grants. The web's own query documents run here, so a field a
//! viewer may not read cannot reach the page unnoticed: one refused non-null
//! root field empties the whole reply.

use super::library_media_files::viewer;
use super::*;
use graphql_turbo::Variables;

const WEB_QUERIES: &str = include_str!("../../../../apps/scryer-web/lib/graphql/queries.ts");
const WEB_MEDIA_ANALYSIS: &str =
    include_str!("../../../../apps/scryer-web/lib/types/media-analysis.ts");

const OTHER_LIBRARY: &str = "series-other-library";

/// The text after `const {name} = ` in the web sources.
fn web_const(name: &str) -> &'static str {
    let declaration = format!("const {name} = ");
    [WEB_QUERIES, WEB_MEDIA_ANALYSIS]
        .into_iter()
        .find_map(|source| source.split_once(declaration.as_str()))
        .unwrap_or_else(|| panic!("the web declares no {name}"))
        .1
}

/// The query document the web constant `name` evaluates to.
fn web_document(name: &str) -> String {
    let mut rest = web_const(name)
        .strip_prefix('`')
        .unwrap_or_else(|| panic!("{name} is not a template literal"));
    let mut document = String::new();
    loop {
        let stop = rest
            .find(['`', '$'])
            .unwrap_or_else(|| panic!("{name} never ends"));
        document.push_str(&rest[..stop]);
        rest = &rest[stop..];
        if rest.starts_with('`') {
            return document;
        }
        let Some(expression) = rest.strip_prefix("${") else {
            document.push('$');
            rest = &rest[1..];
            continue;
        };
        let mut depth = 1_usize;
        let end = expression
            .find(|character| {
                match character {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                depth == 0
            })
            .unwrap_or_else(|| panic!("{name} has an unclosed expression"));
        document.push_str(&web_expression(&expression[..end]));
        rest = &expression[end + 1..];
    }
}

fn web_expression(expression: &str) -> String {
    if expression.starts_with("TITLE_CAST_CREDIT_KINDS.map(") {
        return r#""actor", "voice_actor""#.to_string();
    }
    let value = web_const(expression);
    if value.starts_with('`') {
        return web_document(expression);
    }
    value
        .split_once(';')
        .unwrap_or_else(|| panic!("{expression} never ends"))
        .0
        .to_string()
}

async fn run_as(ctx: &TestContext, user: &User, query: &str, variables: Value) -> Value {
    let request = graphql_turbo::Request::new(query)
        .variables(Variables::from_json(variables))
        .data(user.clone());
    let response = ctx.schema.execute(request).await;
    serde_json::to_value(&response).expect("serialize gql response")
}

fn first_reason(body: &Value) -> &str {
    body["errors"][0]["extensions"]["reason"]
        .as_str()
        .unwrap_or_else(|| panic!("expected a coded refusal: {body}"))
}

fn series_library() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Series)
}

fn movie_library() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
}

/// A caller who may only look at and request titles in `library_id`.
fn requester(library_id: &str) -> User {
    viewer(
        &[library_id],
        &[LibraryPermission::View, LibraryPermission::Request],
    )
}

async fn configure_download_client(ctx: &TestContext) {
    let created = gql(
        ctx,
        r#"mutation($input: CreateDownloadClientConfigInput!) {
            createDownloadClientConfig(input: $input) { id }
        }"#,
        json!({ "input": {
            "name": "Synthetic Client", "clientType": "nzbget", "config": [], "isEnabled": true
        } }),
    )
    .await;
    assert_no_errors(&created);
}

/// A series with one season and one episode.
async fn seed_series(ctx: &TestContext, name: &str) -> Title {
    let title = create_catalog_title(ctx, name, MediaFacet::Series, vec![], vec![], true).await;
    let season = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season");
    create_series_scan_episode(ctx, &title, &season, "1", "1", "S01E01").await;
    title
}

async fn move_to_other_series_library(ctx: &TestContext, title: &Title) {
    sqlx::query(
        "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
         VALUES (?, 'series', 'Other Series', 'other-series', '2026-01-01T00:00:00Z',
                 '2026-01-01T00:00:00Z')",
    )
    .bind(OTHER_LIBRARY)
    .execute(ctx.db.pool())
    .await
    .expect("insert the other library");
    sqlx::query("UPDATE titles SET library_id = ? WHERE id = ?")
        .bind(OTHER_LIBRARY)
        .bind(&title.id)
        .execute(ctx.db.pool())
        .await
        .expect("move the other title");
}

#[tokio::test]
async fn any_signed_in_caller_reads_whether_setup_is_complete() {
    const SETUP_COMPLETE: &str = "query { setupStatus { setupComplete } }";
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let as_admin = gql(&ctx, SETUP_COMPLETE, json!({})).await;
    assert_no_errors(&as_admin);

    for caller in [requester(&series_library()), viewer(&[], &[])] {
        let body = run_as(&ctx, &caller, SETUP_COMPLETE, json!({})).await;
        assert_no_errors(&body);
        assert_eq!(body["data"], as_admin["data"]);
    }

    let anonymous = schema_exec(&ctx, SETUP_COMPLETE, None).await;
    assert!(
        anonymous["errors"].is_array(),
        "a caller who is not signed in is refused: {anonymous}"
    );
}

#[tokio::test]
async fn whether_a_download_client_exists_needs_privileged_access_to_a_library() {
    const HAS_DOWNLOAD_CLIENTS: &str = "query { setupStatus { hasDownloadClients } }";
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    configure_download_client(&ctx).await;
    let library = series_library();

    for permission in [
        LibraryPermission::ManageTitles,
        LibraryPermission::ManageLibrary,
    ] {
        let manager = viewer(&[library.as_str()], &[LibraryPermission::View, permission]);
        let body = run_as(&ctx, &manager, HAS_DOWNLOAD_CLIENTS, json!({})).await;
        assert_no_errors(&body);
        assert_eq!(body["data"]["setupStatus"]["hasDownloadClients"], true);
    }

    for caller in [requester(&library), viewer(&[], &[])] {
        let body = run_as(&ctx, &caller, HAS_DOWNLOAD_CLIENTS, json!({})).await;
        assert_eq!(
            first_reason(&body),
            "INTEGRATION_ACTION_PERMISSION_DENIED",
            "{body}"
        );
    }
}

#[tokio::test]
async fn whether_an_indexer_exists_stays_with_the_app_settings_permissions() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let library = series_library();
    let manager = viewer(
        &[library.as_str()],
        &[
            LibraryPermission::View,
            LibraryPermission::ManageTitles,
            LibraryPermission::ManageLibrary,
        ],
    );

    for query in [
        "query { setupStatus { hasIndexers } }",
        "query { setupStatus { hasDownloadClients hasIndexers } }",
    ] {
        let body = run_as(&ctx, &manager, query, json!({})).await;
        assert_eq!(
            first_reason(&body),
            "INTEGRATION_ACTION_PERMISSION_DENIED",
            "{query}: {body}"
        );
    }
}

#[tokio::test]
async fn a_member_who_may_view_and_request_opens_a_series_page() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let shown = seed_series(&ctx, "Emberfall Watch").await;
    let elsewhere = seed_series(&ctx, "Cinderwake Watch").await;
    move_to_other_series_library(&ctx, &elsewhere).await;
    let member = requester(&series_library());
    let query = web_document("seriesSidePanelOverviewQuery");
    let variables = |title: &Title, include_privileged: bool| {
        json!({
            "id": title.id,
            "blocklistLimit": 300,
            "includePrivileged": include_privileged,
        })
    };

    let own = run_as(&ctx, &member, &query, variables(&shown, false)).await;
    assert_no_errors(&own);
    assert_eq!(own["data"]["title"]["id"], shown.id, "{own}");
    assert_eq!(
        own["data"]["title"]["collections"].as_array().map(Vec::len),
        Some(1),
        "the season is listed: {own}"
    );
    assert!(own["data"].get("setupStatus").is_none(), "{own}");

    let other = run_as(&ctx, &member, &query, variables(&elsewhere, false)).await;
    assert!(
        other["errors"].is_array(),
        "a title in a library the member cannot view is refused: {other}"
    );
    assert!(
        !other.to_string().contains("Cinderwake"),
        "nothing about it is told: {other}"
    );

    let privileged = run_as(&ctx, &member, &query, variables(&shown, true)).await;
    assert_eq!(
        first_reason(&privileged),
        "AUTHORIZATION_LIBRARY_ACCESS_DENIED",
        "{privileged}"
    );
}

#[tokio::test]
async fn a_title_manager_opens_a_series_page_with_its_privileged_parts() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    configure_download_client(&ctx).await;
    let title = seed_series(&ctx, "Emberfall Watch").await;
    let library = series_library();
    let manager = viewer(
        &[library.as_str()],
        &[LibraryPermission::View, LibraryPermission::ManageTitles],
    );

    let body = run_as(
        &ctx,
        &manager,
        &web_document("seriesSidePanelOverviewQuery"),
        json!({ "id": title.id, "blocklistLimit": 300, "includePrivileged": true }),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["title"]["id"], title.id);
    assert_eq!(body["data"]["setupStatus"]["hasDownloadClients"], true);
    assert_eq!(body["data"]["titleReleaseBlocklist"], json!([]));
}

#[tokio::test]
async fn a_member_who_may_view_and_request_opens_a_movie_panel() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let title =
        create_catalog_title(&ctx, "Emberfall", MediaFacet::Movie, vec![], vec![], true).await;
    let member = requester(&movie_library());

    let panel = run_as(
        &ctx,
        &member,
        &web_document("movieSidePanelTitleQuery"),
        json!({ "id": title.id }),
    )
    .await;
    assert_no_errors(&panel);
    assert_eq!(panel["data"]["title"]["id"], title.id);

    let overview = run_as(
        &ctx,
        &member,
        &web_document("movieSidePanelOverviewQuery"),
        json!({ "id": title.id, "blocklistLimit": 300, "includePrivileged": false }),
    )
    .await;
    assert_no_errors(&overview);
    assert_eq!(overview["data"]["title"]["id"], title.id);

    let outsider = requester(&series_library());
    let refused = run_as(
        &ctx,
        &outsider,
        &web_document("movieSidePanelTitleQuery"),
        json!({ "id": title.id }),
    )
    .await;
    assert!(refused["errors"].is_array(), "{refused}");
}
