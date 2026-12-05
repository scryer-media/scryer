use std::sync::Arc;

use scryer_application::reference_bundle::{
    ReferenceBundleRepository, ReleaseGroupPlace, ReleaseGroupTier, parse_reference_bundle,
};
use sqlx::sqlite::SqlitePoolOptions;

use super::ReferenceBundleStore;
use crate::queries::sql_runtime::{SqlRuntime, StoreDatastore};

const FIRST: &str = r#"{
  "format": 1,
  "scene_numbering": [
    {"tvdb_id": 900001, "follows_tvdb": false,
     "names": [{"name": "Fixture Show"}, {"name": "Fixture Show II", "scene_season": 2}],
     "ranges": [[1, 13, 24, 2, 1, 13], [1, 1, 12, 1, 1, 1], [0, 1, 2, 0, 1, null]]},
    {"tvdb_id": 900002, "follows_tvdb": true, "names": [{"name": "Other Fixture"}]}
  ],
  "release_groups": [
    {"key": "word", "display": "Word", "tier": "scene", "place": "lead", "names": 7, "word_risk": 0.5, "joint": true},
    {"key": "fixturegrp", "display": "FixtureGRP", "tier": "labelled", "place": "after_last_dash", "names": 40}
  ],
  "season_names": [
    {"tvdb_id": 900001, "names": [{"name": "Fixture Show Second Act", "season": 2}, {"name": "Fixture Show", "season": 1}]},
    {"tvdb_id": 900002, "names": [{"name": "Fixture Show", "season": 3}]}
  ]
}"#;

const SECOND: &str = r#"{
  "format": 1,
  "scene_numbering": [
    {"tvdb_id": 900003, "follows_tvdb": false, "ranges": [[2, 1, 6, 3, 1, null]]}
  ],
  "release_groups": [
    {"key": "only", "display": "Only", "tier": "scene", "place": "inside", "names": 3}
  ]
}"#;

async fn test_store() -> (ReferenceBundleStore, StoreDatastore) {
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
    (ReferenceBundleStore::new(datastore.clone()), datastore)
}

async fn count(datastore: &StoreDatastore, table: &str) -> i64 {
    SqlRuntime::fetch_optional(
        datastore.read_exec(),
        &format!("SELECT COUNT(*) AS n FROM {table}"),
        &[],
    )
    .await
    .expect("count")
    .expect("row")
    .i64("n")
    .expect("n")
}

#[tokio::test]
async fn a_fresh_database_holds_no_bundle() {
    let (store, _) = test_store().await;
    assert_eq!(store.applied_reference_bundle().await.unwrap(), None);
    assert!(store.known_release_groups().await.unwrap().is_empty());
    assert_eq!(store.scene_numbering(900001).await.unwrap(), None);
    assert!(store.season_names(900001).await.unwrap().is_empty());
}

