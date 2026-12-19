use super::*;
use crate::indexers::scope_indexer_coverage_store::ScopeIndexerCoverageStore;
use scryer_application::ScopeIndexerCoverageRepository;

#[tokio::test]
async fn coverage_records_and_reads_by_fingerprint() {
    let (services, db) = temp_services("scryer_scope_coverage").await;
    let store = ScopeIndexerCoverageStore::new(services.datastore());

    // No coverage initially.
    assert!(
        store
            .covered_indexers("ep-1", "series", "fp-a", None)
            .await
            .unwrap()
            .is_empty()
    );

    // Record two indexers under fingerprint fp-a.
    store
        .record_coverage("ep-1", "series", "idx-1", "fp-a")
        .await
        .unwrap();
    store
        .record_coverage("ep-1", "series", "idx-2", "fp-a")
        .await
        .unwrap();

    let mut covered = store
        .covered_indexers("ep-1", "series", "fp-a", None)
        .await
        .unwrap();
    covered.sort();
    assert_eq!(covered, vec!["idx-1".to_string(), "idx-2".to_string()]);

    let rows = store
        .list_coverage_for_scope_keys(&["ep-1".to_string()])
        .await
        .expect("coverage rows should decode");
    assert_eq!(rows.len(), 2);
    for row in rows {
        chrono::DateTime::parse_from_rfc3339(&row.searched_at)
            .expect("coverage timestamps should use portable RFC 3339 encoding");
    }

    // A different fingerprint reads as uncovered (stale coverage).
    assert!(
        store
            .covered_indexers("ep-1", "series", "fp-b", None)
            .await
            .unwrap()
            .is_empty()
    );

    // Re-search idx-1 under fp-b overwrites its row (upsert on the PK): it now
    // counts for fp-b and no longer for fp-a.
    store
        .record_coverage("ep-1", "series", "idx-1", "fp-b")
        .await
        .unwrap();
    assert_eq!(
        store
            .covered_indexers("ep-1", "series", "fp-b", None)
            .await
            .unwrap(),
        vec!["idx-1".to_string()]
    );
    assert_eq!(
        store
            .covered_indexers("ep-1", "series", "fp-a", None)
            .await
            .unwrap(),
        vec!["idx-2".to_string()]
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn coverage_stale_before_excludes_old_rows() {
    let (services, db) = temp_services("scryer_scope_coverage_stale").await;
    let store = ScopeIndexerCoverageStore::new(services.datastore());
    store
        .record_coverage("movie-1", "movie", "idx-1", "fp")
        .await
        .unwrap();

    // stale_before in the future ⇒ the just-written row is "too old" ⇒ excluded
    // (this is the optional slow re-converge backstop treating it as uncovered).
    let future = chrono::Utc::now() + chrono::Duration::hours(1);
    assert!(
        store
            .covered_indexers("movie-1", "movie", "fp", Some(future))
            .await
            .unwrap()
            .is_empty()
    );

    // stale_before in the past ⇒ the row still counts.
    let past = chrono::Utc::now() - chrono::Duration::hours(1);
    assert_eq!(
        store
            .covered_indexers("movie-1", "movie", "fp", Some(past))
            .await
            .unwrap(),
        vec!["idx-1".to_string()]
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn prune_scope_indexer_removes_only_that_indexer() {
    let (services, db) = temp_services("scryer_scope_coverage_prune_indexer").await;
    let store = ScopeIndexerCoverageStore::new(services.datastore());
    for (scope_key, indexer_id) in [
        ("episode-1", "indexer-a"),
        ("episode-1", "indexer-b"),
        ("episode-2", "indexer-a"),
    ] {
        store
            .record_coverage(scope_key, "series", indexer_id, "fp")
            .await
            .unwrap();
    }

    store
        .prune_scope_indexer("episode-1", "indexer-a")
        .await
        .unwrap();

    assert_eq!(
        store
            .covered_indexers("episode-1", "series", "fp", None)
            .await
            .unwrap(),
        vec!["indexer-b".to_string()]
    );
    assert_eq!(
        store
            .covered_indexers("episode-2", "series", "fp", None)
            .await
            .unwrap(),
        vec!["indexer-a".to_string()]
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn prune_scope_removes_all_rows_for_only_that_scope() {
    let (services, db) = temp_services("scryer_scope_coverage_prune_scope").await;
    let store = ScopeIndexerCoverageStore::new(services.datastore());
    for (scope_key, indexer_id) in [
        ("episode-1", "indexer-a"),
        ("episode-1", "indexer-b"),
        ("episode-2", "indexer-a"),
    ] {
        store
            .record_coverage(scope_key, "series", indexer_id, "fp")
            .await
            .unwrap();
    }

    store.prune_scope("episode-1").await.unwrap();

    assert!(
        store
            .covered_indexers("episode-1", "series", "fp", None)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store
            .covered_indexers("episode-2", "series", "fp", None)
            .await
            .unwrap(),
        vec!["indexer-a".to_string()]
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn prune_scopes_removes_only_the_named_scopes() {
    let (services, db) = temp_services("scryer_scope_coverage_prune_scopes").await;
    let store = ScopeIndexerCoverageStore::new(services.datastore());
    for (scope_key, indexer_id) in [
        ("episode-1", "indexer-a"),
        ("episode-1", "indexer-b"),
        ("episode-2", "indexer-a"),
        ("episode-3", "indexer-a"),
    ] {
        store
            .record_coverage(scope_key, "series", indexer_id, "fp")
            .await
            .unwrap();
    }
    let all_keys = ["episode-1", "episode-2", "episode-3"]
        .map(str::to_string)
        .to_vec();

    store
        .prune_scopes(&[])
        .await
        .expect("an empty list is a no-op");
    assert_eq!(
        store
            .list_coverage_for_scope_keys(&all_keys)
            .await
            .unwrap()
            .len(),
        4
    );

    // Long enough to span several statements, with the named scopes in
    // different ones.
    let mut named = vec!["episode-1".to_string()];
    named.extend((0..1200).map(|index| format!("absent-scope-{index}")));
    named.push("episode-3".to_string());
    store.prune_scopes(&named).await.expect("prune scopes");

    let mut left = store
        .list_coverage_for_scope_keys(&all_keys)
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.scope_key, row.indexer_id))
        .collect::<Vec<_>>();
    left.sort();
    assert_eq!(
        left,
        vec![("episode-2".to_string(), "indexer-a".to_string())]
    );

    let _ = std::fs::remove_file(db);
}
