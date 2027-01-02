use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use chrono::{Duration, Utc};
use scryer_application::lists::{
    ListExclusionRepository, ListMembershipRepository, ListSubscriptionQuery,
    ListSubscriptionRepository, UserListAccountRepository, UserListPolicyRepository,
};
use scryer_domain::{
    ExternalId, ListAccountCredential, ListCounts, ListExclusion, ListExclusionScope,
    ListMembership, ListMembershipState, ListMode, ListOnLeave, ListPolicy, ListRoute, ListScope,
    ListSource, ListSourceOrigin, ListSubscription, ListSyncRun, ListSyncRunOutcome, ListSyncState,
    ListSyncStatus, MediaFacet, UserListAccount, UserListAccountStatus, UserListPolicy,
};
use sqlx::sqlite::SqlitePoolOptions;

use super::ListStore;
use crate::encryption::EncryptionKey;
use crate::queries::sql_runtime::{SqlArg, SqlRuntime, StoreDatastore};

const OWNER: &str = "member-under-test";
const OTHER_MEMBER: &str = "second-member-under-test";
const LIBRARY: &str = "library-under-test";

async fn test_store(key: Option<EncryptionKey>) -> ListStore {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool, None, true,
    )
    .await
    .expect("fresh migrations should apply");
    let datastore = StoreDatastore::Sqlite {
        pool,
        writer_gate: Arc::new(tokio::sync::Mutex::new(())),
    };
    for user in [OWNER, OTHER_MEMBER] {
        SqlRuntime::execute_write(
            &datastore,
            "seed_user",
            "INSERT INTO users (id, username, password_hash, password_change_required, account_kind, status)
             VALUES ({}, {}, {}, {}, {}, {})",
            vec![
                SqlArg::Text(user.to_string()),
                SqlArg::Text(user.to_string()),
                SqlArg::OptText(None),
                SqlArg::Bool(false),
                SqlArg::Text("local".to_string()),
                SqlArg::Text("active".to_string()),
            ],
        )
        .await
        .expect("seed the user row");
    }
    SqlRuntime::execute_write(
        &datastore,
        "seed_library",
        "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
         VALUES ({}, {}, {}, {}, {}, {}, {})",
        vec![
            SqlArg::Text(LIBRARY.to_string()),
            SqlArg::Text("movie".to_string()),
            SqlArg::Text("Under test".to_string()),
            SqlArg::Text("under-test".to_string()),
            SqlArg::Bool(false),
            SqlArg::Timestamp(Utc::now()),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await
    .expect("seed the library row");
    ListStore::new(datastore, Arc::new(RwLock::new(key)))
}

fn subscription(id: &str, scope: ListScope, owner: &str) -> ListSubscription {
    let now = Utc::now();
    ListSubscription {
        id: id.to_string(),
        scope,
        owner_user_id: owner.to_string(),
        source: ListSource {
            provider: "fixture-provider".into(),
            source_type: "user_list".into(),
            // Each subscription follows its own list: two public follows of
            // one source cannot coexist.
            params: BTreeMap::from([("list_id".to_string(), format!("fixture-list-{id}"))]),
            origin: ListSourceOrigin::ProviderFetch,
        },
        name: "Fixture List".into(),
        provider_url: Some("https://provider.example/lists/fixture-list-1".into()),
        kinds: vec![MediaFacet::Movie],
        enabled: true,
        mode: ListMode::Add,
        routes: vec![ListRoute {
            kind: MediaFacet::Movie,
            library_id: LIBRARY.into(),
            quality_profile_id: Some("profile-1".into()),
            root_folder_id: None,
            monitor_type: "all".into(),
            min_availability: Some("released".into()),
            use_season_folders: None,
            release_numbering: None,
            tags: vec!["fixture".into()],
            required_audio_languages: None,
            preferred_audio_languages: None,
        }],
        filters: vec![],
        max_per_sync: Some(25),
        on_leave: ListOnLeave::Keep,
        interval_seconds: 12 * 3600,
        sync: ListSyncStatus::default(),
        counts: ListCounts::default(),
        credential_id: None,
        created_at: now,
        updated_at: now,
    }
}

fn membership(
    subscription_id: &str,
    item_key: &str,
    seen_at: chrono::DateTime<Utc>,
) -> ListMembership {
    ListMembership {
        series_movie: None,
        subscription_id: subscription_id.into(),
        item_key: item_key.into(),
        rank: Some(1),
        season: None,
        display_title: None,
        year: None,
        external_ids: vec![ExternalId::new("tmdb", format!("id-{item_key}"))],
        smg_title_id: None,
        is_adult: None,
        title_id: None,
        request_id: None,
        kind: MediaFacet::Movie,
        state: ListMembershipState::Unresolved,
        state_reason: None,
        added_by_list: false,
        first_seen_at: seen_at,
        last_seen_at: seen_at,
        left_at: None,
        left_handled: false,
    }
}

#[tokio::test]
async fn series_movie_membership_round_trips_separate_canonical_and_parent_identity() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(
        &store,
        subscription("movie-list", ListScope::Public, OWNER),
    )
    .await
    .unwrap();
    let mut row = membership("movie-list", "selected-movie", Utc::now());
    row.smg_title_id = Some(3021408);
    row.kind = MediaFacet::Anime;
    row.series_movie = Some(scryer_domain::ListSeriesMovieTarget {
        parent_smg_id: 42,
        parent_tvdb_id: Some(43),
        parent_name: "Synthetic parent".into(),
        link_id: Some("movie-link".into()),
    });
    store.upsert_many(&[row.clone()]).await.unwrap();
    let stored = store.list_by_subscription("movie-list").await.unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].smg_title_id, row.smg_title_id);
    assert_eq!(stored[0].series_movie, row.series_movie);
    row.series_movie = None;
    store.upsert_many(&[row]).await.unwrap();
    assert!(
        store.list_by_subscription("movie-list").await.unwrap()[0]
            .series_movie
            .is_none()
    );
}

