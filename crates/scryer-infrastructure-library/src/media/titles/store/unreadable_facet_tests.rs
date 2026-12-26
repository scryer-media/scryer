//! A title whose stored facet this build cannot read: no workflow sees it, its
//! folder stays protected, and the counts report it.

use scryer_application::{
    TitleCatalogAggregates, TitleCatalogFilter, TitleCatalogSort, TitleFolderWrite,
    TitleListProjection, TitleRepository,
};

use super::folder_write_tests::{reason, store_with_titles};
use super::*;

const LIBRARY: &str = "movie_default_library";

/// `titles` in the default movie library, `unreadable` of them with a facet no
/// build knows.
async fn store_with_unreadable(
    titles: &[&str],
    unreadable: &[&str],
) -> (TitleStore, sqlx::SqlitePool) {
    let (store, pool) = store_with_titles(titles).await;
    for id in unreadable {
        sqlx::query("UPDATE titles SET facet = 'synthetic-facet' WHERE id = ?1")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }
    (store, pool)
}

fn ids(titles: Vec<Title>) -> Vec<String> {
    titles.into_iter().map(|title| title.id).collect()
}

#[tokio::test]
async fn list_and_single_reads_leave_an_unreadable_title_out() {
    let (store, _pool) = store_with_unreadable(&["emberfall", "cinderwake"], &["emberfall"]).await;

    assert_eq!(ids(store.list(None, None).await.unwrap()), ["cinderwake"]);
    assert_eq!(
        ids(store.list(Some(MediaFacet::Movie), None).await.unwrap()),
        ["cinderwake"]
    );
    assert!(store.get_by_id("emberfall").await.unwrap().is_none());
    assert_eq!(
        ids(store
            .get_by_ids(&["emberfall".into(), "cinderwake".into()])
            .await
            .unwrap()),
        ["cinderwake"]
    );
}

#[tokio::test]
async fn title_counts_report_unreadable_titles_apart_from_every_other_count() {
    let (store, _pool) =
        store_with_unreadable(&["emberfall", "cinderwake", "ashgrove"], &["emberfall"]).await;
    let counts = store.title_counts().await.unwrap();
    assert_eq!(counts.unreadable, 1);
    assert_eq!((counts.total, counts.monitored, counts.movie), (2, 2, 2));
}

#[tokio::test]
async fn a_facet_stored_in_another_case_is_still_read() {
    let (store, pool) = store_with_titles(&["emberfall"]).await;
    sqlx::query("UPDATE titles SET facet = 'Movie'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(ids(store.list(None, None).await.unwrap()), ["emberfall"]);
    assert_eq!(store.title_counts().await.unwrap().unreadable, 0);
}

/// A page ends the walk when it is short, so unreadable rows must neither
/// shorten one nor empty it.
#[tokio::test]
async fn a_page_reads_past_unreadable_titles() {
    let (store, _pool) =
        store_with_unreadable(&["a", "b", "c", "d", "e", "f"], &["a", "b", "c", "e"]).await;
    let first = ids(store.list_page_after_id(None, 2).await.unwrap());
    assert_eq!(first, ["d", "f"]);
    assert!(
        store
            .list_page_after_id(Some("f".into()), 2)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        ids(store
            .list_page_after_id_in_libraries(None, &[LIBRARY.into()], &[], 1)
            .await
            .unwrap()),
        ["d"]
    );
}

#[tokio::test]
async fn catalog_pages_and_totals_agree_without_unreadable_titles() {
    let (store, _pool) = store_with_unreadable(
        &["ashgrove", "brindle", "cinderwake", "driftmoor"],
        &["ashgrove", "cinderwake"],
    )
    .await;
    let mut seen = Vec::new();
    for offset in 0..2 {
        let page = store
            .list_for_libraries_catalog(
                None,
                &[LIBRARY.into()],
                None,
                TitleCatalogFilter::default(),
                TitleCatalogSort::default(),
                1,
                offset,
                TitleListProjection::default(),
                TitleCatalogAggregates {
                    total_count: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(page.total_count, 2);
        assert_eq!(page.has_more, offset == 0);
        assert_eq!(page.items.len(), 1, "no page comes back short");
        seen.extend(ids(page.items));
    }
    assert_eq!(seen, ["brindle", "driftmoor"]);
}

/// The exclusion is a list of ids read once from the facet index, never a
/// check that fetches each title's row.
#[tokio::test]
async fn the_catalog_exclusion_is_read_once_from_an_index() {
    let (_store, pool) = store_with_titles(&["emberfall"]).await;
    let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "EXPLAIN QUERY PLAN SELECT COUNT(*) FROM titles
          WHERE titles.library_id IN ('{LIBRARY}') AND {CATALOG_READABLE_FACET_SQL}"
    )))
    .fetch_all(&pool)
    .await
    .unwrap();
    let plan = plan.into_iter().map(|row| row.3).collect::<Vec<_>>();
    assert!(
        !plan.iter().any(|step| step.contains("CORRELATED")),
        "{plan:?}"
    );
    assert!(
        plan.iter()
            .any(|step| step.contains("SEARCH unreadable") && step.contains("INDEX")),
        "{plan:?}"
    );
}

