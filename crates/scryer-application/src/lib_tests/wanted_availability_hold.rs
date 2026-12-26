use super::*;

/// A monitored movie with no file in the default movie library, hydrated with
/// a theatrical date and no threshold of its own, so the instance default
/// (`released`, estimated 90 days after the theatrical date) decides it.
fn movie_candidate(title_id: &str, theatrical: chrono::NaiveDate) -> MissingTitleCandidate {
    MissingTitleCandidate {
        title_id: title_id.to_string(),
        library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        title_facet: MediaFacet::Movie.as_str().to_string(),
        min_availability: None,
        first_aired: Some(theatrical.format("%Y-%m-%d").to_string()),
        digital_release_date: None,
        metadata_fetched: true,
        movie_release_dates: None,
        created_at: Utc::now().to_rfc3339(),
    }
}

/// One movie inside its availability gate (`film-a`) and one past it
/// (`film-b`). The dates sit 80 and 110 days from the gate's edge.
fn held_and_open_movies() -> (AppUseCase, User, chrono::NaiveDate) {
    let today = Utc::now().date_naive();
    let held_theatrical = today - chrono::Duration::days(10);
    let open_theatrical = today - chrono::Duration::days(200);
    let (app, user) = bootstrap();
    let app = app.with_test_overrides(|services| {
        services.with_media_files(Arc::new(MockMediaFileRepo {
            missing_scope_candidates_override: Some(MissingScopeCandidates {
                titles: vec![
                    movie_candidate("film-a", held_theatrical),
                    movie_candidate("film-b", open_theatrical),
                ],
                ..Default::default()
            }),
            ..Default::default()
        }))
    });
    (app, user, held_theatrical)
}

async fn list(
    app: &AppUseCase,
    user: &User,
    kind: WantedKind,
    facet: Option<MediaFacet>,
) -> (Vec<WantedScopeView>, i64) {
    app.list_wanted_scope_views(
        user,
        kind,
        facet,
        Vec::new(),
        None,
        Default::default(),
        50,
        0,
        crate::ExplanationRead::Read,
    )
    .await
    .expect("list the wanted view")
}

/// Missing means "should exist and does not": the held movie is neither a
/// row nor part of the total that the Wanted counts read.
#[tokio::test]
async fn missing_lists_only_movies_past_their_availability_gate() {
    let (app, user, _) = held_and_open_movies();

    for facet in [None, Some(MediaFacet::Movie)] {
        let (views, total) = list(&app, &user, WantedKind::Missing, facet).await;
        assert_eq!(total, 1, "{views:?}");
        assert_eq!(
            views
                .iter()
                .map(|view| view.title_id.as_str())
                .collect::<Vec<_>>(),
            vec!["film-b"]
        );
        assert!(views.iter().all(|view| view.availability_hold.is_none()));
    }

    // A Missing request derives no Waiting projection.
    let cache = app.runtime.acquisition.wanted_projection_cache.read().await;
    assert!(cache.contains_key(&WantedKind::Missing));
    assert!(!cache.contains_key(&WantedKind::AwaitingAvailability));
}

/// The held movie is listed in the Waiting view with why it waits, and the
/// view honours the facet filter like the others.
#[tokio::test]
async fn awaiting_availability_lists_the_held_movie_with_its_hold() {
    let (app, user, held_theatrical) = held_and_open_movies();

    let (views, total) = list(
        &app,
        &user,
        WantedKind::AwaitingAvailability,
        Some(MediaFacet::Movie),
    )
    .await;
    assert_eq!(total, 1, "{views:?}");
    let held = &views[0];
    assert_eq!(held.title_id, "film-a");
    let hold = held
        .availability_hold
        .as_ref()
        .expect("the held movie's row says why it waits");
    assert_eq!(hold.status, "waiting");
    assert_eq!(hold.reason, "waiting_for_release_date");
    assert!(hold.estimated);
    assert_eq!(
        hold.effective_date.as_deref(),
        Some(
            (held_theatrical + chrono::Duration::days(90))
                .format("%Y-%m-%d")
                .to_string()
                .as_str()
        )
    );
    assert_eq!(hold.release_market, "US");
    assert_eq!(hold.minimum_availability, "released");
    assert_eq!(held.media_type, "movie");
    assert!(!held.is_hot);
    assert_eq!(held.convergence.indexers_routed, 0);

    let (views, total) = list(
        &app,
        &user,
        WantedKind::AwaitingAvailability,
        Some(MediaFacet::Series),
    )
    .await;
    assert_eq!((views.len(), total), (0, 0));
}