#[tokio::test]
async fn vocabulary_cache_round_trip_timestamp_only_and_primary_key_plan() {
    use scryer_application::lists::vocabulary::{
        CanonicalTagCategory, VocabularyEntry, VocabularySnapshot,
    };
    let store = test_store(None).await;
    assert!(store.vocabulary_cache().await.unwrap().is_none());
    let mut snapshot = VocabularySnapshot {
        version: "v1".into(),
        entries: vec![VocabularyEntry {
            key: "canonical:genre:action".into(),
            category: CanonicalTagCategory::Genre,
            name: "Action".into(),
            aliases: vec![],
        }],
        checked_at: Utc::now(),
        jitter_seconds: 42,
    };
    store.save_vocabulary_cache(&snapshot, false).await.unwrap();
    let loaded = store.vocabulary_cache().await.unwrap().unwrap();
    assert_eq!(loaded.entries, snapshot.entries);
    snapshot.checked_at += Duration::hours(1);
    snapshot.entries.clear(); // Timestamp-only updates must not rewrite payload.
    store.save_vocabulary_cache(&snapshot, true).await.unwrap();
    let checked = store.vocabulary_cache().await.unwrap().unwrap();
    assert_eq!(checked.entries, loaded.entries);
    assert_eq!(
        checked.checked_at.timestamp(),
        snapshot.checked_at.timestamp()
    );
    snapshot.version = "v2".into();
    snapshot.entries = loaded.entries;
    store.save_vocabulary_cache(&snapshot, false).await.unwrap();
    assert_eq!(
        store.vocabulary_cache().await.unwrap().unwrap().version,
        "v2"
    );
    let plans = SqlRuntime::fetch_all(store.datastore.read_exec(), "EXPLAIN QUERY PLAN SELECT version, payload_json, checked_at, jitter_seconds FROM canonical_tag_vocabulary_cache WHERE id = 'canonical'", &[]).await.unwrap();
    assert!(
        plans
            .iter()
            .any(|row| row.text("detail").unwrap().contains("USING INDEX"))
    );
}

#[tokio::test]
async fn subscription_round_trips_with_routes_and_update_replaces_them() {
    let store = test_store(None).await;
    let created =
        ListSubscriptionRepository::create(&store, subscription("sub-1", ListScope::Public, OWNER))
            .await
            .expect("create");
    let loaded = ListSubscriptionRepository::get_by_id(&store, "sub-1")
        .await
        .expect("get")
        .expect("present");
    assert_eq!(loaded.routes, created.routes);
    assert_eq!(loaded.source, created.source);
    assert_eq!(loaded.max_per_sync, Some(25));
    assert_eq!(loaded.sync.state, ListSyncState::New);

    let mut edited = loaded.clone();
    edited.name = "Renamed Fixture".into();
    edited.routes = vec![ListRoute {
        kind: MediaFacet::Movie,
        library_id: LIBRARY.into(),
        quality_profile_id: None,
        root_folder_id: None,
        monitor_type: "none".into(),
        min_availability: None,
        use_season_folders: Some(true),
        release_numbering: None,
        tags: vec![],
        required_audio_languages: Some(Vec::new()),
        preferred_audio_languages: Some(vec!["original".into(), "jpn".into()]),
    }];
    let updated = ListSubscriptionRepository::update(&store, edited)
        .await
        .expect("update");
    assert_eq!(updated.name, "Renamed Fixture");
    assert_eq!(updated.routes.len(), 1);
    assert_eq!(updated.routes[0].monitor_type, "none");
    assert_eq!(updated.routes[0].use_season_folders, Some(true));
    let reloaded = ListSubscriptionRepository::get_by_id(&store, "sub-1")
        .await
        .expect("get")
        .expect("present");
    assert_eq!(
        reloaded.routes[0].required_audio_languages,
        Some(Vec::new()),
        "an empty required list is stored, distinct from inherit"
    );
    assert_eq!(
        reloaded.routes[0].preferred_audio_languages,
        Some(vec!["original".to_string(), "jpn".to_string()])
    );
    assert_eq!(
        loaded.routes[0].required_audio_languages, None,
        "an inheriting route reads back as inheriting"
    );
}

#[tokio::test]
async fn batched_subscription_read_matches_the_single_reads() {
    let store = test_store(None).await;
    for (id, scope, owner) in [
        ("batch-public", ListScope::Public, OWNER),
        ("batch-personal", ListScope::Personal, OWNER),
        ("batch-other", ListScope::Personal, OTHER_MEMBER),
    ] {
        ListSubscriptionRepository::create(&store, subscription(id, scope, owner))
            .await
            .expect("create");
    }
    for asked in [
        Vec::new(),
        vec!["batch-personal".to_string()],
        vec![
            "batch-other".to_string(),
            "batch-unknown".to_string(),
            "batch-public".to_string(),
            "batch-personal".to_string(),
        ],
    ] {
        let mut batched = ListSubscriptionRepository::get_by_ids(&store, &asked)
            .await
            .expect("batched read")
            .into_iter()
            .map(|subscription| format!("{subscription:?}"))
            .collect::<Vec<_>>();
        batched.sort();
        let mut expected = Vec::new();
        for id in &asked {
            if let Some(subscription) = ListSubscriptionRepository::get_by_id(&store, id)
                .await
                .expect("single read")
            {
                expected.push(format!("{subscription:?}"));
            }
        }
        expected.sort();
        assert_eq!(batched, expected);
    }
}

#[tokio::test]
async fn list_filters_by_scope_and_owner_without_leaking_other_members() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(&store, subscription("public-1", ListScope::Public, OWNER))
        .await
        .expect("create public");
    ListSubscriptionRepository::create(
        &store,
        subscription("personal-owner", ListScope::Personal, OWNER),
    )
    .await
    .expect("create personal");
    ListSubscriptionRepository::create(
        &store,
        subscription("personal-other", ListScope::Personal, OTHER_MEMBER),
    )
    .await
    .expect("create other personal");

    let public: Vec<_> = ListSubscriptionRepository::list(&store, ListSubscriptionQuery::public())
        .await
        .expect("list public")
        .into_iter()
        .map(|subscription| subscription.id)
        .collect();
    assert_eq!(public, vec!["public-1"]);

    let mine: Vec<_> =
        ListSubscriptionRepository::list(&store, ListSubscriptionQuery::personal_for(OWNER))
            .await
            .expect("list personal")
            .into_iter()
            .map(|subscription| subscription.id)
            .collect();
    assert_eq!(mine, vec!["personal-owner"]);
}

#[tokio::test]
async fn due_selection_respects_enabled_next_and_pause() {
    let store = test_store(None).await;
    let now = Utc::now();
    for (id, enabled, next_at, paused_until) in [
        ("never-synced", true, None, None),
        ("due", true, Some(now - Duration::minutes(1)), None),
        ("not-yet", true, Some(now + Duration::hours(1)), None),
        (
            "paused",
            true,
            Some(now - Duration::minutes(1)),
            Some(now + Duration::hours(1)),
        ),
        ("disabled", false, Some(now - Duration::minutes(1)), None),
    ] {
        let mut subscription = subscription(id, ListScope::Public, OWNER);
        subscription.enabled = enabled;
        ListSubscriptionRepository::create(&store, subscription)
            .await
            .expect("create");
        store
            .record_sync(
                id,
                &ListSyncStatus {
                    state: ListSyncState::Ok,
                    next_at,
                    paused_until,
                    ..ListSyncStatus::default()
                },
                &ListCounts::default(),
            )
            .await
            .expect("record sync");
    }
    let mut due: Vec<_> = store
        .list_due(now, 50)
        .await
        .expect("list due")
        .into_iter()
        .map(|subscription| subscription.id)
        .collect();
    due.sort();
    assert_eq!(due, vec!["due", "never-synced"]);
}