#[tokio::test]
async fn an_applied_bundle_reads_back_as_it_was_written() {
    let (store, _) = test_store().await;
    let bundle = parse_reference_bundle(FIRST.as_bytes()).unwrap();
    store
        .replace_reference_bundle("hash-one", &bundle)
        .await
        .unwrap();

    let applied = store.applied_reference_bundle().await.unwrap().unwrap();
    assert_eq!((applied.blake3.as_str(), applied.format), ("hash-one", 1));

    // Names keep the bundle's order; ranges come back in episode order.
    let show = store.scene_numbering(900001).await.unwrap().unwrap();
    assert!(!show.follows_tvdb);
    assert_eq!(show.names, bundle.scene_numbering[0].names);
    let mut expected = bundle.scene_numbering[0].ranges.clone();
    expected.sort_by_key(|range| (range.tvdb_season, range.tvdb_episode_start));
    assert_eq!(show.ranges, expected);
    assert_eq!(show.ranges[0].scene_absolute_start, None);

    let plain = store.scene_numbering(900002).await.unwrap().unwrap();
    assert!(plain.follows_tvdb);
    assert!(plain.ranges.is_empty());
    assert_eq!(store.scene_numbering(900009).await.unwrap(), None);

    let groups = store.known_release_groups().await.unwrap();
    assert_eq!(
        groups
            .iter()
            .map(|group| group.key.as_str())
            .collect::<Vec<_>>(),
        ["fixturegrp", "word"]
    );
    assert_eq!(groups[0].display, "FixtureGRP");
    assert_eq!(groups[0].tier, ReleaseGroupTier::Labelled);
    assert_eq!(groups[0].place, ReleaseGroupPlace::AfterLastDash);
    assert_eq!(
        (groups[0].names, groups[0].word_risk, groups[0].joint),
        (40, None, false)
    );
    assert_eq!((groups[1].word_risk, groups[1].joint), (Some(0.5), true));

    // Season names come back per series, by season then name.
    let seasons = store.season_names(900001).await.unwrap();
    assert_eq!(
        seasons
            .iter()
            .map(|name| (name.name.as_str(), name.season))
            .collect::<Vec<_>>(),
        [("Fixture Show", 1), ("Fixture Show Second Act", 2)]
    );
    assert_eq!(store.season_names(900002).await.unwrap()[0].season, 3);
    assert!(store.season_names(900009).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_newer_bundle_replaces_every_row_of_the_old_one() {
    let (store, datastore) = test_store().await;
    let first = parse_reference_bundle(FIRST.as_bytes()).unwrap();
    store
        .replace_reference_bundle("hash-one", &first)
        .await
        .unwrap();
    let second = parse_reference_bundle(SECOND.as_bytes()).unwrap();
    store
        .replace_reference_bundle("hash-two", &second)
        .await
        .unwrap();

    assert_eq!(
        store
            .applied_reference_bundle()
            .await
            .unwrap()
            .unwrap()
            .blake3,
        "hash-two"
    );
    assert_eq!(count(&datastore, "reference_bundle_state").await, 1);
    assert_eq!(count(&datastore, "scene_numbering_shows").await, 1);
    assert_eq!(count(&datastore, "scene_numbering_ranges").await, 1);
    assert_eq!(count(&datastore, "scene_numbering_names").await, 0);
    assert_eq!(count(&datastore, "known_release_groups").await, 1);
    assert_eq!(count(&datastore, "season_names").await, 0);
    assert_eq!(store.scene_numbering(900001).await.unwrap(), None);
    assert_eq!(
        store.scene_numbering(900003).await.unwrap().unwrap().ranges,
        second.scene_numbering[0].ranges
    );
}

#[tokio::test]
async fn an_empty_bundle_clears_the_tables() {
    let (store, datastore) = test_store().await;
    let first = parse_reference_bundle(FIRST.as_bytes()).unwrap();
    store
        .replace_reference_bundle("hash-one", &first)
        .await
        .unwrap();
    let empty = parse_reference_bundle(br#"{"format": 1}"#).unwrap();
    store
        .replace_reference_bundle("hash-empty", &empty)
        .await
        .unwrap();

    for table in [
        "scene_numbering_shows",
        "scene_numbering_ranges",
        "scene_numbering_names",
        "known_release_groups",
        "season_names",
    ] {
        assert_eq!(count(&datastore, table).await, 0, "{table}");
    }
    assert_eq!(
        store
            .applied_reference_bundle()
            .await
            .unwrap()
            .unwrap()
            .blake3,
        "hash-empty"
    );
}

#[tokio::test]
async fn reference_names_for_many_series_read_as_each_series_alone() {
    let (store, _) = test_store().await;
    let bundle = parse_reference_bundle(FIRST.as_bytes()).unwrap();
    store
        .replace_reference_bundle("hash-one", &bundle)
        .await
        .unwrap();

    let names = store
        .series_reference_names(&[900002, 900001, 900009, 900001])
        .await
        .unwrap();
    // One entry per series the bundle knows, in id order; an unknown id is
    // left out.
    assert_eq!(
        names.iter().map(|names| names.tvdb_id).collect::<Vec<_>>(),
        vec![900001, 900002]
    );
    for series in &names {
        assert_eq!(
            series.scene,
            store.scene_numbering(series.tvdb_id).await.unwrap()
        );
        assert_eq!(
            series.season_names,
            store.season_names(series.tvdb_id).await.unwrap()
        );
    }
}
