//! The batched playback-item read against a real sqlite database.
//!
//! The calendar asks for the playback items of every entity in its window,
//! which can be thousands. The batched read must return, for any list size and
//! whether it runs as one statement or several, exactly the seeded rows of the
//! requested entities, ordered by kind, entity and connection.

use std::sync::{Arc, RwLock};

use chrono::{TimeZone, Utc};
use scryer_application::MediaServerConnectionRepository;
use scryer_domain::{MediaServerPlaybackEntityKind, MediaServerPlaybackItem};
use sqlx::sqlite::SqlitePoolOptions;

use super::{MediaServerConnectionStore, playback_items_sql, playback_kind_predicate};
use crate::queries::sql_runtime::{SqlArg, SqlRuntime, StoreDatastore};

const CONNECTIONS: [&str; 3] = ["connection-a", "connection-b", "connection-c"];
/// More episodes than one split statement binds, so the split path crosses a
/// chunk boundary inside one kind.
const EPISODES: usize = 1_000;
const TITLES: usize = 400;
const SEASONS: usize = 60;

async fn store() -> MediaServerConnectionStore {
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
    for connection_id in CONNECTIONS {
        SqlRuntime::execute_write(
            &datastore,
            "playback_items_fixture",
            "INSERT INTO media_server_connections
                (id, provider, display_name, base_url, created_at, updated_at)
             VALUES ({}, 'jellyfin', {}, 'http://media.example.test', {}, {})",
            vec![
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await
        .expect("seed connection");
    }
    MediaServerConnectionStore::new(datastore, Arc::new(RwLock::new(None)))
}

/// Synthetic entities: episodes, titles then seasons, ids zero-padded.
fn entities() -> Vec<(MediaServerPlaybackEntityKind, String)> {
    (0..EPISODES)
        .map(|index| {
            (
                MediaServerPlaybackEntityKind::Episode,
                format!("episode-{index:05}"),
            )
        })
        .chain((0..TITLES).map(|index| {
            (
                MediaServerPlaybackEntityKind::Title,
                format!("title-{index:05}"),
            )
        }))
        .chain((0..SEASONS).map(|index| {
            (
                MediaServerPlaybackEntityKind::Season,
                format!("season-{index:05}"),
            )
        }))
        .collect()
}

/// Every seventh entity is unmapped; the rest are mapped on one to three
/// connections, so the connection order inside an entity matters.
async fn seed(store: &MediaServerConnectionStore) {
    let seen = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    for (position, connection_id) in CONNECTIONS.iter().enumerate() {
        let items = entities()
            .into_iter()
            .enumerate()
            .filter(|(index, _)| !index.is_multiple_of(7) && index % 3 >= position)
            .map(
                |(index, (entity_kind, entity_id))| MediaServerPlaybackItem {
                    connection_id: (*connection_id).to_string(),
                    entity_kind,
                    entity_id,
                    provider_item_id: format!("{connection_id}-item-{index}"),
                    last_seen_at: seen,
                },
            )
            .collect::<Vec<_>>();
        store
            .upsert_playback_items_for_connection(connection_id, items)
            .await
            .expect("seed playback items");
    }
}

/// The rows `seed` stores for the requested entities, each entity once, in
/// kind, id and connection byte order.
fn seeded_rows(
    request: &[(MediaServerPlaybackEntityKind, String)],
) -> Vec<MediaServerPlaybackItem> {
    let seen = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let positions = entities()
        .into_iter()
        .enumerate()
        .map(|(index, key)| (key, index))
        .collect::<std::collections::HashMap<_, _>>();
    let mut distinct = request
        .iter()
        .map(|(kind, id)| (kind.as_str(), *kind, id.clone()))
        .collect::<Vec<_>>();
    distinct.sort_by(|left, right| (left.0, &left.2).cmp(&(right.0, &right.2)));
    distinct.dedup_by(|left, right| left.0 == right.0 && left.2 == right.2);
    let mut items = Vec::new();
    for (_, entity_kind, entity_id) in distinct {
        let Some(&index) = positions.get(&(entity_kind, entity_id.clone())) else {
            continue;
        };
        if index.is_multiple_of(7) {
            continue;
        }
        for connection_id in CONNECTIONS.iter().take(index % 3 + 1) {
            items.push(MediaServerPlaybackItem {
                connection_id: (*connection_id).to_string(),
                entity_kind,
                entity_id: entity_id.clone(),
                provider_item_id: format!("{connection_id}-item-{index}"),
                last_seen_at: seen,
            });
        }
    }
    items
}

#[tokio::test]
async fn a_large_entity_list_reads_the_seeded_rows_in_one_statement_or_split() {
    let store = store().await;
    seed(&store).await;

    // Scrambled, with repeats and ids nothing is mapped to.
    let mut request = entities();
    request.reverse();
    request.rotate_left(TITLES / 2);
    request.extend(entities().into_iter().step_by(11));
    request.push((
        MediaServerPlaybackEntityKind::Episode,
        "episode-unknown".to_string(),
    ));
    request.push((
        MediaServerPlaybackEntityKind::Title,
        "title-unknown".to_string(),
    ));
    assert!(request.len() > 1_000);

    let expected = seeded_rows(&request);
    assert!(expected.len() > EPISODES + TITLES);
    let mut keys = expected
        .iter()
        .map(|item| {
            (
                item.entity_kind.as_str(),
                item.entity_id.as_str(),
                item.connection_id.as_str(),
            )
        })
        .collect::<Vec<_>>();
    let unsorted = keys.clone();
    keys.sort();
    assert_eq!(
        keys, unsorted,
        "expected rows are in kind, entity, connection order"
    );

    let one = store
        .list_playback_items_for_entities(&request)
        .await
        .expect("one statement should run");
    assert_eq!(one, expected);

    // One bind per statement forces every kind through split statements, and
    // the episodes across more than one chunk.
    let _lowered = crate::media::id_list_statements::lower_max_binds_for_tests(1);
    let split = store
        .list_playback_items_for_entities(&request)
        .await
        .expect("split statements should run");
    assert_eq!(split, expected);
}

#[tokio::test]
async fn the_batched_read_is_served_by_the_entity_index() {
    let store = store().await;
    let predicates = [playback_kind_predicate(3), playback_kind_predicate(2)].join(" OR ");
    let sql = format!(
        "EXPLAIN QUERY PLAN {}",
        playback_items_sql(false, &predicates)
    );
    let args = ["episode", "e1", "e2", "e3", "title", "t1", "t2"]
        .into_iter()
        .map(|value| SqlArg::Text(value.to_string()))
        .collect::<Vec<_>>();
    let plan = SqlRuntime::fetch_all(store.datastore.read_exec(), &sql, &args)
        .await
        .expect("query plan")
        .iter()
        .map(|row| row.text("detail").expect("plan detail"))
        .collect::<Vec<_>>();
    assert!(
        plan.iter()
            .any(|detail| detail.contains("idx_media_server_playback_items_entity")),
        "{plan:?}"
    );
    assert!(
        !plan
            .iter()
            .any(|detail| detail.starts_with("SCAN media_server_playback_items")),
        "{plan:?}"
    );

    // Narrowed to one connection, the read still seeks by entity.
    let sql = format!(
        "EXPLAIN QUERY PLAN {}",
        playback_items_sql(true, &predicates)
    );
    let args = [
        "connection-a",
        "episode",
        "e1",
        "e2",
        "e3",
        "title",
        "t1",
        "t2",
    ]
    .into_iter()
    .map(|value| SqlArg::Text(value.to_string()))
    .collect::<Vec<_>>();
    let plan = SqlRuntime::fetch_all(store.datastore.read_exec(), &sql, &args)
        .await
        .expect("query plan")
        .iter()
        .map(|row| row.text("detail").expect("plan detail"))
        .collect::<Vec<_>>();
    assert!(
        !plan
            .iter()
            .any(|detail| detail.starts_with("SCAN media_server_playback_items")),
        "{plan:?}"
    );
}

#[tokio::test]
async fn a_read_narrowed_to_one_connection_reads_its_seeded_rows() {
    let store = store().await;
    seed(&store).await;

    let mut request = entities();
    request.reverse();
    request.extend(entities().into_iter().step_by(13));
    let connection_id = "connection-b";
    let expected = seeded_rows(&request)
        .into_iter()
        .filter(|item| item.connection_id == connection_id)
        .collect::<Vec<_>>();
    assert!(
        expected
            .iter()
            .any(|item| item.entity_kind == MediaServerPlaybackEntityKind::Season)
    );

    let one = store
        .list_playback_items_for_entities_on_connection(Some(connection_id), &request)
        .await
        .expect("one statement should run");
    assert_eq!(one, expected);

    let _lowered = crate::media::id_list_statements::lower_max_binds_for_tests(2);
    let split = store
        .list_playback_items_for_entities_on_connection(Some(connection_id), &request)
        .await
        .expect("split statements should run");
    assert_eq!(split, expected);
}

#[tokio::test]
async fn provider_items_read_back_to_their_mapped_entities_on_their_own_connection() {
    let store = store().await;
    seed(&store).await;

    // Index 1 is mapped on connections a and b; index 7 on none. A provider
    // id asked on the wrong connection finds nothing.
    let request = vec![
        (
            "connection-a".to_string(),
            "connection-a-item-1".to_string(),
        ),
        (
            "connection-b".to_string(),
            "connection-b-item-1".to_string(),
        ),
        (
            "connection-a".to_string(),
            "connection-b-item-1".to_string(),
        ),
        (
            "connection-a".to_string(),
            "connection-a-item-7".to_string(),
        ),
        (
            "connection-a".to_string(),
            "connection-a-item-1".to_string(),
        ),
    ];
    let mut found = store
        .list_playback_items_for_provider_items(&request)
        .await
        .expect("provider item read");
    found.sort_by(|left, right| left.connection_id.cmp(&right.connection_id));

    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].connection_id, "connection-a");
    assert_eq!(found[0].entity_id, "episode-00001");
    assert_eq!(found[1].connection_id, "connection-b");
    assert_eq!(found[1].entity_id, "episode-00001");
    assert!(
        store
            .list_playback_items_for_provider_items(&[])
            .await
            .expect("empty read")
            .is_empty()
    );
}