/// The scheduler's existence check answers exactly what the due listing
/// would: nothing due while every subscription waits, paused or disabled,
/// and due as soon as one is.
#[tokio::test]
async fn has_due_agrees_with_the_due_listing() {
    let store = test_store(None).await;
    let now = Utc::now();
    assert!(!store.has_due(now).await.expect("has due on empty"));
    for (id, enabled, next_at, paused_until) in [
        ("not-yet", true, Some(now + Duration::hours(1)), None),
        (
            "paused",
            true,
            Some(now - Duration::minutes(1)),
            Some(now + Duration::hours(1)),
        ),
        ("disabled", false, Some(now - Duration::minutes(1)), None),
    ] {
        let mut subscription = subscription(id, ListScope::Public, OWNER);
        subscription.enabled = enabled;
        ListSubscriptionRepository::create(&store, subscription)
            .await
            .expect("create");
        store
            .record_sync(
                id,
                &ListSyncStatus {
                    state: ListSyncState::Ok,
                    next_at,
                    paused_until,
                    ..ListSyncStatus::default()
                },
                &ListCounts::default(),
            )
            .await
            .expect("record sync");
    }
    assert!(store.list_due(now, 50).await.expect("list due").is_empty());
    assert!(!store.has_due(now).await.expect("has due while waiting"));
    assert!(
        store
            .has_due(now + Duration::hours(2))
            .await
            .expect("has due later"),
        "a waiting subscription becomes due once its time passes"
    );
    assert!(
        !store
            .list_due(now + Duration::hours(2), 50)
            .await
            .expect("list due later")
            .is_empty()
    );

    ListSubscriptionRepository::create(
        &store,
        subscription("never-synced", ListScope::Public, OWNER),
    )
    .await
    .expect("create never-synced");
    store
        .record_sync(
            "never-synced",
            &ListSyncStatus {
                state: ListSyncState::Ok,
                next_at: None,
                ..ListSyncStatus::default()
            },
            &ListCounts::default(),
        )
        .await
        .expect("record sync never-synced");
    assert_eq!(store.list_due(now, 50).await.expect("list due").len(), 1);
    assert!(store.has_due(now).await.expect("has due once one is due"));
}

#[tokio::test]
async fn record_sync_persists_counts_and_runs_are_newest_first() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(&store, subscription("sub-1", ListScope::Public, OWNER))
        .await
        .expect("create");
    let counts = ListCounts {
        total: 10,
        in_library: 3,
        added: 2,
        requested: 0,
        held: 1,
        filtered: 2,
        excluded: 1,
        unresolved: 1,
    };
    let now = Utc::now();
    store
        .record_sync(
            "sub-1",
            &ListSyncStatus {
                state: ListSyncState::Fail,
                last_at: Some(now),
                next_at: Some(now + Duration::hours(12)),
                error_message: Some("The list no longer exists or is private".into()),
                error_at: Some(now),
                paused_until: None,
                fetch_fingerprint: Some("etag-1".into()),
            },
            &counts,
        )
        .await
        .expect("record sync");
    let loaded = ListSubscriptionRepository::get_by_id(&store, "sub-1")
        .await
        .expect("get")
        .expect("present");
    assert_eq!(loaded.counts, counts);
    assert_eq!(loaded.sync.state, ListSyncState::Fail);
    assert_eq!(loaded.sync.fetch_fingerprint.as_deref(), Some("etag-1"));

    let mut first = ListSyncRun::started("sub-1", None);
    first.started_at = now - Duration::hours(1);
    first.outcome = ListSyncRunOutcome::Succeeded;
    let mut second = ListSyncRun::started("sub-1", Some("job-run-1".into()));
    second.started_at = now;
    second.outcome = ListSyncRunOutcome::Failed;
    second.error_message = Some("fetch failed".into());
    store
        .record_sync_run(first.clone())
        .await
        .expect("first run");
    store
        .record_sync_run(second.clone())
        .await
        .expect("second run");
    second.finished_at = Some(now + Duration::seconds(5));
    store
        .record_sync_run(second.clone())
        .await
        .expect("finish second run");

    let runs = store.list_sync_runs("sub-1", 10).await.expect("list runs");
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].id, second.id);
    assert_eq!(runs[0].finished_at, second.finished_at);
    assert_eq!(runs[0].outcome, ListSyncRunOutcome::Failed);
    assert_eq!(runs[1].id, first.id);
}

#[tokio::test]
async fn recording_a_sync_does_not_make_the_list_look_edited() {
    let store = test_store(None).await;
    let created_at = Utc::now() - Duration::hours(2);
    let mut created = subscription("sub-1", ListScope::Public, OWNER);
    created.created_at = created_at;
    created.updated_at = created_at;
    ListSubscriptionRepository::create(&store, created)
        .await
        .expect("create");
    let before = ListSubscriptionRepository::get_by_id(&store, "sub-1")
        .await
        .expect("get")
        .expect("present");

    let synced_at = created_at + Duration::hours(1);
    store
        .record_sync(
            "sub-1",
            &ListSyncStatus {
                state: ListSyncState::Ok,
                last_at: Some(synced_at),
                next_at: Some(synced_at + Duration::hours(12)),
                ..ListSyncStatus::default()
            },
            &ListCounts::default(),
        )
        .await
        .expect("record sync");
    let synced = ListSubscriptionRepository::get_by_id(&store, "sub-1")
        .await
        .expect("get")
        .expect("present");
    assert_eq!(
        synced.updated_at, before.updated_at,
        "a sync is not a settings edit"
    );
    assert!(synced.updated_at <= synced.sync.last_at.expect("synced"));

    // A real edit after that sync still stands out.
    let mut edited = synced.clone();
    edited.name = "Renamed Fixture".into();
    edited.updated_at = synced_at + Duration::minutes(5);
    let updated = ListSubscriptionRepository::update(&store, edited)
        .await
        .expect("update");
    assert!(updated.updated_at > updated.sync.last_at.expect("synced"));
}

