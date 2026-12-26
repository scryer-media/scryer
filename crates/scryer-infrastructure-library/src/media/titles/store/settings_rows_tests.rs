//! Label, search language and search alias rows against the real schema.

use chrono::Utc;
use scryer_application::{
    ShowRepository, TitleCatalogAggregates, TitleCatalogFilter, TitleCatalogSort,
    TitleListProjection, TitleRepository,
};
use scryer_domain::{Title, TitleSettingsPatch};
use sqlx::SqlitePool;

use super::super::TitleStore;
use super::super::catalog_order_tests::fixture_title;
use super::super::owned_probe_tests::datastore;
use crate::media::shows::store::ShowStore;
use crate::queries::sql_runtime::{SqlTx, StoreDatastore};

fn pool(datastore: &StoreDatastore) -> SqlitePool {
    match datastore {
        StoreDatastore::Sqlite { pool, .. } => pool.clone(),
        StoreDatastore::Postgres { .. } => unreachable!("the fixture is SQLite"),
    }
}

async fn store_with_title(title: Title) -> (TitleStore, SqlitePool) {
    let datastore = datastore().await;
    let pool = pool(&datastore);
    let store = TitleStore::new(datastore);
    store
        .create(rooted(&pool, title).await)
        .await
        .expect("title should be created");
    (store, pool)
}

/// `title` under its library's own root folder, which every title needs.
async fn rooted(pool: &SqlitePool, mut title: Title) -> Title {
    title.root_folder_id =
        sqlx::query_scalar("SELECT id FROM library_roots WHERE library_id = ? AND is_default = 1")
            .bind(&title.library_id)
            .fetch_one(pool)
            .await
            .expect("the library has a default root");
    title
}

fn title_with_lists() -> Title {
    let mut title = fixture_title("title-heron", "Heron Lane", Some(2020));
    title.tags = vec!["ember".into(), "cinder".into()];
    title.options.search_languages = Some(vec!["deu".into(), "fra".into()]);
    title.options.search_aliases = vec!["Heron Road".into()];
    title
}

/// Counts every row inserted into or deleted from the child tables.
async fn watch_child_writes(pool: &SqlitePool) {
    sqlx::query("CREATE TABLE child_writes (table_name TEXT NOT NULL)")
        .execute(pool)
        .await
        .unwrap();
    for table in [
        "title_tags",
        "title_search_languages",
        "title_search_aliases",
        "title_tag_definitions",
    ] {
        for event in ["INSERT", "UPDATE", "DELETE"] {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "CREATE TRIGGER watch_{table}_{event} AFTER {event} ON {table}
                 BEGIN INSERT INTO child_writes VALUES ('{table}'); END"
            )))
            .execute(pool)
            .await
            .unwrap();
        }
    }
}

async fn child_writes(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT table_name FROM child_writes ORDER BY rowid")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn registered(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT label FROM title_tag_definitions ORDER BY label")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_save_that_changes_no_list_writes_no_child_row() {
    let (store, pool) = store_with_title(title_with_lists()).await;
    watch_child_writes(&pool).await;

    let saved = store
        .update_monitored("title-heron", false)
        .await
        .expect("title should save");

    assert!(!saved.monitored);
    assert_eq!(saved.tags, vec!["ember", "cinder"]);
    assert_eq!(child_writes(&pool).await, Vec::<String>::new());
}

#[tokio::test]
async fn a_label_change_writes_the_labels_only() {
    let (store, pool) = store_with_title(title_with_lists()).await;
    watch_child_writes(&pool).await;

    let saved = store
        .update_user_tags("title-heron", &["ash".into()], &["ember".into()])
        .await
        .expect("labels should save");

    assert_eq!(saved.tags, vec!["cinder", "ash"]);
    assert_eq!(
        saved.options.search_languages,
        Some(vec!["deu".to_string(), "fra".to_string()])
    );
    assert_eq!(saved.options.search_aliases, vec!["Heron Road"]);
    assert_eq!(
        child_writes(&pool).await,
        vec![
            "title_tags",
            "title_tags",
            "title_tag_definitions",
            "title_tags",
            "title_tags",
        ],
        "two memberships out, one label registered, two memberships in"
    );
}