/// Rows sqlite changed on the store's one connection since it opened.
async fn total_changes(store: &MediaServerConnectionStore) -> i64 {
    SqlRuntime::fetch_all(
        store.datastore.read_exec(),
        "SELECT total_changes() AS changes",
        &[],
    )
    .await
    .expect("total changes")[0]
        .i64("changes")
        .expect("changes column")
}

/// Every stored row of `connection_id`, in key order.
async fn stored_rows(
    store: &MediaServerConnectionStore,
    connection_id: &str,
) -> Vec<MediaServerPlaybackItem> {
    SqlRuntime::fetch_all(
        store.datastore.read_exec(),
        "SELECT connection_id, entity_kind, entity_id, provider_item_id, last_seen_at
           FROM media_server_playback_items
          WHERE connection_id = {}
          ORDER BY entity_kind, entity_id",
        &[SqlArg::Text(connection_id.to_string())],
    )
    .await
    .expect("stored rows")
    .iter()
    .map(|row| super::row_to_playback_item(row).expect("row"))
    .collect()
}

/// A scan's mapping of every entity on `connection_id`, seen at `seen`.
fn scan(
    connection_id: &str,
    seen: chrono::DateTime<Utc>,
    provider: impl Fn(usize) -> Option<String>,
) -> Vec<MediaServerPlaybackItem> {
    entities()
        .into_iter()
        .enumerate()
        .filter_map(|(index, (entity_kind, entity_id))| {
            provider(index).map(|provider_item_id| MediaServerPlaybackItem {
                connection_id: connection_id.to_string(),
                entity_kind,
                entity_id,
                provider_item_id,
                last_seen_at: seen,
            })
        })
        .collect()
}

