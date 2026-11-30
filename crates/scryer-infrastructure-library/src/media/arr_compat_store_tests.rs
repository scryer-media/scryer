use super::*;

async fn store() -> (ArrCompatStore, sqlx::SqlitePool) {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool, None, true,
    )
    .await
    .unwrap();
    let store = ArrCompatStore::new(StoreDatastore::Sqlite {
        pool: pool.clone(),
        writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
    });
    (store, pool)
}

fn ids(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

async fn row_count(pool: &sqlx::SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM arr_compat_ids")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn ids_are_allocated_once_in_order_and_kept() {
    let (store, pool) = store().await;
    let first = store
        .arr_ids(ArrIdKind::Title, &ids(&["quiet", "lantern", "quiet"]))
        .await
        .unwrap();
    assert_eq!(first.len(), 2);
    assert!(first["quiet"] < first["lantern"]);
    assert_eq!(row_count(&pool).await, 2);

    // A second read of the same records writes nothing and returns the same ids.
    let again = store
        .arr_ids(ArrIdKind::Title, &ids(&["lantern", "quiet"]))
        .await
        .unwrap();
    assert_eq!(again, first);
    assert_eq!(row_count(&pool).await, 2);

    // A store over the same database resolves the same ids both ways.
    let reopened = ArrCompatStore::new(store.datastore.clone());
    assert_eq!(
        reopened
            .arr_ids(ArrIdKind::Title, &ids(&["quiet"]))
            .await
            .unwrap()["quiet"],
        first["quiet"]
    );
    assert_eq!(
        reopened
            .scryer_id(ArrIdKind::Title, first["lantern"])
            .await
            .unwrap()
            .as_deref(),
        Some("lantern")
    );
}

#[tokio::test]
async fn kinds_never_share_an_id_and_lookups_check_the_kind() {
    let (store, _pool) = store().await;
    let title = store
        .arr_ids(ArrIdKind::Title, &ids(&["same"]))
        .await
        .unwrap()["same"];
    let file = store
        .arr_ids(ArrIdKind::MediaFile, &ids(&["same"]))
        .await
        .unwrap()["same"];
    let episode = store
        .arr_ids(ArrIdKind::Episode, &ids(&["same"]))
        .await
        .unwrap()["same"];
    assert!(title != file && file != episode && title != episode);
    assert_eq!(
        store.scryer_id(ArrIdKind::MediaFile, title).await.unwrap(),
        None
    );
    assert_eq!(
        store
            .scryer_id(ArrIdKind::MediaFile, file)
            .await
            .unwrap()
            .as_deref(),
        Some("same")
    );
    assert_eq!(
        store.scryer_id(ArrIdKind::Title, 999_999).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn an_id_is_never_reissued_after_its_row_is_gone() {
    let (store, pool) = store().await;
    let old = store
        .arr_ids(ArrIdKind::Title, &ids(&["harbour"]))
        .await
        .unwrap()["harbour"];
    sqlx::query("DELETE FROM arr_compat_ids")
        .execute(&pool)
        .await
        .unwrap();
    let new = store
        .arr_ids(ArrIdKind::Title, &ids(&["paper"]))
        .await
        .unwrap()["paper"];
    assert!(new > old);
}

#[tokio::test]
async fn lists_longer_than_one_statement_are_split() {
    let (store, pool) = store().await;
    let names: Vec<String> = (0..7).map(|n| format!("title-{n}")).collect();
    let _lowered = crate::media::id_list_statements::lower_max_binds_for_tests(3);
    let allocated = store.arr_ids(ArrIdKind::Title, &names).await.unwrap();
    assert_eq!(allocated.len(), 7);
    assert_eq!(row_count(&pool).await, 7);
    let again = store.arr_ids(ArrIdKind::Title, &names).await.unwrap();
    assert_eq!(again, allocated);
    let distinct: HashSet<i64> = allocated.values().copied().collect();
    assert_eq!(distinct.len(), 7);
}

#[tokio::test]
async fn a_command_naming_the_most_ids_is_stored_and_read_back_in_order() {
    let (store, _pool) = store().await;
    let run_ids: Vec<String> = (0..scryer_application::arr_compat::ARR_COMMAND_MAX_IDS)
        .rev()
        .map(|n| format!("{n:08x}-0000-4000-8000-{n:012x}"))
        .collect();
    let first = store.create_command("user-a", &run_ids).await.unwrap();
    let record = store.command(first).await.unwrap().expect("stored command");
    assert_eq!(record.actor_user_id, "user-a");
    assert_eq!(record.run_ids, run_ids);

    // The same runs posted again make a new command, never a conflict.
    let second = store.create_command("user-b", &run_ids).await.unwrap();
    assert_ne!(second, first);
    assert_eq!(
        store.command(second).await.unwrap().unwrap().actor_user_id,
        "user-b"
    );
    assert_eq!(store.command(second + 1).await.unwrap(), None);
}