/// Search acts on the available movie only: the held one is neither a target
/// of the walk nor a scope of a bulk search over either view.
#[tokio::test]
async fn a_held_movie_is_not_searched() {
    let (app, user, _) = held_and_open_movies();
    let now = Utc::now();

    let targets = app
        .derive_missing_targets_for_search(&now, None, true)
        .await
        .expect("derive the missing targets");
    assert_eq!(
        targets
            .iter()
            .map(|target| target.title_id.as_str())
            .collect::<Vec<_>>(),
        vec!["film-b"]
    );
    let held = app
        .derive_held_movies(&now)
        .await
        .expect("derive the held movies");
    assert_eq!(
        held.iter()
            .map(|movie| movie.title_id.as_str())
            .collect::<Vec<_>>(),
        vec!["film-a"]
    );

    let bulk = |wanted_kind: WantedKind, title_id: &str| AcquisitionSearchRequest {
        wanted_kind,
        facet: Some(MediaFacet::Movie),
        title_id: Some(title_id.to_string()),
        ..Default::default()
    };
    assert_eq!(
        app.resolve_acquisition_search_scopes(&user, &bulk(WantedKind::Missing, "film-b"))
            .await
            .expect("resolve the available movie's scope")
            .len(),
        1
    );
    for kind in [WantedKind::Missing, WantedKind::AwaitingAvailability] {
        assert!(
            app.resolve_acquisition_search_scopes(&user, &bulk(kind, "film-a"))
                .await
                .expect("resolve the held movie's scope")
                .is_empty(),
            "the held movie is not a bulk search scope of {kind:?}"
        );
    }
}

/// Two missing movies, `film-old` from 2001 and `film-new` from 2024, both
/// past their availability gate and present in the catalog.
async fn two_missing_movies() -> (AppUseCase, User) {
    let open_theatrical = Utc::now().date_naive() - chrono::Duration::days(200);
    let (app, user) = bootstrap();
    for (id, year) in [("film-old", 2001), ("film-new", 2024)] {
        let mut title = make_due_hydration_title(id, MediaFacet::Movie, 1);
        title.year = Some(year);
        app.services
            .catalog
            .titles
            .create(title)
            .await
            .expect("create title");
    }
    let app = app.with_test_overrides(|services| {
        services.with_media_files(Arc::new(MockMediaFileRepo {
            missing_scope_candidates_override: Some(MissingScopeCandidates {
                titles: vec![
                    movie_candidate("film-old", open_theatrical),
                    movie_candidate("film-new", open_theatrical),
                ],
                ..Default::default()
            }),
            ..Default::default()
        }))
    });
    (app, user)
}

async fn filtered(app: &AppUseCase, user: &User, filter: WantedViewFilter) -> (Vec<String>, i64) {
    let (views, total) = app
        .list_wanted_scope_views(
            user,
            WantedKind::Missing,
            None,
            Vec::new(),
            None,
            filter,
            50,
            0,
            crate::ExplanationRead::Read,
        )
        .await
        .expect("list the wanted view");
    let mut ids = views
        .into_iter()
        .map(|view| view.title_id)
        .collect::<Vec<_>>();
    ids.sort();
    (ids, total)
}

/// Item types and title conditions narrow the page and its total alike; an
/// empty filter lists what the page listed before.
#[tokio::test]
async fn wanted_filter_narrows_rows_and_total_by_item_type_and_title() {
    let (app, user) = two_missing_movies().await;
    let both = (vec!["film-new".to_string(), "film-old".to_string()], 2);
    assert_eq!(
        filtered(&app, &user, WantedViewFilter::default()).await,
        both
    );
    let types = |item_types: Vec<WantedItemType>, exclude_item_types: Vec<WantedItemType>| {
        WantedViewFilter {
            item_types,
            exclude_item_types,
            ..WantedViewFilter::default()
        }
    };
    assert_eq!(
        filtered(&app, &user, types(vec![WantedItemType::Movie], vec![])).await,
        both
    );
    assert_eq!(
        filtered(
            &app,
            &user,
            types(
                vec![WantedItemType::Episode, WantedItemType::Special],
                vec![]
            )
        )
        .await,
        (vec![], 0)
    );
    assert_eq!(
        filtered(&app, &user, types(vec![], vec![WantedItemType::Movie])).await,
        (vec![], 0)
    );
    assert_eq!(
        filtered(&app, &user, types(vec![], vec![WantedItemType::Special])).await,
        both
    );
    let from_year = |minimum_year| WantedViewFilter {
        title: TitleCatalogFilter {
            minimum_year: Some(minimum_year),
            ..TitleCatalogFilter::default()
        },
        ..WantedViewFilter::default()
    };
    assert_eq!(
        filtered(&app, &user, from_year(2010)).await,
        (vec!["film-new".to_string()], 1)
    );
    assert_eq!(filtered(&app, &user, from_year(2030)).await, (vec![], 0));
    assert_eq!(filtered(&app, &user, from_year(1990)).await, both);
}
