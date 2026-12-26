use super::*;
use scryer_application::{
    DiscoveryDismissalRecord, DiscoveryDismissalRepository, DiscoveryItemRecord,
    DiscoveryRepository, DiscoverySectionRecord, DiscoverySyncRunRecord, DiscoverySyncStateRecord,
};
use scryer_infrastructure_metadata::discovery::store::DiscoveryStore;

const PUBLIC_RUN_ID: &str = "dismissal-public-run";
const FIRST_FILM: &str = "tmdb:movie:7001";
/// More films, so the rail stays long enough to show without the first.
const OTHER_FILMS: std::ops::Range<i32> = 7100..7120;
const A_SERIES: &str = "tvdb:series:7003";

/// A test context whose app reads discovery and dismissals from the real
/// SQLite store, with a public rail of films and a series.
async fn dismissal_context() -> TestContext {
    let mut ctx = TestContext::new().await;
    let store = DiscoveryStore::new(ctx.db.datastore());
    seed_public_feed(&store).await;
    let discovery = std::sync::Arc::new(store);
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_discovery_store(discovery.clone())
            .with_discovery_dismissal_store(discovery)
    });
    ctx.schema = scryer_interface::build_schema(app.clone(), ctx.auth_runtime.clone())
        .expect("the schema is valid");
    ctx.app = app;
    ctx
}

async fn seed_public_feed(store: &DiscoveryStore) {
    let stamp = Utc::now();
    store
        .upsert_discovery_sync_run(&DiscoverySyncRunRecord {
            id: PUBLIC_RUN_ID.to_string(),
            kind: "public_feed".to_string(),
            status: "complete".to_string(),
            trigger_source: "scheduled_interval".to_string(),
            region: "US".to_string(),
            language: "eng".to_string(),
            subject_count: 0,
            subject_fingerprint: None,
            previous_subject_fingerprint: None,
            base_generation_id: None,
            changed_subject_count: 0,
            affected_target_count: 0,
            smg_request_id: None,
            smg_status: Some("complete".to_string()),
            discovery_index_watermark: None,
            page_count: None,
            item_count: Some(22),
            facet_count: Some(0),
            acknowledged_at: None,
            error_text: None,
            started_at: Some(stamp),
            completed_at: Some(stamp),
            created_at: stamp,
            updated_at: stamp,
        })
        .await
        .expect("seed run");
    store
        .replace_discovery_sections(
            PUBLIC_RUN_ID,
            &[DiscoverySectionRecord {
                id: format!("{PUBLIC_RUN_ID}:popular"),
                run_id: PUBLIC_RUN_ID.to_string(),
                section_id: "popular".to_string(),
                section_type: "POPULAR".to_string(),
                surface: "public".to_string(),
                title: "Synthetic Popular".to_string(),
                sort_index: 0,
                created_at: stamp,
                updated_at: stamp,
            }],
        )
        .await
        .expect("seed section");
    let mut items = vec![
        public_item(FIRST_FILM, "movie", 0),
        public_item(A_SERIES, "series", 1),
    ];
    items.extend(
        OTHER_FILMS
            .zip(2..)
            .map(|(id, index)| public_item(&format!("tmdb:movie:{id}"), "movie", index)),
    );
    store
        .replace_discovery_items(PUBLIC_RUN_ID, &items)
        .await
        .expect("seed items");
    store
        .upsert_discovery_sync_state(&DiscoverySyncStateRecord {
            last_public_feed_generation_id: Some(PUBLIC_RUN_ID.to_string()),
            last_public_feed_completed_at: Some(stamp),
            updated_at: stamp,
            ..DiscoverySyncStateRecord::default()
        })
        .await
        .expect("seed state");
}

fn public_item(target_key: &str, kind: &str, sort_index: i32) -> DiscoveryItemRecord {
    let stamp = "2026-06-25T00:00:00Z";
    serde_json::from_value(json!({
        "id": format!("{PUBLIC_RUN_ID}:{target_key}"),
        "run_id": PUBLIC_RUN_ID,
        "base_generation_id": PUBLIC_RUN_ID,
        "source_run_kind": "public_feed",
        "section_id": "popular",
        "sort_index": sort_index,
        "target_key": target_key,
        "target_kind": kind,
        "content_type": kind,
        "resolved": true,
        "display_title": format!("Synthetic Title {sort_index}"),
        "sort_title": format!("Synthetic Title {sort_index}"),
        "year": 2000 + sort_index,
        "poster_url": format!("https://images.example.test/{sort_index}.jpg"),
        "canonical_tags": [],
        "is_adult": false,
        "content_ratings": [],
        "rating_sources": [],
        "external_ratings": [],
        "external_ids": [],
        "status_tags": [],
        "source_tags": [],
        "sources": [],
        "relation_types": [],
        "relation_subtypes": [],
        "chart_signals": [],
        "provider_signals": [],
        "rank_components": [],
        "matched_subjects": [],
        "matched_subject_titles": [],
        "matched_subject_count": 0,
        "library_provenance": [],
        "owned_in_input": false,
        "person_ids": [],
        "facet_terms": [],
        "context_terms": [],
        "change_subject_keys": [],
        "removed_subject_keys": [],
        "created_at": stamp,
        "updated_at": stamp,
    }))
    .expect("synthetic public item")
}