#[tokio::test]
async fn expiring_sync_runs_removes_only_runs_started_before_the_cutoff() {
    let store = test_store(None).await;
    for id in ["sub-1", "sub-2"] {
        ListSubscriptionRepository::create(&store, subscription(id, ListScope::Public, OWNER))
            .await
            .expect("create");
    }
    let now = Utc::now();
    let cutoff = now - Duration::days(7);
    let run_at = |subscription_id: &str, started_at| {
        let mut run = ListSyncRun::started(subscription_id, None);
        run.started_at = started_at;
        run.outcome = ListSyncRunOutcome::Succeeded;
        run
    };
    let expired = run_at("sub-1", cutoff - Duration::seconds(1));
    let at_cutoff = run_at("sub-1", cutoff);
    let recent = run_at("sub-1", now);
    let other_expired = run_at("sub-2", cutoff - Duration::days(30));
    let other_recent = run_at("sub-2", now - Duration::days(1));
    for run in [&expired, &at_cutoff, &recent, &other_expired, &other_recent] {
        store
            .record_sync_run(run.clone())
            .await
            .expect("record run");
    }

    let deleted = store
        .delete_sync_runs_older_than(cutoff)
        .await
        .expect("expire runs");

    assert_eq!(deleted, 2);
    let kept = |runs: Vec<ListSyncRun>| runs.into_iter().map(|run| run.id).collect::<Vec<_>>();
    assert_eq!(
        kept(store.list_sync_runs("sub-1", 10).await.expect("runs")),
        vec![recent.id.clone(), at_cutoff.id.clone()]
    );
    assert_eq!(
        kept(store.list_sync_runs("sub-2", 10).await.expect("runs")),
        vec![other_recent.id.clone()]
    );
}

#[tokio::test]
async fn deleting_a_subscription_cascades_to_memberships_routes_and_runs() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(&store, subscription("sub-1", ListScope::Public, OWNER))
        .await
        .expect("create");
    let now = Utc::now();
    store
        .upsert_many(&[membership("sub-1", "item-a", now)])
        .await
        .expect("upsert");
    store
        .record_sync_run(ListSyncRun::started("sub-1", None))
        .await
        .expect("run");
    ListSubscriptionRepository::delete(&store, "sub-1")
        .await
        .expect("delete");
    assert!(
        ListSubscriptionRepository::get_by_id(&store, "sub-1")
            .await
            .expect("get")
            .is_none()
    );
    assert!(
        store
            .list_by_subscription("sub-1")
            .await
            .expect("memberships")
            .is_empty()
    );
    assert!(
        store
            .list_sync_runs("sub-1", 10)
            .await
            .expect("runs")
            .is_empty()
    );
    let orphan_routes = SqlRuntime::fetch_all(
        store.datastore.read_exec(),
        "SELECT subscription_id FROM list_subscription_routes WHERE subscription_id = {}",
        &[SqlArg::Text("sub-1".into())],
    )
    .await
    .expect("routes");
    assert!(orphan_routes.is_empty());
}

#[tokio::test]
async fn upsert_keeps_first_seen_and_clears_departure_when_item_returns() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(&store, subscription("sub-1", ListScope::Public, OWNER))
        .await
        .expect("create");
    let first_sync = Utc::now() - Duration::hours(2);
    store
        .upsert_many(&[
            membership("sub-1", "item-a", first_sync),
            membership("sub-1", "item-b", first_sync),
        ])
        .await
        .expect("first upsert");

    // Second sync sees only item-b.
    let second_sync = first_sync + Duration::hours(1);
    let mut refreshed = membership("sub-1", "item-b", second_sync);
    refreshed.display_title = Some("Fixture Title B".into());
    refreshed.year = Some(2031);
    refreshed.state = ListMembershipState::Added;
    refreshed.added_by_list = true;
    refreshed.title_id = Some("title-b".into());
    store
        .upsert_many(&[refreshed])
        .await
        .expect("second upsert");
    let left = store
        .mark_left("sub-1", second_sync, second_sync)
        .await
        .expect("mark left");
    assert_eq!(
        left.iter()
            .map(|row| row.item_key.as_str())
            .collect::<Vec<_>>(),
        vec!["item-a"]
    );

    let rows = store.list_by_subscription("sub-1").await.expect("rows");
    let item_b = rows
        .iter()
        .find(|row| row.item_key == "item-b")
        .expect("item-b");
    assert_eq!(item_b.first_seen_at.timestamp(), first_sync.timestamp());
    assert_eq!(item_b.last_seen_at.timestamp(), second_sync.timestamp());
    assert_eq!(item_b.state, ListMembershipState::Added);
    assert_eq!(item_b.display_title.as_deref(), Some("Fixture Title B"));
    assert_eq!(item_b.year, Some(2031));
    assert!(item_b.left_at.is_none());
    let item_a = rows
        .iter()
        .find(|row| row.item_key == "item-a")
        .expect("item-a");
    assert!(item_a.left_at.is_some());
    assert!(!item_a.left_handled);
    // The active read is the full read without departed rows, in order.
    let active = store
        .list_active_by_subscription("sub-1")
        .await
        .expect("active rows");
    let mut expected_active = rows.clone();
    expected_active.retain(|row| row.left_at.is_none());
    assert_eq!(active, expected_active);
    assert_eq!(active.len(), 1);

    store
        .set_left_handled("sub-1", &["item-a".to_string()])
        .await
        .expect("handled");
    let by_title = store.list_by_title("title-b").await.expect("by title");
    assert_eq!(by_title.len(), 1);
    let by_titles = store
        .list_by_titles(&["title-b".to_string(), "title-missing".to_string()])
        .await
        .expect("by titles");
    assert_eq!(by_titles, by_title);
    assert!(
        store
            .list_by_titles(&[])
            .await
            .expect("no titles")
            .is_empty()
    );

    // Third sync: item-a is back. Its departure is cleared, its first sighting kept.
    let third_sync = second_sync + Duration::hours(1);
    store
        .upsert_many(&[membership("sub-1", "item-a", third_sync)])
        .await
        .expect("third upsert");
    let rows = store.list_by_subscription("sub-1").await.expect("rows");
    let item_a = rows
        .iter()
        .find(|row| row.item_key == "item-a")
        .expect("item-a");
    assert!(item_a.left_at.is_none());
    assert!(!item_a.left_handled);
    assert_eq!(item_a.first_seen_at.timestamp(), first_sync.timestamp());
    // Nothing is newly departed at the third sync's watermark except item-b.
    let left = store
        .mark_left("sub-1", third_sync, third_sync)
        .await
        .expect("mark left");
    assert_eq!(
        left.iter()
            .map(|row| row.item_key.as_str())
            .collect::<Vec<_>>(),
        vec!["item-b"]
    );
}