#[tokio::test]
async fn hydration_never_takes_an_unreadable_title() {
    let (store, pool) = store_with_unreadable(&["emberfall", "cinderwake"], &["emberfall"]).await;
    sqlx::query("UPDATE titles SET metadata_hydration_next_attempt_at = '2020-01-01T00:00:00Z'")
        .execute(&pool)
        .await
        .unwrap();
    let due = store.list_titles_due_for_hydration(1, &[]).await.unwrap();
    assert_eq!(
        due.into_iter()
            .map(|pending| pending.title.id)
            .collect::<Vec<_>>(),
        ["cinderwake"]
    );
    assert_eq!(
        store
            .list_title_ids_with_metadata_hydration_due(None, &[LIBRARY.into()])
            .await
            .unwrap(),
        ["cinderwake"]
    );
}

#[tokio::test]
async fn an_unreadable_titles_folder_stays_protected() {
    let (store, _pool) = store_with_unreadable(&["emberfall", "cinderwake"], &["emberfall"]).await;
    let folder = "/srv/fixture-root/Emberfall";
    store
        .assign_title_folders(&[TitleFolderWrite::assign("emberfall", folder)])
        .await
        .unwrap();

    let owners = store
        .list_folder_path_owner_candidates(LIBRARY, "cinderwake", &[folder.into()])
        .await
        .unwrap();
    assert_eq!(owners.len(), 1);
    assert_eq!(owners[0].title_id, "emberfall");
    assert_eq!(owners[0].facet, Err(scryer_domain::UnreadableFacet));
    assert!(
        store
            .list_delete_preview_info()
            .await
            .unwrap()
            .contains(&owners[0])
    );
    assert_eq!(
        store.list_title_folder_owners().await.unwrap(),
        [("emberfall".to_string(), folder.to_string())]
    );
    // Permission checks still resolve the library the title belongs to.
    assert_eq!(
        store
            .list_library_ids_for_titles(&["emberfall".into()])
            .await
            .unwrap()
            .len(),
        1
    );
    let refused = store
        .assign_title_folders(&[TitleFolderWrite::assign("cinderwake", folder)])
        .await
        .unwrap_err();
    assert_eq!(
        reason(refused),
        scryer_application::error_reasons::folder_ownership::FolderOwnershipReason::FolderAlreadyOwnedTitle.code()
    );
}

#[tokio::test]
async fn the_catalog_says_whether_it_may_hold_an_unreadable_title() {
    let (store, pool) = store_with_titles(&["emberfall", "cinderwake"]).await;
    assert!(!store.may_hold_unreadable_titles().await.unwrap());
    sqlx::query("UPDATE titles SET facet = 'synthetic-facet' WHERE id = 'emberfall'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.may_hold_unreadable_titles().await.unwrap());
}