/// A stored user who may discover films only.
async fn film_viewer(ctx: &TestContext, username: &str) -> User {
    let mut user = ctx
        .users
        .create(
            User {
                id: Id::new().0,
                username: username.to_string(),
                password_hash: None,
                password_change_required: false,
                account_kind: Default::default(),
                authorization: Default::default(),
            },
            Default::default(),
        )
        .await
        .expect("create viewer");
    user.authorization = UserAuthorization {
        app: AppPermissionMask::NONE,
        libraries: HashMap::from([(
            scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            LibraryPermissionMask::from_permissions([
                LibraryPermission::View,
                LibraryPermission::Request,
            ]),
        )]),
        default_library: LibraryPermissionMask::NONE,
        actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
        login_status: Default::default(),
        loaded: true,
        caller: Default::default(),
    };
    user
}

/// Every title the viewer's home shows, featured one included.
async fn shown_on_home(ctx: &TestContext, viewer: &User) -> Vec<String> {
    let body = schema_exec(
        ctx,
        "{ discoveryHomeCards(input: { includePersonalized: false }) {
            heroItem { targetKey }
            publicSections { items { targetKey } }
        } }",
        Some(viewer.clone()),
    )
    .await;
    assert_no_errors(&body);
    let home = &body["data"]["discoveryHomeCards"];
    let sections = home["publicSections"].as_array().expect("public sections");
    assert!(!sections.is_empty(), "the rail is long enough to show");
    let mut keys = sections
        .iter()
        .flat_map(|section| section["items"].as_array().expect("items"))
        .chain([&home["heroItem"]])
        .filter_map(|item| item["targetKey"].as_str())
        .map(str::to_string)
        .collect::<Vec<_>>();
    keys.sort();
    keys.dedup();
    keys
}

async fn dismissed_list(ctx: &TestContext, viewer: &User) -> Value {
    let body = schema_exec(
        ctx,
        "{ myDismissedDiscoveryItems(limit: 10) {
            totalCount items { targetKey facet displayTitle year }
        } }",
        Some(viewer.clone()),
    )
    .await;
    assert_no_errors(&body);
    body["data"]["myDismissedDiscoveryItems"].clone()
}

#[tokio::test]
async fn graphql_dismissals_belong_to_the_signed_in_user() {
    let ctx = dismissal_context().await;
    let viewer = film_viewer(&ctx, "dismissal-viewer").await;
    let other = film_viewer(&ctx, "dismissal-other").await;
    let everything = shown_on_home(&ctx, &viewer).await;
    assert!(everything.iter().any(|key| key == FIRST_FILM));

    let body = schema_exec(
        &ctx,
        r#"mutation { dismissMyDiscoveryItems(input: { targetKeys: ["tmdb:movie:7001"] }) {
            dismissedTargetKeys unknownTargetKeys
        } }"#,
        Some(viewer.clone()),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["dismissMyDiscoveryItems"],
        json!({ "dismissedTargetKeys": [FIRST_FILM], "unknownTargetKeys": [] })
    );
    assert!(
        !shown_on_home(&ctx, &viewer)
            .await
            .iter()
            .any(|key| key == FIRST_FILM)
    );
    assert_eq!(
        dismissed_list(&ctx, &viewer).await,
        json!({ "totalCount": 1, "items": [{
            "targetKey": FIRST_FILM,
            "facet": "MOVIE",
            "displayTitle": "Synthetic Title 0",
            "year": 2000,
        }] })
    );

    // Another user keeps the title, sees an empty list, and cannot restore
    // what is not theirs.
    assert_eq!(shown_on_home(&ctx, &other).await, everything);
    assert_eq!(
        dismissed_list(&ctx, &other).await,
        json!({ "totalCount": 0, "items": [] })
    );
    for mutation in [
        r#"mutation { restoreMyDiscoveryItems(targetKeys: ["tmdb:movie:7001"]) { restoredCount } }"#,
        "mutation { restoreAllMyDiscoveryItems { restoredCount } }",
    ] {
        let body = schema_exec(&ctx, mutation, Some(other.clone())).await;
        assert_no_errors(&body);
    }
    assert_eq!(dismissed_list(&ctx, &viewer).await["totalCount"], 1);

    let body = schema_exec(
        &ctx,
        r#"mutation { restoreMyDiscoveryItems(targetKeys: ["tmdb:movie:7001"]) { restoredCount } }"#,
        Some(viewer.clone()),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["restoreMyDiscoveryItems"]["restoredCount"], 1,
        "{body}"
    );
    assert_eq!(shown_on_home(&ctx, &viewer).await, everything);
}