fn sorted(mut items: Vec<MediaServerPlaybackItem>) -> Vec<MediaServerPlaybackItem> {
    items.sort_by(|left, right| {
        (left.entity_kind.as_str(), &left.entity_id)
            .cmp(&(right.entity_kind.as_str(), &right.entity_id))
    });
    items
}

#[tokio::test]
async fn a_rescan_that_maps_what_is_stored_writes_nothing() {
    let store = store().await;
    let first = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let later = Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap();
    let mapping = |index: usize| Some(format!("item-{index}"));
    store
        .replace_playback_items_for_connection("connection-a", scan("connection-a", first, mapping))
        .await
        .expect("first scan");
    let stored = stored_rows(&store, "connection-a").await;
    assert_eq!(stored.len(), EPISODES + TITLES + SEASONS);

    let before = total_changes(&store).await;
    store
        .replace_playback_items_for_connection("connection-a", scan("connection-a", later, mapping))
        .await
        .expect("same scan again");
    assert_eq!(total_changes(&store).await, before, "no row was written");
    assert_eq!(
        stored_rows(&store, "connection-a").await,
        stored,
        "unchanged rows keep their stored last_seen_at"
    );

    // An empty connection stays empty without a write either.
    store
        .replace_playback_items_for_connection("connection-b", Vec::new())
        .await
        .expect("empty scan");
    assert_eq!(total_changes(&store).await, before);
}