#[tokio::test]
async fn batched_active_read_matches_per_subscription_reads_in_caller_order() {
    let store = test_store(None).await;
    for id in ["sub-1", "sub-2"] {
        ListSubscriptionRepository::create(&store, subscription(id, ListScope::Public, OWNER))
            .await
            .expect("create");
    }
    let first_sync = Utc::now() - Duration::hours(2);
    store
        .upsert_many(&[
            membership("sub-1", "emberfall", first_sync),
            membership("sub-1", "cinderwake", first_sync),
            membership("sub-2", "ashgrove", first_sync),
            membership("sub-2", "duskmere", first_sync),
        ])
        .await
        .expect("first upsert");
    let second_sync = first_sync + Duration::hours(1);
    store
        .upsert_many(&[membership("sub-2", "duskmere", second_sync)])
        .await
        .expect("second upsert");
    store
        .mark_left("sub-2", second_sync, second_sync)
        .await
        .expect("mark left");

    let order = [
        "sub-2".to_string(),
        "sub-missing".to_string(),
        "sub-1".to_string(),
    ];
    let mut expected = Vec::new();
    for id in &order {
        expected.extend(
            store
                .list_active_by_subscription(id)
                .await
                .expect("active rows"),
        );
    }
    let batched = store
        .list_active_by_subscriptions(&order)
        .await
        .expect("batched active rows");
    assert_eq!(batched, expected);
    assert_eq!(batched.len(), 3, "the departed row is left out");

    // Past one statement's worth of ids, with a repeated id: same rows, same
    // order.
    let mut long_order = Vec::from_fn(2000, |index| format!("sub-filler-{index}"));
    long_order[950] = "sub-2".to_string();
    long_order[1999] = "sub-1".to_string();
    long_order.push("sub-2".to_string());
    assert_eq!(
        store
            .list_active_by_subscriptions(&long_order)
            .await
            .expect("chunked active rows"),
        expected
    );
    assert!(
        store
            .list_active_by_subscriptions(&[])
            .await
            .expect("no subscriptions")
            .is_empty()
    );
}

#[tokio::test]
async fn the_adult_answer_keeps_unknown_apart_from_no_and_follows_the_last_write() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(&store, subscription("sub-1", ListScope::Public, OWNER))
        .await
        .expect("create");
    let answers = [None, Some(false), Some(true)];
    for round in 0..answers.len() {
        let seen_at = Utc::now() + Duration::hours(round as i64);
        let rows = (0..answers.len())
            .map(|index| ListMembership {
                is_adult: answers[(index + round) % answers.len()],
                ..membership("sub-1", &format!("item-{index}"), seen_at)
            })
            .collect::<Vec<_>>();
        store.upsert_many(&rows).await.expect("upsert");
        let mut stored = store.list_by_subscription("sub-1").await.expect("rows");
        stored.sort_by(|a, b| a.item_key.cmp(&b.item_key));
        assert_eq!(
            stored.iter().map(|row| row.is_adult).collect::<Vec<_>>(),
            rows.iter().map(|row| row.is_adult).collect::<Vec<_>>(),
            "round {round}"
        );
    }
}

#[tokio::test]
async fn grouped_title_counts_match_counting_each_subscriptions_rows() {
    let store = test_store(None).await;
    for id in ["sub-1", "sub-2", "sub-3"] {
        ListSubscriptionRepository::create(&store, subscription(id, ListScope::Public, OWNER))
            .await
            .expect("create");
    }
    let with_title =
        |subscription_id: &str, item_key: &str, title_id: Option<&str>, at| ListMembership {
            title_id: title_id.map(str::to_string),
            ..membership(subscription_id, item_key, at)
        };
    let first_sync = Utc::now() - Duration::hours(2);
    store
        .upsert_many(&[
            // Two items in one title count it once; an item with no title
            // is not counted.
            with_title("sub-1", "emberfall", Some("title-a"), first_sync),
            with_title("sub-1", "emberfall-cut", Some("title-a"), first_sync),
            with_title("sub-1", "cinderwake", Some("title-b"), first_sync),
            with_title("sub-1", "unmatched", None, first_sync),
            with_title("sub-2", "ashgrove", Some("title-c"), first_sync),
            with_title("sub-2", "duskmere", Some("title-a"), first_sync),
            // Only departed or untitled rows: absent from the counts.
            with_title("sub-3", "hollowmere", Some("title-d"), first_sync),
            with_title("sub-3", "greyvale", None, first_sync),
        ])
        .await
        .expect("first upsert");
    let second_sync = first_sync + Duration::hours(1);
    store
        .upsert_many(&[
            with_title("sub-2", "duskmere", Some("title-a"), second_sync),
            with_title("sub-3", "greyvale", None, second_sync),
        ])
        .await
        .expect("second upsert");
    for id in ["sub-2", "sub-3"] {
        store
            .mark_left(id, second_sync, second_sync)
            .await
            .expect("mark left");
    }

    let ids = ["sub-1", "sub-2", "sub-3", "sub-missing"].map(str::to_string);
    // The per-subscription read and count the collection list did before.
    let mut expected = std::collections::HashMap::new();
    for id in &ids {
        let titles = store
            .list_by_subscription(id)
            .await
            .expect("rows")
            .into_iter()
            .filter(|row| row.left_at.is_none())
            .filter_map(|row| row.title_id)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        if titles > 0 {
            expected.insert(id.clone(), titles);
        }
    }
    assert_eq!(
        expected,
        std::collections::HashMap::from([("sub-1".to_string(), 2), ("sub-2".to_string(), 1)])
    );
    let counted = store
        .count_active_titles_by_subscriptions(&ids)
        .await
        .expect("grouped counts");
    assert_eq!(counted, expected);

    // Past one statement's worth of ids: the same counts.
    let mut long = (0..2000)
        .map(|index| format!("sub-filler-{index}"))
        .collect::<Vec<_>>();
    long.extend(ids.iter().cloned());
    assert_eq!(
        store
            .count_active_titles_by_subscriptions(&long)
            .await
            .expect("chunked counts"),
        expected
    );
}