/// A catalog page reads the lists after the page itself; each title still
/// carries its own, in the page's order.
#[tokio::test]
async fn a_catalog_page_carries_each_titles_lists() {
    let (store, pool) = store_with_title(title_with_lists()).await;
    let mut bare = fixture_title("title-wren", "Wren Hollow", Some(2021));
    bare.options.search_languages = Some(Vec::new());
    store
        .create(rooted(&pool, bare).await)
        .await
        .expect("title should be created");
    let mut labelled = fixture_title("title-aster", "Aster Mill", Some(2022));
    labelled.tags = vec!["ember".into()];
    store
        .create(rooted(&pool, labelled).await)
        .await
        .expect("title should be created");

    let library = scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);
    let page = store
        .list_for_libraries_catalog(
            None,
            &[library],
            None,
            TitleCatalogFilter::default(),
            TitleCatalogSort::default(),
            10,
            0,
            TitleListProjection::default(),
            TitleCatalogAggregates::default(),
        )
        .await
        .expect("page should load");

    let lists = page
        .items
        .iter()
        .map(|title| {
            (
                title.id.as_str(),
                title.tags.clone(),
                title.options.search_languages.clone(),
                title.options.search_aliases.clone(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        lists,
        vec![
            ("title-aster", vec!["ember".to_string()], None, vec![]),
            (
                "title-heron",
                vec!["ember".to_string(), "cinder".to_string()],
                Some(vec!["deu".to_string(), "fra".to_string()]),
                vec!["Heron Road".to_string()],
            ),
            ("title-wren", vec![], Some(vec![]), vec![]),
        ]
    );
}

#[tokio::test]
async fn six_hundred_labels_are_stored_in_order() {
    let labels = (0..600)
        .map(|index| format!("label-{index:03}"))
        .collect::<Vec<_>>();
    let mut title = fixture_title("title-heron", "Heron Lane", Some(2020));
    title.tags = labels.clone();
    let (store, pool) = store_with_title(title).await;

    let loaded = store
        .get_by_id("title-heron")
        .await
        .unwrap()
        .expect("title should load");
    assert_eq!(loaded.tags.len(), 600);
    assert_eq!(loaded.tags[0], "label-000");
    assert_eq!(loaded.tags[200], "label-200");
    assert_eq!(loaded.tags[599], "label-599");
    assert_eq!(loaded.tags, labels);
    let positions: (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(DISTINCT position), MIN(position), MAX(position) FROM title_tags",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(positions, (600, 0, 599));
}

#[tokio::test]
async fn saving_a_loaded_title_does_not_bring_a_deleted_tag_back() {
    let (_store, pool) = store_with_title(title_with_lists()).await;
    let stale = title_with_lists();
    sqlx::query("DELETE FROM title_tag_definitions WHERE label = 'ember'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "DELETE FROM title_tags WHERE tag_id NOT IN (SELECT id FROM title_tag_definitions)",
    )
    .execute(&pool)
    .await
    .unwrap();

    let mut tx = SqlTx::Sqlite(pool.begin().await.unwrap());
    super::replace_title_settings_rows_tx(&mut tx, &stale, super::MissingLabels::LeaveOut)
        .await
        .expect("rows should save");
    match tx {
        SqlTx::Sqlite(tx) => tx.commit().await.unwrap(),
        SqlTx::Postgres(_) => unreachable!("the fixture is SQLite"),
    }

    assert_eq!(registered(&pool).await, vec!["cinder"]);
    let kept: Vec<String> = sqlx::query_scalar(
        "SELECT d.label FROM title_tags t JOIN title_tag_definitions d ON d.id = t.tag_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(kept, vec!["cinder"]);
}

#[tokio::test]
async fn adding_a_label_registers_only_that_label() {
    let (_store, pool) = store_with_title(title_with_lists()).await;
    let mut patched = title_with_lists();
    patched.tags.push("ash".into());
    sqlx::query(
        "DELETE FROM title_tags
          WHERE tag_id = (SELECT id FROM title_tag_definitions WHERE label = 'ember')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("DELETE FROM title_tag_definitions WHERE label = 'ember'")
        .execute(&pool)
        .await
        .unwrap();

    let mut tx = SqlTx::Sqlite(pool.begin().await.unwrap());
    super::replace_title_settings_rows_tx(
        &mut tx,
        &patched,
        super::MissingLabels::Register(&["ash".to_string()]),
    )
    .await
    .expect("rows should save");
    match tx {
        SqlTx::Sqlite(tx) => tx.commit().await.unwrap(),
        SqlTx::Postgres(_) => unreachable!("the fixture is SQLite"),
    }

    assert_eq!(registered(&pool).await, vec!["ash", "cinder"]);
    let kept: Vec<String> = sqlx::query_scalar(
        "SELECT d.label FROM title_tags t JOIN title_tag_definitions d ON d.id = t.tag_id
          ORDER BY t.position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(kept, vec!["cinder", "ash"]);
}

/// The change a library scan saves when it finds a title's season folders.
fn season_folders_patch() -> TitleSettingsPatch {
    TitleSettingsPatch {
        use_season_folders: Some(Some(false)),
        ..Default::default()
    }
}

async fn definition_id(pool: &SqlitePool, label: &str) -> String {
    sqlx::query_scalar("SELECT id FROM title_tag_definitions WHERE label = ?")
        .bind(label)
        .fetch_one(pool)
        .await
        .expect("the label is registered")
}

#[tokio::test]
async fn a_season_folder_save_does_not_bring_a_deleted_tag_back() {
    let (store, pool) = store_with_title(title_with_lists()).await;
    store
        .delete_title_tag_definition(&definition_id(&pool, "ember").await)
        .await
        .expect("the tag should be deleted");

    let saved = store
        .update_metadata(
            "title-heron",
            None,
            None,
            Some(season_folders_patch()),
            None,
        )
        .await
        .expect("the season folder setting should save");

    assert_eq!(saved.options.use_season_folders, Some(false));
    assert_eq!(saved.tags, vec!["cinder"]);
    assert_eq!(registered(&pool).await, vec!["cinder"]);
}

#[tokio::test]
async fn a_season_folder_save_keeps_a_renamed_tag_renamed() {
    let (store, pool) = store_with_title(title_with_lists()).await;
    store
        .update_title_tag_definition(
            &definition_id(&pool, "ember").await,
            Some("glow".into()),
            None,
            Utc::now(),
        )
        .await
        .expect("the tag should be renamed");

    let saved = store
        .update_metadata(
            "title-heron",
            None,
            None,
            Some(season_folders_patch()),
            None,
        )
        .await
        .expect("the season folder setting should save");

    assert_eq!(saved.options.use_season_folders, Some(false));
    assert_eq!(saved.tags, vec!["glow", "cinder"]);
    assert_eq!(registered(&pool).await, vec!["cinder", "glow"]);
}

#[tokio::test]
async fn a_season_folder_save_keeps_settings_saved_by_someone_else() {
    let (store, _pool) = store_with_title(title_with_lists()).await;
    store
        .update_metadata(
            "title-heron",
            None,
            None,
            Some(TitleSettingsPatch {
                quality_profile_id: Some(Some("profile-harbor".into())),
                search_aliases: Some(vec!["Heron Row".into()]),
                ..Default::default()
            }),
            None,
        )
        .await
        .expect("the quality profile should save");

    let saved = store
        .update_metadata(
            "title-heron",
            None,
            None,
            Some(season_folders_patch()),
            None,
        )
        .await
        .expect("the season folder setting should save");

    assert_eq!(saved.options.use_season_folders, Some(false));
    assert_eq!(
        saved.options.quality_profile_id,
        Some("profile-harbor".to_string())
    );
    assert_eq!(saved.options.search_aliases, vec!["Heron Row"]);
    assert_eq!(
        saved.options.search_languages,
        Some(vec!["deu".to_string(), "fra".to_string()])
    );
    assert_eq!(saved.tags, vec!["ember", "cinder"]);
}

#[tokio::test]
async fn labels_removed_from_a_series_movie_stay_removed_when_metadata_syncs() {
    let datastore = datastore().await;
    let pool = pool(&datastore);
    let titles = TitleStore::new(datastore.clone());
    titles
        .create(
            rooted(
                &pool,
                fixture_title("title-heron", "Heron Lane", Some(2020)),
            )
            .await,
        )
        .await
        .expect("title should be created");
    let shows = ShowStore::new(datastore);
    let link = series_movie_link();
    let created = shows
        .upsert_series_movie_link(link.clone())
        .await
        .expect("a new link takes the labels it came with");
    assert_eq!(created.tags, vec!["ember"]);

    let cleared = shows
        .update_series_movie_link_user_tags("link-heron", &[], &["ember".into()])
        .await
        .expect("the label should be removed");
    assert_eq!(cleared.tags, Vec::<String>::new());

    let synced = shows
        .upsert_series_movie_link(link)
        .await
        .expect("the stale copy should save");
    assert_eq!(synced.tags, Vec::<String>::new());
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM series_movie_link_tags")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

fn series_movie_link() -> scryer_domain::SeriesMovieLink {
    let now = Utc::now();
    scryer_domain::SeriesMovieLink {
        id: "link-heron".into(),
        series_title_id: "title-heron".into(),
        movie: scryer_domain::MovieEntity {
            id: "movie-heron".into(),
            title: "Heron Lane: The Film".into(),
            sort_title: None,
            slug: None,
            year: Some(2021),
            overview: None,
            poster_url: None,
            background_url: None,
            language: None,
            runtime_minutes: None,
            content_status: None,
            studio: None,
            digital_release_date: None,
            imdb_id: None,
            tvdb_id: None,
            tmdb_id: None,
            mal_id: None,
            anidb_id: None,
            ratings: None,
            credits: None,
            created_at: now,
            updated_at: now,
        },
        placement: None,
        narrative_order: None,
        after_season: None,
        before_season: None,
        linked_episode_id: None,
        association_confidence: None,
        continuity_status: None,
        movie_form: None,
        confidence: None,
        signal_summary: None,
        source: None,
        monitoring_override: None,
        metadata_active: true,
        monitored: true,
        legacy_collection_id: None,
        tags: vec!["ember".into()],
        created_at: now,
        updated_at: now,
    }
}