#[tokio::test]
async fn a_changed_rescan_ends_where_the_full_replace_ended_in_one_statement_or_split() {
    for bind_limit in [None, Some(7)] {
        let store = store().await;
        let first = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let later = Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap();
        // Every fifth entity is unmapped at first.
        let before = |index: usize| (!index.is_multiple_of(5)).then(|| format!("item-{index}"));
        // Then every third stored row is gone, every fourth names another
        // item, and the first-scan gaps are mapped.
        let after = |index: usize| {
            if index.is_multiple_of(3) && !index.is_multiple_of(5) {
                None
            } else if index.is_multiple_of(4) {
                Some(format!("moved-{index}"))
            } else {
                Some(format!("item-{index}"))
            }
        };
        store
            .replace_playback_items_for_connection(
                "connection-a",
                scan("connection-a", first, before),
            )
            .await
            .expect("first scan");
        let untouched = scan("connection-b", first, before);
        store
            .replace_playback_items_for_connection("connection-b", untouched.clone())
            .await
            .expect("other connection");

        let _lowered = bind_limit.map(crate::media::id_list_statements::lower_max_binds_for_tests);
        let wanted = scan("connection-a", later, after);
        store
            .replace_playback_items_for_connection("connection-a", wanted.clone())
            .await
            .expect("changed scan");
        drop(_lowered);

        // The full replace left exactly the wanted rows; an unchanged row now
        // keeps its first-scan time instead of the rescan's.
        let first_scan = scan("connection-a", first, before);
        let expected = sorted(
            wanted
                .into_iter()
                .map(|mut item| {
                    if first_scan.iter().any(|old| {
                        old.entity_kind == item.entity_kind
                            && old.entity_id == item.entity_id
                            && old.provider_item_id == item.provider_item_id
                    }) {
                        item.last_seen_at = first;
                    }
                    item
                })
                .collect(),
        );
        assert_eq!(
            stored_rows(&store, "connection-a").await,
            expected,
            "{bind_limit:?}"
        );
        assert_eq!(
            stored_rows(&store, "connection-b").await,
            sorted(untouched),
            "{bind_limit:?}"
        );
    }
}

#[tokio::test]
async fn a_replacement_naming_an_entity_twice_is_refused_and_writes_nothing() {
    let store = store().await;
    let seen = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let mut items = scan("connection-a", seen, |index| Some(format!("item-{index}")));
    let mut twice = items[0].clone();
    twice.provider_item_id = "item-other".to_string();
    items.push(twice);
    let before = total_changes(&store).await;
    assert!(
        store
            .replace_playback_items_for_connection("connection-a", items)
            .await
            .is_err()
    );
    assert_eq!(total_changes(&store).await, before);
}