#[tokio::test]
async fn grouped_title_ids_match_reading_each_subscriptions_rows() {
    let store = test_store(None).await;
    for id in ["sub-1", "sub-2", "sub-3"] {
        ListSubscriptionRepository::create(&store, subscription(id, ListScope::Public, OWNER))
            .await
            .expect("create");
    }
    let with_title =
        |subscription_id: &str, item_key: &str, title_id: Option<&str>, at| ListMembership {
            title_id: title_id.map(str::to_string),
            ..membership(subscription_id, item_key, at)
        };
    let first_sync = Utc::now() - Duration::hours(2);
    store
        .upsert_many(&[
            // Two items in one title give it once; an item with no title is
            // left out.
            with_title("sub-1", "emberfall", Some("title-b"), first_sync),
            with_title("sub-1", "emberfall-cut", Some("title-b"), first_sync),
            with_title("sub-1", "cinderwake", Some("title-a"), first_sync),
            with_title("sub-1", "unmatched", None, first_sync),
            with_title("sub-2", "ashgrove", Some("title-c"), first_sync),
            with_title("sub-2", "duskmere", Some("title-a"), first_sync),
            // Only departed or untitled rows: absent.
            with_title("sub-3", "hollowmere", Some("title-d"), first_sync),
            with_title("sub-3", "greyvale", None, first_sync),
        ])
        .await
        .expect("first upsert");
    let second_sync = first_sync + Duration::hours(1);
    store
        .upsert_many(&[
            with_title("sub-2", "duskmere", Some("title-a"), second_sync),
            with_title("sub-3", "greyvale", None, second_sync),
        ])
        .await
        .expect("second upsert");
    for id in ["sub-2", "sub-3"] {
        store
            .mark_left(id, second_sync, second_sync)
            .await
            .expect("mark left");
    }

    let ids = ["sub-1", "sub-2", "sub-3", "sub-missing"].map(str::to_string);
    let expected = std::collections::HashMap::from([
        (
            "sub-1".to_string(),
            vec!["title-a".to_string(), "title-b".to_string()],
        ),
        ("sub-2".to_string(), vec!["title-a".to_string()]),
    ]);
    // The same titles each subscription's own read gives.
    for id in &ids {
        let titles = store
            .list_by_subscription(id)
            .await
            .expect("rows")
            .into_iter()
            .filter(|row| row.left_at.is_none())
            .filter_map(|row| row.title_id)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        assert_eq!(
            titles,
            expected.get(id).cloned().unwrap_or_default(),
            "{id}"
        );
    }
    assert_eq!(
        store
            .list_active_title_ids_by_subscriptions(&ids)
            .await
            .expect("grouped titles"),
        expected
    );

    // Past one statement's worth of ids: the same titles.
    let mut long = (0..2000)
        .map(|index| format!("sub-filler-{index}"))
        .collect::<Vec<_>>();
    long.extend(ids.iter().cloned());
    assert_eq!(
        store
            .list_active_title_ids_by_subscriptions(&long)
            .await
            .expect("chunked titles"),
        expected
    );
}

fn exclusion(id: &str, scope: ListExclusionScope, ids: &[(&str, &str)]) -> ListExclusion {
    ListExclusion {
        id: id.into(),
        kind: MediaFacet::Movie,
        external_ids: ids
            .iter()
            .map(|(source, value)| ExternalId::new(*source, *value))
            .collect(),
        display_title: "Fixture Feature".into(),
        year: Some(2021),
        scope,
        created_by_user_id: Some(OWNER.into()),
        created_at: Utc::now(),
    }
}

#[tokio::test]
async fn exclusions_match_by_id_kind_and_scope() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(&store, subscription("sub-1", ListScope::Public, OWNER))
        .await
        .expect("create sub-1");
    ListSubscriptionRepository::create(&store, subscription("sub-2", ListScope::Public, OWNER))
        .await
        .expect("create sub-2");
    ListExclusionRepository::create(
        &store,
        exclusion(
            "all",
            ListExclusionScope::AllLists,
            &[("TMDB", "100"), ("imdb", "tt100")],
        ),
    )
    .await
    .expect("all-lists exclusion");
    ListExclusionRepository::create(
        &store,
        exclusion(
            "scoped",
            ListExclusionScope::List {
                subscription_id: "sub-1".into(),
            },
            &[("tmdb", "200")],
        ),
    )
    .await
    .expect("scoped exclusion");

    let ids = |value: &str| vec![ExternalId::new("tmdb", value)];
    let hits = |found: Vec<ListExclusion>| found.into_iter().map(|e| e.id).collect::<Vec<_>>();

    assert_eq!(
        hits(
            store
                .find_matching(MediaFacet::Movie, &ids("100"), Some("sub-2"))
                .await
                .unwrap()
        ),
        vec!["all"]
    );
    assert_eq!(
        hits(
            store
                .find_matching(MediaFacet::Movie, &ids("200"), Some("sub-1"))
                .await
                .unwrap()
        ),
        vec!["scoped"]
    );
    assert!(
        store
            .find_matching(MediaFacet::Movie, &ids("200"), Some("sub-2"))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        store
            .find_matching(MediaFacet::Movie, &ids("200"), None)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        store
            .find_matching(MediaFacet::Series, &ids("100"), Some("sub-1"))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        store
            .find_matching(MediaFacet::Movie, &[], Some("sub-1"))
            .await
            .unwrap()
            .is_empty()
    );

    let listed = ListExclusionRepository::list(&store).await.expect("list");
    assert_eq!(
        listed.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
        vec!["all", "scoped"]
    );
    assert_eq!(listed[0].external_ids.len(), 2);

    // Deleting the scoped subscription removes its exclusion but not the all-lists one.
    ListSubscriptionRepository::delete(&store, "sub-1")
        .await
        .expect("delete sub-1");
    let listed = ListExclusionRepository::list(&store)
        .await
        .expect("list after delete");
    assert_eq!(
        listed.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
        vec!["all"]
    );
    ListExclusionRepository::delete(&store, "all")
        .await
        .expect("delete all");
    assert!(
        ListExclusionRepository::list(&store)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn exclusions_created_together_are_stored_whole_or_not_at_all() {
    let store = test_store(None).await;
    for id in ["sub-1", "sub-2"] {
        ListSubscriptionRepository::create(&store, subscription(id, ListScope::Public, OWNER))
            .await
            .expect("create subscription");
    }
    let scoped = |id: &str, subscription_id: &str, tmdb: &str| {
        let mut exclusion = exclusion(
            id,
            ListExclusionScope::List {
                subscription_id: subscription_id.into(),
            },
            &[("tmdb", tmdb), ("imdb", "tt300")],
        );
        exclusion.created_by_user_id = None;
        exclusion
    };

    // One names a list that does not exist, so none of the batch is kept.
    let refused = ListExclusionRepository::create_many(
        &store,
        vec![
            scoped("first", "sub-1", "300"),
            scoped("orphan", "sub-gone", "300"),
        ],
    )
    .await;
    assert!(refused.is_err(), "{refused:?}");
    assert!(
        ListExclusionRepository::list(&store)
            .await
            .unwrap()
            .is_empty()
    );

    ListExclusionRepository::create_many(
        &store,
        vec![
            scoped("first", "sub-1", "300"),
            scoped("second", "sub-2", "300"),
        ],
    )
    .await
    .expect("create both");
    let ids = vec![ExternalId::new("tmdb", "300")];
    for (subscription_id, expected) in [("sub-1", "first"), ("sub-2", "second")] {
        let found = store
            .find_matching(MediaFacet::Movie, &ids, Some(subscription_id))
            .await
            .unwrap();
        assert_eq!(
            found.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
            vec![expected]
        );
        assert_eq!(found[0].external_ids.len(), 2);
        assert_eq!(found[0].created_by_user_id, None);
    }
    ListExclusionRepository::create_many(&store, Vec::new())
        .await
        .expect("an empty batch writes nothing");
}

#[tokio::test]
async fn a_sync_outcome_keeps_a_sync_requested_after_the_sync_read_the_list() {
    let store = test_store(None).await;
    let mut created = subscription("sub-1", ListScope::Public, OWNER);
    let read_next = Utc::now() - Duration::minutes(5);
    created.sync.next_at = Some(read_next);
    created.sync.fetch_fingerprint = Some("fingerprint-read".into());
    ListSubscriptionRepository::create(&store, created)
        .await
        .expect("create");
    let read = ListSubscriptionRepository::get_by_id(&store, "sub-1")
        .await
        .unwrap()
        .expect("stored")
        .sync;

    let finished = ListSyncStatus {
        state: ListSyncState::Ok,
        last_at: Some(Utc::now()),
        next_at: Some(Utc::now() + Duration::hours(6)),
        fetch_fingerprint: Some("fingerprint-new".into()),
        ..ListSyncStatus::default()
    };
    let counts = ListCounts {
        total: 3,
        ..ListCounts::default()
    };

    // Nobody asked for a sync meanwhile: the outcome is written as given.
    store
        .record_sync_outcome("sub-1", &read, &finished, &counts)
        .await
        .expect("outcome");
    let stored = ListSubscriptionRepository::get_by_id(&store, "sub-1")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.sync.next_at, finished.next_at);
    assert_eq!(
        stored.sync.fetch_fingerprint.as_deref(),
        Some("fingerprint-new")
    );

    // "Sync now" lands after the next sync read the list.
    let read = stored.sync.clone();
    let requested_at = Utc::now();
    let requested = ListSyncStatus {
        next_at: Some(requested_at),
        fetch_fingerprint: None,
        ..read.clone()
    };
    store
        .record_sync("sub-1", &requested, &counts)
        .await
        .expect("sync now");
    store
        .record_sync_outcome("sub-1", &read, &finished, &counts)
        .await
        .expect("outcome");
    let stored = ListSubscriptionRepository::get_by_id(&store, "sub-1")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        stored.sync.next_at.map(|at| at.timestamp_micros()),
        Some(requested_at.timestamp_micros())
    );
    assert_eq!(stored.sync.fetch_fingerprint, None);
    assert_eq!(stored.sync.state, ListSyncState::Ok);
    assert_eq!(stored.counts.total, 3);
}

