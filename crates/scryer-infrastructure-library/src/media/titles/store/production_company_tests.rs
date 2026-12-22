use super::catalog_order_tests::fixture_title;
use super::release_day_tests::root_for;
use super::*;

async fn companies(datastore: &StoreDatastore, title_id: &str) -> Vec<String> {
    crate::media::title_production_companies::load_title_production_companies(
        datastore.read_exec(),
        &[title_id.to_string()],
    )
    .await
    .unwrap()
    .remove(title_id)
    .unwrap_or_default()
}

/// Hydration replaces a movie's production companies as a set in SMG's
/// order, an update that carries none keeps them, and a rematch clears them.
async fn assert_production_companies(datastore: StoreDatastore) {
    let store = TitleStore::new(datastore.clone());
    let movies = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut title = fixture_title("companies-movie", "Fixture companies", None);
    title.root_folder_id = root_for(&datastore, &movies).await;
    TitleRepository::create(&store, title).await.unwrap();
    let update =
        |production_companies: Option<Vec<&str>>| scryer_application::TitleMetadataUpdate {
            production_companies: production_companies
                .map(|names| names.into_iter().map(str::to_string).collect()),
            ..Default::default()
        };

    TitleRepository::update_title_hydrated_metadata(
        &store,
        "companies-movie",
        update(Some(vec!["Partner Pictures", "Netflix"])),
    )
    .await
    .unwrap();
    assert_eq!(
        companies(&datastore, "companies-movie").await,
        ["Partner Pictures", "Netflix"]
    );

    TitleRepository::update_title_hydrated_metadata(&store, "companies-movie", update(None))
        .await
        .unwrap();
    assert_eq!(
        companies(&datastore, "companies-movie").await,
        ["Partner Pictures", "Netflix"],
        "an update without companies keeps the stored rows"
    );

    TitleRepository::update_title_hydrated_metadata(
        &store,
        "companies-movie",
        update(Some(vec!["Netflix"])),
    )
    .await
    .unwrap();
    assert_eq!(companies(&datastore, "companies-movie").await, ["Netflix"]);

    TitleRepository::replace_match_state(&store, "companies-movie", Vec::new(), Vec::new())
        .await
        .unwrap();
    assert!(
        companies(&datastore, "companies-movie").await.is_empty(),
        "a rematch clears the old match's companies"
    );
}

#[tokio::test]
async fn sqlite_hydration_replaces_production_companies() {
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
    assert_production_companies(StoreDatastore::sqlite(
        pool,
        std::sync::Arc::new(tokio::sync::Mutex::new(())),
    ))
    .await;
}

#[tokio::test]
async fn postgres_hydration_replaces_production_companies() {
    let Ok(url) = std::env::var("SCRYER_TEST_POSTGRES_URL") else {
        eprintln!("skipped: SCRYER_TEST_POSTGRES_URL must name an isolated test database");
        return;
    };
    let admin = sqlx::PgPool::connect(&url).await.unwrap();
    let schema = format!("production_companies_{}", uuid::Uuid::new_v4().simple());
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .unwrap();
    let options: sqlx::postgres::PgConnectOptions = url.parse().unwrap();
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_with(options.options([("search_path", schema.as_str())]))
        .await
        .unwrap();
    scryer_infrastructure_datastore::postgres::replay_source_catalog_for_fresh_install(&pool, None)
        .await
        .unwrap();
    assert_production_companies(StoreDatastore::Postgres { pool: pool.clone() }).await;
    pool.close().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin)
        .await
        .unwrap();
}
