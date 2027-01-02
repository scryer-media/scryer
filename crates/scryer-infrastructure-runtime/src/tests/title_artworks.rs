use super::*;
use scryer_application::{TITLE_ARTWORK_LIMIT_PER_KIND, TitleArtworkListing, title_artwork_id};

const POSTER_A: &str = "https://artworks.thetvdb.com/banners/fixtures/posters/lantern-a.jpg";
const POSTER_B: &str = "https://artworks.thetvdb.com/banners/fixtures/posters/lantern-b.jpg";
const POSTER_C: &str = "https://artworks.thetvdb.com/banners/fixtures/posters/lantern-c.jpg";
const BACKGROUND_A: &str =
    "https://artworks.thetvdb.com/banners/fixtures/backgrounds/lantern-a.jpg";

fn listing(
    kind: TitleImageKind,
    url: &str,
    rank: i32,
    language: Option<&str>,
) -> TitleArtworkListing {
    TitleArtworkListing {
        kind,
        url: url.to_string(),
        thumbnail_url: Some(format!("{url}?thumb")),
        source: "tvdb".to_string(),
        language: language.map(str::to_string),
        width: Some(680),
        height: Some(1000),
        rank,
    }
}

fn hydration(
    poster_url: Option<&str>,
    background_url: Option<&str>,
    artworks: Option<Vec<TitleArtworkListing>>,
) -> TitleMetadataUpdate {
    TitleMetadataUpdate {
        poster_url: poster_url.map(str::to_string),
        background_url: background_url.map(str::to_string),
        artworks,
        ..TitleMetadataUpdate::default()
    }
}

/// SMG's ranks, per kind, in an order that is not rank order.
fn standard_listings() -> Vec<TitleArtworkListing> {
    vec![
        listing(TitleImageKind::Poster, POSTER_C, 2, None),
        listing(TitleImageKind::Fanart, BACKGROUND_A, 0, None),
        listing(TitleImageKind::Poster, POSTER_B, 1, Some("jpn")),
        listing(TitleImageKind::Poster, POSTER_A, 0, Some("eng")),
    ]
}

/// Counts every write to the artwork tables, so a test can prove a pass
/// wrote nothing.
async fn count_artwork_writes(services: &SqliteServices) {
    sqlx::query("CREATE TABLE artwork_write_count (n INTEGER NOT NULL)")
        .execute(&services.pool)
        .await
        .expect("counter table");
    sqlx::query("INSERT INTO artwork_write_count (n) VALUES (0)")
        .execute(&services.pool)
        .await
        .expect("counter row");
    for table in ["title_artworks", "title_artwork_choices"] {
        for op in ["INSERT", "UPDATE", "DELETE"] {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "CREATE TRIGGER count_{table}_{op} AFTER {op} ON {table}
                 BEGIN UPDATE artwork_write_count SET n = n + 1; END"
            )))
            .execute(&services.pool)
            .await
            .expect("counter trigger");
        }
    }
}

async fn artwork_writes(services: &SqliteServices) -> i64 {
    sqlx::query("SELECT n FROM artwork_write_count")
        .fetch_one(&services.pool)
        .await
        .expect("counter")
        .get::<i64, _>("n")
}

/// Move every gone mark of the title back by `age`, as if made that long ago.
async fn age_gone_marks(services: &SqliteServices, title_id: &str, age: chrono::Duration) {
    sqlx::query(
        "UPDATE title_artworks SET unavailable_at = ?
          WHERE title_id = ? AND unavailable_at IS NOT NULL",
    )
    .bind((Utc::now() - age).to_rfc3339())
    .bind(title_id)
    .execute(&services.pool)
    .await
    .expect("age marks");
}

async fn title_addresses(
    services: &SqliteServices,
    title_id: &str,
) -> (Option<String>, Option<String>) {
    let row = sqlx::query("SELECT poster_url, background_url FROM titles WHERE id = ?")
        .bind(title_id)
        .fetch_one(&services.pool)
        .await
        .expect("title row");
    (row.get("poster_url"), row.get("background_url"))
}

fn image(kind: TitleImageKind, url: &str, seed: &str) -> TitleImageSourceResult {
    test_title_image_source_result(kind, url, "w250", 250, 375, seed)
}