#[tokio::test]
async fn a_source_can_be_followed_publicly_only_once() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(&store, subscription("sub-1", ListScope::Public, OWNER))
        .await
        .expect("first public follow");

    let mut same_source = subscription("sub-2", ListScope::Public, OWNER);
    same_source.source = subscription("sub-1", ListScope::Public, OWNER).source;
    let refused = ListSubscriptionRepository::create(&store, same_source.clone())
        .await
        .expect_err("a second public follow of the same source is refused");
    assert_eq!(
        refused.validation_reason(),
        Some(scryer_application::lists::refusal::ListReason::AlreadyFollowed.code())
    );
    assert_eq!(
        refused.to_string(),
        "validation: this list is already followed"
    );
    assert!(
        ListSubscriptionRepository::get_by_id(&store, "sub-2")
            .await
            .unwrap()
            .is_none()
    );

    // A member's personal copy of the same source is not a public follow.
    let mut personal = same_source;
    personal.id = "sub-3".into();
    personal.scope = ListScope::Personal;
    ListSubscriptionRepository::create(&store, personal)
        .await
        .expect("personal follow of a publicly followed source");

    // Once the public follow is gone the source can be followed again.
    ListSubscriptionRepository::delete(&store, "sub-1")
        .await
        .expect("unfollow");
    let mut again = subscription("sub-4", ListScope::Public, OWNER);
    again.source = subscription("sub-1", ListScope::Public, OWNER).source;
    ListSubscriptionRepository::create(&store, again)
        .await
        .expect("follow again after unfollowing");
}

#[tokio::test]
async fn exclusions_keep_id_kinds_and_match_only_compatible_kinds() {
    let store = test_store(None).await;
    let mut kinded = exclusion("kinded", ListExclusionScope::AllLists, &[]);
    kinded.external_ids = vec![
        ExternalId::with_kind("tmdb", "movie", "300"),
        ExternalId::new("imdb", "tt300"),
    ];
    ListExclusionRepository::create(&store, kinded)
        .await
        .expect("kinded exclusion");
    ListExclusionRepository::create(
        &store,
        exclusion("legacy", ListExclusionScope::AllLists, &[("tmdb", "400")]),
    )
    .await
    .expect("kindless exclusion");

    let stored = ListExclusionRepository::get_by_id(&store, "kinded")
        .await
        .unwrap()
        .expect("stored exclusion");
    assert!(
        stored
            .external_ids
            .contains(&ExternalId::with_kind("tmdb", "movie", "300"))
    );
    assert!(
        stored
            .external_ids
            .contains(&ExternalId::new("imdb", "tt300"))
    );

    let hits = |found: Vec<ListExclusion>| found.into_iter().map(|e| e.id).collect::<Vec<_>>();
    let find = |id: ExternalId| {
        let store = &store;
        async move {
            hits(
                store
                    .find_matching(MediaFacet::Movie, &[id], None)
                    .await
                    .unwrap(),
            )
        }
    };
    assert!(
        find(ExternalId::with_kind("tmdb", "tv", "300"))
            .await
            .is_empty()
    );
    assert_eq!(
        find(ExternalId::with_kind("tmdb", "movie", "300")).await,
        vec!["kinded"]
    );
    assert_eq!(find(ExternalId::new("tmdb", "300")).await, vec!["kinded"]);
    // An exclusion written without kinds keeps matching any kind.
    assert_eq!(
        find(ExternalId::with_kind("tmdb", "tv", "400")).await,
        vec!["legacy"]
    );
}