#[tokio::test]
async fn a_batched_upsert_lays_the_batch_over_the_stored_rows_in_one_statement_or_split() {
    let first = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let later = Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap();
    let latest = Utc.with_ymd_and_hms(2026, 3, 1, 0, 0, 0).unwrap();
    // Every fifth entity is unmapped at first.
    let before = |index: usize| (!index.is_multiple_of(5)).then(|| format!("item-{index}"));
    // The batch maps every other entity: some unchanged, some moved, some new,
    // and names every ninth of them a second time with another item.
    let mut batch = scan("connection-a", later, |index| {
        if !index.is_multiple_of(2) {
            None
        } else if index.is_multiple_of(3) {
            Some(format!("moved-{index}"))
        } else {
            Some(format!("item-{index}"))
        }
    });
    let repeats = batch
        .iter()
        .step_by(9)
        .map(|item| MediaServerPlaybackItem {
            provider_item_id: format!("{}-again", item.provider_item_id),
            last_seen_at: latest,
            ..item.clone()
        })
        .collect::<Vec<_>>();
    batch.extend(repeats);

    // Expected: the first scan's rows, each batch row laid over them with the
    // last one named for an entity winning, the other connection untouched.
    let mut expected_a = scan("connection-a", first, before)
        .into_iter()
        .map(|item| ((item.entity_kind.as_str(), item.entity_id.clone()), item))
        .collect::<std::collections::BTreeMap<_, _>>();
    for item in &batch {
        expected_a.insert(
            (item.entity_kind.as_str(), item.entity_id.clone()),
            item.clone(),
        );
    }
    let expected_a = expected_a.into_values().collect::<Vec<_>>();
    assert!(expected_a.iter().any(|item| item.last_seen_at == latest));
    assert!(
        expected_a
            .iter()
            .any(|item| item.provider_item_id.starts_with("moved-"))
    );
    let expected_b = sorted(scan("connection-b", first, before));

    for bind_limit in [None, Some(7)] {
        let store = store().await;
        store
            .replace_playback_items_for_connection(
                "connection-a",
                scan("connection-a", first, before),
            )
            .await
            .expect("first scan");
        store
            .replace_playback_items_for_connection(
                "connection-b",
                scan("connection-b", first, before),
            )
            .await
            .expect("other connection");

        let lowered = bind_limit.map(crate::media::id_list_statements::lower_max_binds_for_tests);
        store
            .upsert_playback_items_for_connection("connection-a", batch.clone())
            .await
            .expect("batched upsert");
        drop(lowered);

        assert_eq!(
            stored_rows(&store, "connection-a").await,
            expected_a,
            "{bind_limit:?}"
        );
        assert_eq!(
            stored_rows(&store, "connection-b").await,
            expected_b,
            "{bind_limit:?}"
        );
    }
}

#[tokio::test]
async fn a_batch_naming_an_entity_twice_keeps_the_last_one() {
    let first = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let later = Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap();
    let item = |entity_id: &str, provider_item_id: &str, seen| MediaServerPlaybackItem {
        connection_id: "connection-a".to_string(),
        entity_kind: MediaServerPlaybackEntityKind::Episode,
        entity_id: entity_id.to_string(),
        provider_item_id: provider_item_id.to_string(),
        last_seen_at: seen,
    };
    let batch = vec![
        item("episode-harbor", "item-first", later),
        item("episode-drift", "item-drift", first),
        item("episode-harbor", "item-last", first),
    ];
    let store = store().await;
    store
        .upsert_playback_items_for_connection("connection-a", batch)
        .await
        .expect("batched upsert");

    // The last row named for an entity wins whole, time included.
    assert_eq!(
        stored_rows(&store, "connection-a").await,
        vec![
            item("episode-drift", "item-drift", first),
            item("episode-harbor", "item-last", first),
        ]
    );
}

#[tokio::test]
async fn a_batch_that_maps_what_is_stored_writes_nothing() {
    let store = store().await;
    let first = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let later = Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap();
    let mapping = |index: usize| Some(format!("item-{index}"));
    store
        .replace_playback_items_for_connection("connection-a", scan("connection-a", first, mapping))
        .await
        .expect("first scan");
    let stored = stored_rows(&store, "connection-a").await;

    let before = total_changes(&store).await;
    let unchanged = scan("connection-a", later, |index| {
        index.is_multiple_of(4).then(|| format!("item-{index}"))
    });
    store
        .upsert_playback_items_for_connection("connection-a", unchanged)
        .await
        .expect("unchanged batch");
    store
        .upsert_playback_items_for_connection("connection-a", Vec::new())
        .await
        .expect("empty batch");
    assert_eq!(total_changes(&store).await, before, "no row was written");
    assert_eq!(stored_rows(&store, "connection-a").await, stored);

    // One changed row writes the batch.
    let mut changed = scan("connection-a", later, |index| {
        index.is_multiple_of(4).then(|| format!("item-{index}"))
    });
    changed[0].provider_item_id = "item-moved".to_string();
    store
        .upsert_playback_items_for_connection("connection-a", changed)
        .await
        .expect("changed batch");
    assert_ne!(total_changes(&store).await, before);
}