fn changed_event(title_id: &str) -> NewDomainEvent {
    NewDomainEvent {
        event_id: Id::new().0,
        occurred_at: Utc::now(),
        actor_kind: scryer_domain::DomainEventActorKind::System,
        actor_user_id: None,
        actor_display_name: "System".to_string(),
        title_id: Some(title_id.to_string()),
        facet: None,
        correlation_id: None,
        causation_id: None,
        schema_version: 1,
        stream: DomainEventStream::Title {
            title_id: title_id.to_string(),
        },
        payload: DomainEventPayload::TitleArtworkChanged(
            scryer_domain::TitleArtworkChangedEventData {
                title_id: title_id.to_string(),
                kind: "poster".to_string(),
            },
        ),
    }
}

async fn seeded(
    prefix: &str,
) -> (
    SqliteServices,
    std::path::PathBuf,
    TitleStore,
    TitleImageStore,
    Title,
) {
    let (services, db) = temp_services(prefix).await;
    let catalog = title_store(&services);
    let images = title_image_store(&services);
    let title = make_test_title("title-paper-lantern", None);
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");
    (services, db, catalog, images, title)
}

#[tokio::test]
async fn hydration_stores_artworks_and_presents_the_gateways_pick() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_hydrate").await;
    // SMG's poster address need not be one it lists: its rank-0 artwork is
    // presented.
    let unlisted = "https://artworks.thetvdb.com/banners/fixtures/posters/unlisted.jpg";
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(unlisted),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("hydration");

    assert_eq!(
        title_addresses(&services, &title.id).await,
        (Some(POSTER_A.to_string()), Some(BACKGROUND_A.to_string()))
    );
    let posters = images
        .list_title_artworks(&title.id, TitleImageKind::Poster)
        .await
        .expect("list");
    let urls = posters
        .artworks
        .iter()
        .map(|artwork| artwork.url.as_str())
        .collect::<Vec<_>>();
    assert_eq!(urls, [POSTER_A, POSTER_B, POSTER_C]);
    assert_eq!(posters.chosen_artwork_id, None);
    assert_eq!(posters.artworks[0].language.as_deref(), Some("eng"));
    assert_eq!(
        posters.artworks[0].id,
        title_artwork_id(&title.id, TitleImageKind::Poster, POSTER_A)
    );
    assert!(
        !images
            .has_title_artwork_choice(&title.id, TitleImageKind::Poster)
            .await
            .expect("choice")
    );
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn an_unchanged_listing_writes_nothing_and_keeps_gone_marks() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_unchanged").await;
    let update = || {
        hydration(
            Some(POSTER_A),
            Some(BACKGROUND_A),
            Some(standard_listings()),
        )
    };
    catalog
        .update_title_hydrated_metadata(&title.id, update())
        .await
        .expect("first hydration");
    images
        .mark_title_artwork_unavailable(&title.id, TitleImageKind::Poster, POSTER_C)
        .await
        .expect("mark");
    count_artwork_writes(&services).await;

    catalog
        .update_title_hydrated_metadata(&title.id, update())
        .await
        .expect("second hydration");
    assert_eq!(artwork_writes(&services).await, 0);

    // Marking an artwork already marked writes nothing either.
    let again = images
        .mark_title_artwork_unavailable(&title.id, TitleImageKind::Poster, POSTER_C)
        .await
        .expect("mark again");
    assert_eq!(again, None);
    assert_eq!(artwork_writes(&services).await, 0);

    let posters = images
        .list_title_artworks(&title.id, TitleImageKind::Poster)
        .await
        .expect("list");
    assert!(
        posters
            .artworks
            .iter()
            .any(|artwork| artwork.url == POSTER_C && artwork.unavailable)
    );
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn a_gone_automatic_artwork_moves_the_title_to_the_next_one() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_gone").await;
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("hydration");
    sqlx::query("UPDATE titles SET poster_local_path = 'stale' WHERE id = ?")
        .bind(&title.id)
        .execute(&services.pool)
        .await
        .expect("local path");

    let resolution = images
        .mark_title_artwork_unavailable(&title.id, TitleImageKind::Poster, POSTER_A)
        .await
        .expect("mark")
        .expect("the title has this artwork");
    assert!(resolution.changed);
    assert_eq!(resolution.url.as_deref(), Some(POSTER_B));
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_B)
    );
    let local: Option<String> = sqlx::query("SELECT poster_local_path FROM titles WHERE id = ?")
        .bind(&title.id)
        .fetch_one(&services.pool)
        .await
        .expect("row")
        .get("poster_local_path");
    assert_eq!(local, None, "the local path named the old image");

    // A later listing keeps the mark: the title stays on the next artwork.
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("rehydration");
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_B)
    );

    // Every artwork gone, a day apart: with no gateway pick at hand the title
    // keeps what it shows.
    for url in [POSTER_B, POSTER_C] {
        age_gone_marks(&services, &title.id, chrono::Duration::hours(25)).await;
        images
            .mark_title_artwork_unavailable(&title.id, TitleImageKind::Poster, url)
            .await
            .expect("mark")
            .expect("one mark a day is taken");
    }
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_C)
    );

    // The next hydration falls back to the gateway's own pick.
    let pick = "https://artworks.thetvdb.com/banners/fixtures/posters/gateway-pick.jpg";
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(Some(pick), Some(BACKGROUND_A), Some(standard_listings())),
        )
        .await
        .expect("rehydration");
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(pick)
    );
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn gone_marks_are_one_a_day_and_expire_when_the_gateway_lists_them_again() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_mark_bound").await;
    let update = || {
        hydration(
            Some(POSTER_A),
            Some(BACKGROUND_A),
            Some(standard_listings()),
        )
    };
    catalog
        .update_title_hydrated_metadata(&title.id, update())
        .await
        .expect("hydration");
    images
        .mark_title_artwork_unavailable(&title.id, TitleImageKind::Poster, POSTER_A)
        .await
        .expect("mark")
        .expect("the first mark is taken");
    count_artwork_writes(&services).await;

    // A second artwork of the title and kind within a day is not marked: a
    // host refusing everything cannot walk the title through its list.
    let second = images
        .mark_title_artwork_unavailable(&title.id, TitleImageKind::Poster, POSTER_B)
        .await
        .expect("second mark");
    assert_eq!(second, None);
    assert_eq!(artwork_writes(&services).await, 0);
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_B)
    );
    // Another kind is not held back.
    images
        .mark_title_artwork_unavailable(&title.id, TitleImageKind::Fanart, BACKGROUND_A)
        .await
        .expect("fanart mark")
        .expect("a background is marked on its own");

    // A mark younger than three days stays when the gateway lists the
    // artwork again.
    age_gone_marks(&services, &title.id, chrono::Duration::days(2)).await;
    let writes = artwork_writes(&services).await;
    catalog
        .update_title_hydrated_metadata(&title.id, update())
        .await
        .expect("rehydration");
    assert_eq!(artwork_writes(&services).await, writes);
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_B)
    );

    // An older one is cleared and the title presents the artwork again.
    age_gone_marks(&services, &title.id, chrono::Duration::days(4)).await;
    catalog
        .update_title_hydrated_metadata(&title.id, update())
        .await
        .expect("rehydration");
    assert_eq!(
        title_addresses(&services, &title.id).await,
        (Some(POSTER_A.to_string()), Some(BACKGROUND_A.to_string()))
    );
    let posters = images
        .list_title_artworks(&title.id, TitleImageKind::Poster)
        .await
        .expect("list");
    assert!(posters.artworks.iter().all(|artwork| !artwork.unavailable));
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn a_title_with_no_live_artwork_of_a_kind_takes_the_gateways_pick() {
    let (services, db, catalog, _images, title) = seeded("scryer_artworks_fallback").await;
    // Backgrounds only: the poster is the gateway's.
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(vec![listing(TitleImageKind::Fanart, BACKGROUND_A, 0, None)]),
            ),
        )
        .await
        .expect("hydration");
    assert_eq!(
        title_addresses(&services, &title.id).await,
        (Some(POSTER_A.to_string()), Some(BACKGROUND_A.to_string()))
    );
    // The gateway moves its pick; the title follows it.
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_B),
                Some(BACKGROUND_A),
                Some(vec![listing(TitleImageKind::Fanart, BACKGROUND_A, 0, None)]),
            ),
        )
        .await
        .expect("rehydration");
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_B)
    );
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn a_choice_naming_no_stored_artwork_counts_for_nothing_until_listed_again() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_dangling").await;
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("hydration");
    // As after a restore: the choices come back, the artworks do not.
    sqlx::query("DELETE FROM title_artworks WHERE title_id = ?")
        .bind(&title.id)
        .execute(&services.pool)
        .await
        .expect("reset artworks");
    let gone_background = "https://artworks.thetvdb.com/banners/fixtures/backgrounds/dropped.jpg";
    for (kind, url) in [
        (TitleImageKind::Poster, POSTER_B),
        (TitleImageKind::Fanart, gone_background),
    ] {
        sqlx::query(
            "INSERT INTO title_artwork_choices (title_id, kind, artwork_id, chosen_at)
             VALUES (?, ?, ?, ?)",
        )
        .bind(&title.id)
        .bind(kind.as_str())
        .bind(title_artwork_id(&title.id, kind, url))
        .bind(Utc::now().to_rfc3339())
        .execute(&services.pool)
        .await
        .expect("restored choice");
    }
    for kind in [TitleImageKind::Poster, TitleImageKind::Fanart] {
        assert!(
            !images
                .has_title_artwork_choice(&title.id, kind)
                .await
                .expect("choice"),
            "a choice naming no stored artwork is no choice"
        );
    }

    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("rehydration");
    // The listed choice is in force again; the other is gone for good.
    assert!(
        images
            .has_title_artwork_choice(&title.id, TitleImageKind::Poster)
            .await
            .expect("choice")
    );
    assert_eq!(
        title_addresses(&services, &title.id).await,
        (Some(POSTER_B.to_string()), Some(BACKGROUND_A.to_string()))
    );
    let left: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM title_artwork_choices WHERE title_id = ? AND kind = 'fanart'",
    )
    .bind(&title.id)
    .fetch_one(&services.pool)
    .await
    .expect("count")
    .get("n");
    assert_eq!(left, 0, "the dangling choice is pruned");
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn a_choice_survives_the_gateway_dropping_it_until_cleared() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_choice").await;
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("hydration");
    let chosen_id = title_artwork_id(&title.id, TitleImageKind::Poster, POSTER_C);
    let resolution = images
        .choose_title_artwork(
            &title.id,
            TitleImageKind::Poster,
            &chosen_id,
            Some("user-lantern".to_string()),
            image(TitleImageKind::Poster, POSTER_C, "chosen-c"),
            changed_event(&title.id),
        )
        .await
        .expect("choose");
    assert!(resolution.changed);
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_C)
    );
    let stored = images
        .get_title_image_blob_for_source(&title.id, TitleImageKind::Poster, "w250", POSTER_C)
        .await
        .expect("blob");
    assert!(stored.is_some(), "the picked image is stored with the pick");
    let other = images
        .get_title_image_blob_for_source(&title.id, TitleImageKind::Poster, "w250", POSTER_A)
        .await
        .expect("blob");
    assert!(
        other.is_none(),
        "a token for another address gets no stored image"
    );

    // The gateway stops listing the chosen poster and poster B.
    let fewer = vec![
        listing(TitleImageKind::Poster, POSTER_A, 0, Some("eng")),
        listing(TitleImageKind::Fanart, BACKGROUND_A, 1, None),
    ];
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(Some(POSTER_A), Some(BACKGROUND_A), Some(fewer.clone())),
        )
        .await
        .expect("rehydration");
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_C)
    );
    let posters = images
        .list_title_artworks(&title.id, TitleImageKind::Poster)
        .await
        .expect("list");
    let kept = posters
        .artworks
        .iter()
        .map(|artwork| (artwork.url.as_str(), artwork.listed))
        .collect::<Vec<_>>();
    assert_eq!(kept, [(POSTER_A, true), (POSTER_C, false)]);
    assert_eq!(
        posters.chosen_artwork_id.as_deref(),
        Some(chosen_id.as_str())
    );

    let cleared = images
        .clear_title_artwork_choice(&title.id, TitleImageKind::Poster)
        .await
        .expect("clear");
    assert!(cleared.changed);
    assert_eq!(cleared.url.as_deref(), Some(POSTER_A));
    let posters = images
        .list_title_artworks(&title.id, TitleImageKind::Poster)
        .await
        .expect("list");
    assert_eq!(
        posters.artworks.len(),
        1,
        "the unlisted choice left with it"
    );
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn choosing_an_artwork_marked_gone_clears_the_mark() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_rechoose").await;
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("hydration");
    images
        .mark_title_artwork_unavailable(&title.id, TitleImageKind::Poster, POSTER_B)
        .await
        .expect("mark");
    images
        .choose_title_artwork(
            &title.id,
            TitleImageKind::Poster,
            &title_artwork_id(&title.id, TitleImageKind::Poster, POSTER_B),
            None,
            image(TitleImageKind::Poster, POSTER_B, "back-b"),
            changed_event(&title.id),
        )
        .await
        .expect("choose");
    let posters = images
        .list_title_artworks(&title.id, TitleImageKind::Poster)
        .await
        .expect("list");
    assert!(posters.artworks.iter().all(|artwork| !artwork.unavailable));
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_B)
    );

    let missing = images
        .choose_title_artwork(
            &title.id,
            TitleImageKind::Fanart,
            &title_artwork_id(&title.id, TitleImageKind::Poster, POSTER_B),
            None,
            image(TitleImageKind::Fanart, BACKGROUND_A, "wrong-kind"),
            changed_event(&title.id),
        )
        .await
        .expect_err("a poster is not a background");
    assert_eq!(
        missing
            .reason()
            .and_then(scryer_application::CatalogReason::parse),
        Some(scryer_application::CatalogReason::TitleArtworkNotFound)
    );
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn rematching_forgets_artworks_and_choices() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_rematch").await;
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("hydration");
    images
        .choose_title_artwork(
            &title.id,
            TitleImageKind::Poster,
            &title_artwork_id(&title.id, TitleImageKind::Poster, POSTER_B),
            None,
            image(TitleImageKind::Poster, POSTER_B, "rematch-b"),
            changed_event(&title.id),
        )
        .await
        .expect("choose");
    catalog
        .replace_match_state(&title.id, vec![])
        .await
        .expect("rematch");
    let left: i64 = sqlx::query(
        "SELECT (SELECT COUNT(*) FROM title_artworks) + (SELECT COUNT(*) FROM title_artwork_choices) AS n",
    )
    .fetch_one(&services.pool)
    .await
    .expect("count")
    .get("n");
    assert_eq!(left, 0);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn hydration_without_artworks_keeps_the_stored_ones_and_settings_refresh_uses_them() {
    let (services, db, catalog, images, title) = seeded("scryer_artworks_none").await;
    catalog
        .update_title_hydrated_metadata(
            &title.id,
            hydration(
                Some(POSTER_A),
                Some(BACKGROUND_A),
                Some(standard_listings()),
            ),
        )
        .await
        .expect("hydration");
    images
        .mark_title_artwork_unavailable(&title.id, TitleImageKind::Poster, POSTER_A)
        .await
        .expect("mark");

    // The settings refresh carries the gateway's artworks too, so it cannot
    // put a gone artwork back.
    let changed = catalog
        .update_title_artwork_urls(&[TitleArtworkUrlUpdate {
            title_id: title.id.clone(),
            poster_url: Some(POSTER_A.to_string()),
            background_url: Some(BACKGROUND_A.to_string()),
            artworks: Some(standard_listings()),
        }])
        .await
        .expect("refresh");
    assert_eq!(changed, 0);
    assert_eq!(
        title_addresses(&services, &title.id).await.0.as_deref(),
        Some(POSTER_B)
    );

    // A title the gateway lists nothing for takes its pick as before.
    let bare = make_test_title("title-bare-lantern", None);
    TitleRepository::create(&catalog, bare.clone())
        .await
        .expect("title");
    catalog
        .update_title_hydrated_metadata(&bare.id, hydration(Some(POSTER_A), None, Some(Vec::new())))
        .await
        .expect("hydration");
    assert_eq!(
        title_addresses(&services, &bare.id).await,
        (Some(POSTER_A.to_string()), None)
    );
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn artworks_are_capped_per_kind_keeping_the_best() {
    let (_services, db, catalog, images, title) = seeded("scryer_artworks_cap").await;
    let listings = (0..TITLE_ARTWORK_LIMIT_PER_KIND + 20)
        .map(|index| {
            listing(
                TitleImageKind::Poster,
                &format!("https://artworks.thetvdb.com/banners/fixtures/posters/many-{index}.jpg"),
                index as i32,
                None,
            )
        })
        .collect::<Vec<_>>();
    catalog
        .update_title_hydrated_metadata(&title.id, hydration(None, None, Some(listings)))
        .await
        .expect("hydration");
    let posters = images
        .list_title_artworks(&title.id, TitleImageKind::Poster)
        .await
        .expect("list");
    assert_eq!(posters.artworks.len(), TITLE_ARTWORK_LIMIT_PER_KIND);
    assert_eq!(
        posters.artworks[0].url,
        "https://artworks.thetvdb.com/banners/fixtures/posters/many-0.jpg"
    );
    assert_eq!(
        posters.artworks.last().map(|artwork| artwork.rank),
        Some(TITLE_ARTWORK_LIMIT_PER_KIND as i32 - 1)
    );
    let _ = std::fs::remove_file(db);
}