fn account(id: &str, user_id: &str) -> UserListAccount {
    let now = Utc::now();
    UserListAccount {
        id: id.into(),
        user_id: user_id.into(),
        provider: "fixture-provider".into(),
        external_user_id: "provider-user-1".into(),
        username: "fixture_member".into(),
        display_name: Some("Fixture Member".into()),
        credential: ListAccountCredential {
            access_token: "access-token-fixture".into(),
            refresh_token: Some("refresh-token-fixture".into()),
            expires_at: Some(now + Duration::days(7)),
            token_type: Some("bearer".into()),
            scope: Some("public".into()),
            ..ListAccountCredential::default()
        },
        status: UserListAccountStatus::Active,
        error_message: None,
        linked_at: now,
        last_used_at: None,
        last_refresh_at: None,
        updated_at: now,
    }
}

#[tokio::test]
async fn account_credential_is_encrypted_at_rest_and_decrypted_on_read() {
    let store = test_store(Some(EncryptionKey::generate())).await;
    let created = UserListAccountRepository::create(&store, account("acct-1", OWNER))
        .await
        .expect("create");
    let stored = SqlRuntime::fetch_optional(
        store.datastore.read_exec(),
        "SELECT credential_encrypted FROM user_list_accounts WHERE id = {}",
        &[SqlArg::Text("acct-1".into())],
    )
    .await
    .expect("read raw")
    .expect("row")
    .text("credential_encrypted")
    .expect("column");
    assert!(!stored.contains("access-token-fixture"));
    assert!(!stored.contains("refresh-token-fixture"));

    let loaded = UserListAccountRepository::get_by_id(&store, "acct-1")
        .await
        .expect("get")
        .expect("present");
    assert_eq!(loaded.credential, created.credential);

    let mut edited = loaded.clone();
    edited.status = UserListAccountStatus::Expired;
    edited.error_message = Some("reconnect it".into());
    edited.credential.access_token = "rotated-token".into();
    UserListAccountRepository::update(&store, edited)
        .await
        .expect("update");
    let listed = store.list_by_user_id(OWNER).await.expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].status, UserListAccountStatus::Expired);
    assert_eq!(listed[0].credential.access_token, "rotated-token");
    assert!(
        store
            .list_by_user_id(OTHER_MEMBER)
            .await
            .expect("other")
            .is_empty()
    );

    UserListAccountRepository::delete(&store, "acct-1")
        .await
        .expect("delete");
    assert!(
        UserListAccountRepository::get_by_id(&store, "acct-1")
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn duplicate_provider_identity_for_one_member_is_refused() {
    let store = test_store(None).await;
    UserListAccountRepository::create(&store, account("acct-1", OWNER))
        .await
        .expect("create");
    let duplicate = UserListAccountRepository::create(&store, account("acct-2", OWNER)).await;
    assert!(duplicate.is_err());
    // The same provider identity linked by a different member is a different row.
    UserListAccountRepository::create(&store, account("acct-3", OTHER_MEMBER))
        .await
        .expect("other member");
}

#[tokio::test]
async fn policies_upsert_and_default_to_absent() {
    let store = test_store(None).await;
    assert!(store.get(OWNER).await.expect("get").is_none());
    let now = Utc::now();
    store
        .set(UserListPolicy {
            user_id: OWNER.into(),
            policy: ListPolicy::Auto,
            updated_by_user_id: Some(OTHER_MEMBER.into()),
            updated_at: now,
        })
        .await
        .expect("set");
    store
        .set(UserListPolicy {
            user_id: OWNER.into(),
            policy: ListPolicy::None,
            updated_by_user_id: None,
            updated_at: now + Duration::seconds(1),
        })
        .await
        .expect("set again");
    let loaded = store.get(OWNER).await.expect("get").expect("present");
    assert_eq!(loaded.policy, ListPolicy::None);
    assert!(loaded.updated_by_user_id.is_none());
    assert_eq!(
        UserListPolicyRepository::list(&store)
            .await
            .expect("list")
            .len(),
        1
    );
}

#[tokio::test]
async fn deleting_a_member_removes_their_lists_accounts_and_policy() {
    let store = test_store(None).await;
    ListSubscriptionRepository::create(
        &store,
        subscription("personal-1", ListScope::Personal, OWNER),
    )
    .await
    .expect("create");
    UserListAccountRepository::create(&store, account("acct-1", OWNER))
        .await
        .expect("account");
    store
        .set(UserListPolicy {
            user_id: OWNER.into(),
            policy: ListPolicy::Approval,
            updated_by_user_id: None,
            updated_at: Utc::now(),
        })
        .await
        .expect("policy");
    SqlRuntime::execute_write(
        &store.datastore,
        "delete_member",
        "DELETE FROM users WHERE id = {}",
        vec![SqlArg::Text(OWNER.into())],
    )
    .await
    .expect("delete user");
    assert!(
        ListSubscriptionRepository::list(&store, ListSubscriptionQuery::personal_for(OWNER))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(store.list_by_user_id(OWNER).await.unwrap().is_empty());
    assert!(store.get(OWNER).await.unwrap().is_none());
}

#[tokio::test]
async fn account_unlink_removes_only_owned_dependent_rows_and_is_atomic() {
    let store = test_store(Some(EncryptionKey::generate())).await;
    let linked = account("linked-account", OWNER);
    let other = account("other-account", OTHER_MEMBER);
    UserListAccountRepository::create(&store, linked.clone())
        .await
        .unwrap();
    UserListAccountRepository::create(&store, other.clone())
        .await
        .unwrap();
    let mut personal = subscription("private-follow", ListScope::Personal, OWNER);
    personal.credential_id = Some(linked.id.clone());
    ListSubscriptionRepository::create(&store, personal)
        .await
        .unwrap();
    let public = subscription("public-follow", ListScope::Public, OWNER);
    ListSubscriptionRepository::create(&store, public)
        .await
        .unwrap();
    assert!(store.unlink(&linked.id, OTHER_MEMBER).await.is_err());
    assert!(
        UserListAccountRepository::get_by_id(&store, &linked.id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        ListSubscriptionRepository::get_by_id(&store, "private-follow")
            .await
            .unwrap()
            .is_some()
    );
    store.unlink(&linked.id, OWNER).await.unwrap();
    assert!(
        UserListAccountRepository::get_by_id(&store, &linked.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        ListSubscriptionRepository::get_by_id(&store, "private-follow")
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        ListSubscriptionRepository::get_by_id(&store, "public-follow")
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        UserListAccountRepository::get_by_id(&store, &other.id)
            .await
            .unwrap()
            .is_some()
    );
}
