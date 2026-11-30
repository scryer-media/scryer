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

/// A movie automatic search is waiting on is listed as missing with why it
/// waits, while only the movie past its availability gate is a search target.
#[tokio::test]
async fn a_held_movie_is_listed_as_missing_with_its_hold_but_is_not_searched() {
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

    let (views, total) = app
        .list_wanted_scope_views(
            &user,
            WantedKind::Missing,
            Some(MediaFacet::Movie),
            Vec::new(),
            None,
            50,
            0,
        )
        .await
        .expect("list the missing view");
    assert_eq!(total, 2, "{views:?}");

    let held = views
        .iter()
        .find(|view| view.title_id == "film-a")
        .expect("the held movie is listed as missing");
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

    let open = views
        .iter()
        .find(|view| view.title_id == "film-b")
        .expect("the available movie is listed as missing");
    assert!(open.availability_hold.is_none());

    // Search acts on the available movie only: the held one is neither a
    // target of the walk nor a scope of a bulk search over the view.
    let scopes = app
        .derive_missing_scopes(&Utc::now())
        .await
        .expect("derive the missing scopes");
    assert_eq!(
        scopes
            .targets
            .iter()
            .map(|target| target.title_id.as_str())
            .collect::<Vec<_>>(),
        vec!["film-b"]
    );
    assert_eq!(
        scopes
            .held_movies
            .iter()
            .map(|movie| movie.title_id.as_str())
            .collect::<Vec<_>>(),
        vec!["film-a"]
    );
    // A facet-wide bulk search over the view resolves the available movie only.
    let bulk = |title_id: &str| AcquisitionSearchRequest {
        wanted_kind: WantedKind::Missing,
        facet: Some(MediaFacet::Movie),
        title_id: Some(title_id.to_string()),
        ..Default::default()
    };
    assert_eq!(
        app.resolve_acquisition_search_scopes(&user, &bulk("film-b"))
            .await
            .expect("resolve the available movie's scope")
            .len(),
        1
    );
    assert!(
        app.resolve_acquisition_search_scopes(&user, &bulk("film-a"))
            .await
            .expect("resolve the held movie's scope")
            .is_empty(),
        "the held movie is not a bulk search scope"
    );
}