#[tokio::test]
async fn graphql_dismissals_need_a_signed_in_user() {
    let ctx = dismissal_context().await;
    for operation in [
        r#"mutation { dismissMyDiscoveryItems(input: { targetKeys: ["tmdb:movie:7001"] }) { dismissedTargetKeys } }"#,
        r#"mutation { restoreMyDiscoveryItems(targetKeys: ["tmdb:movie:7001"]) { restoredCount } }"#,
        "mutation { restoreAllMyDiscoveryItems { restoredCount } }",
        "{ myDismissedDiscoveryItems { totalCount } }",
    ] {
        let body = schema_exec(&ctx, operation, None).await;
        assert!(body["errors"].is_array(), "{operation}: {body}");
    }
}

#[tokio::test]
async fn graphql_dismissing_a_title_out_of_view_is_refused_or_skipped() {
    let ctx = dismissal_context().await;
    let viewer = film_viewer(&ctx, "dismissal-scope").await;

    // A series the viewer has no library for reads like one that is missing.
    for key in [A_SERIES, "tmdb:movie:1"] {
        let body = schema_exec(
            &ctx,
            &format!(
                r#"mutation {{ dismissMyDiscoveryItems(input: {{ targetKeys: ["{key}"] }}) {{ dismissedTargetKeys }} }}"#
            ),
            Some(viewer.clone()),
        )
        .await;
        assert_eq!(
            body["errors"][0]["extensions"]["reason"], "DISCOVERY_DISMISSAL_TARGET_UNKNOWN",
            "{body}"
        );
    }
    let body = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{ dismissMyDiscoveryItems(input: {{ targetKeys: ["{A_SERIES}", "{FIRST_FILM}"], skipUnknown: true }}) {{ dismissedTargetKeys unknownTargetKeys }} }}"#
        ),
        Some(viewer.clone()),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["dismissMyDiscoveryItems"],
        json!({ "dismissedTargetKeys": [FIRST_FILM], "unknownTargetKeys": [A_SERIES] })
    );

    let too_many = (0..201)
        .map(|index| format!("\"tmdb:movie:{index}\""))
        .collect::<Vec<_>>()
        .join(",");
    let body = schema_exec(
        &ctx,
        &format!(
            "mutation {{ dismissMyDiscoveryItems(input: {{ targetKeys: [{too_many}], skipUnknown: true }}) {{ dismissedTargetKeys }} }}"
        ),
        Some(viewer),
    )
    .await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"], "DISCOVERY_DISMISSAL_BATCH_TOO_LARGE",
        "{body}"
    );
}

#[tokio::test]
async fn stored_dismissals_keep_the_newest_and_follow_their_user() {
    let ctx = dismissal_context().await;
    let viewer = film_viewer(&ctx, "dismissal-stored").await;
    let store = DiscoveryStore::new(ctx.db.datastore());
    let start = chrono::DateTime::parse_from_rfc3339("2026-06-25T00:00:00Z")
        .expect("stamp")
        .with_timezone(&Utc);
    for index in 0..4 {
        store
            .dismiss_discovery_titles(
                &viewer.id,
                &[DiscoveryDismissalRecord {
                    target_key: format!("tmdb:movie:{index}"),
                    facet: MediaFacet::Movie,
                    display_title: format!("Synthetic Title {index}"),
                    year: None,
                    dismissed_at: start + Duration::seconds(index),
                }],
                3,
            )
            .await
            .expect("dismiss");
    }
    assert_eq!(
        store
            .dismissed_discovery_target_keys(&viewer.id, 10)
            .await
            .expect("keys"),
        ["tmdb:movie:3", "tmdb:movie:2", "tmdb:movie:1"],
        "the oldest went first"
    );
    let page = store
        .list_dismissed_discovery_titles(&viewer.id, 1, 1)
        .await
        .expect("page");
    assert_eq!(page.total_count, 3);
    assert_eq!(page.items[0].target_key, "tmdb:movie:2");

    ctx.users.delete(&viewer.id).await.expect("delete viewer");
    assert!(
        store
            .dismissed_discovery_target_keys(&viewer.id, 10)
            .await
            .expect("keys")
            .is_empty()
    );
}
