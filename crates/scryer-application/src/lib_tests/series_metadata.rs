use super::*;

#[tokio::test]
async fn create_collection_and_episode() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "The Odes".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,

                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");

    let episode = app
        .create_episode(
            &user,
            title.id.clone(),
            Some(collection.id.clone()),
            "standard".into(),
            Some("1".into()),
            Some("1".into()),
            Some("Pilot".into()),
            Some("Pilot".into()),
            None,
            Some(1_200),
            false,
            false,
        )
        .await
        .expect("create episode");

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    let episodes = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes");

    assert_eq!(collections.len(), 1);
    assert_eq!(collections[0].id, collection.id);
    assert_eq!(episodes.len(), 1);
    assert_eq!(episodes[0].id, episode.id);
}

#[tokio::test]
async fn series_hydration_persists_and_clears_episode_image_url() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Still Frames".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb_id", "880088")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 880_001,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let mut episodes = vec![EpisodeMetadata {
        tvdb_id: 880_101,
        tmdb_id: None,
        episode_number: 1,
        name: "A Still Frame".into(),
        aired: "2026-01-01".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: "A frame is captured.".into(),
        absolute_number: "1".into(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: " https://image.tmdb.org/t/p/original/still-a.jpg ".into(),
    }];

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    let collection = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections")
        .into_iter()
        .next()
        .expect("collection created");
    let hydrated = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes");
    assert_eq!(
        hydrated[0].image_url.as_deref(),
        Some("https://image.tmdb.org/t/p/original/still-a.jpg")
    );

    episodes[0].image_url = "https://image.tmdb.org/t/p/original/still-b.jpg".into();
    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    let updated = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes after image update");
    assert_eq!(
        updated[0].image_url.as_deref(),
        Some("https://image.tmdb.org/t/p/original/still-b.jpg")
    );

    episodes[0].image_url = "not-a-url".into();
    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    let cleared = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes after image clear");
    assert_eq!(cleared[0].image_url, None);
}

#[tokio::test]
async fn a_first_still_from_hydration_asks_for_the_titles_masters() {
    use super::overlay_settings_store::{
        SettingsOnlyOverlayStore, settings_only_overlays_keeping_masters,
    };
    let (app, user) = bootstrap();
    let overlays =
        settings_only_overlays_keeping_masters(Arc::new(SettingsOnlyOverlayStore::default()));
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));
    let asked = || {
        app.poster_overlays()
            .expect("overlays")
            .take_episode_master_request()
    };
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Late Stills".into(),
                facet: MediaFacet::Series,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb_id", "880077")],
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let seasons = vec![SeasonMetadata {
        tvdb_id: 880_701,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let mut episodes = vec![EpisodeMetadata {
        tvdb_id: 880_711,
        tmdb_id: None,
        episode_number: 1,
        name: "Before Its Still".into(),
        aired: "2026-01-01".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: "1".into(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: String::new(),
    }];
    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    assert!(
        asked().is_empty(),
        "a new episode has no file to keep a still for"
    );

    // The still arrives on a later refresh: the title's masters are asked for.
    episodes[0].image_url = "https://image.tmdb.org/t/p/original/late-still.jpg".into();
    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    let request = asked();
    assert_eq!(
        request.titles.into_iter().collect::<Vec<_>>(),
        vec![title.id.clone()]
    );
    assert!(!request.all);

    // Nothing changed: nothing asked.
    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    assert!(asked().is_empty());

    // A changed still keeps the master already fetched: nothing asked.
    episodes[0].image_url = "https://image.tmdb.org/t/p/original/other-still.jpg".into();
    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    assert!(asked().is_empty());
}

#[tokio::test]
async fn series_hydration_refreshes_episode_air_dates_and_clears_one_upstream_drops() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Slated Later".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb_id", "880099")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 880_003,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let episode = |number: i32, aired: &str| EpisodeMetadata {
        tvdb_id: 880_300 + i64::from(number),
        tmdb_id: None,
        episode_number: number,
        name: format!("Episode {number}"),
        aired: aired.into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: number.to_string(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: String::new(),
    };
    let air_dates_by_number = |episodes: &[Episode]| {
        let mut rows = episodes
            .iter()
            .map(|episode| {
                (
                    episode.episode_number.clone().unwrap_or_default(),
                    episode.air_date.clone(),
                )
            })
            .collect::<Vec<_>>();
        rows.sort();
        rows
    };

    // E01 is dated on first hydration; E02 is announced without a date.
    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &[episode(1, "2026-03-01"), episode(2, "")],
        &[],
        &[],
    )
    .await;
    let collection = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections")
        .into_iter()
        .next()
        .expect("collection created");
    let hydrated = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes");
    assert_eq!(
        air_dates_by_number(&hydrated),
        vec![
            ("1".to_string(), Some("2026-03-01".to_string())),
            ("2".to_string(), None),
        ]
    );

    // The network reschedules E01 and finally dates E02.
    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &[episode(1, "2026-03-08"), episode(2, "2026-03-15")],
        &[],
        &[],
    )
    .await;
    let refreshed = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes after date refresh");
    assert_eq!(
        air_dates_by_number(&refreshed),
        vec![
            ("1".to_string(), Some("2026-03-08".to_string())),
            ("2".to_string(), Some("2026-03-15".to_string())),
        ]
    );

    // Upstream is authoritative: a later payload that omits E02's date
    // clears the stored one.
    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &[episode(1, "2026-03-08"), episode(2, "")],
        &[],
        &[],
    )
    .await;
    let cleared = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes after date drop");
    assert_eq!(
        air_dates_by_number(&cleared),
        vec![
            ("1".to_string(), Some("2026-03-08".to_string())),
            ("2".to_string(), None),
        ]
    );
}

#[tokio::test]
async fn series_hydration_clears_the_contiguous_number_of_episodes_it_no_longer_names() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Renumbered Cour".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb_id", "880188")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 880_002,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let episode = |number: i32, contiguous: Option<i32>| EpisodeMetadata {
        tvdb_id: 880_200 + i64::from(number),
        tmdb_id: None,
        episode_number: number,
        name: format!("Episode {number}"),
        aired: "2026-01-01".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: number.to_string(),
        contiguous_absolute_number: contiguous,
        season_number: 1,
        image_url: String::new(),
    };
    let contiguous_by_number = |episodes: &[Episode]| {
        let mut rows = episodes
            .iter()
            .map(|episode| {
                (
                    episode.episode_number.clone().unwrap_or_default(),
                    episode.absolute_number.clone(),
                    episode.contiguous_absolute_number,
                )
            })
            .collect::<Vec<_>>();
        rows.sort();
        rows
    };

    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &[
            episode(1, Some(1)),
            episode(2, Some(2)),
            episode(3, Some(3)),
        ],
        &[],
        &[],
    )
    .await;
    let collection = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections")
        .into_iter()
        .next()
        .expect("collection created");

    // TVDB renumbered E03 away and the story episode now sits at E04, which
    // carries contiguous 3. The stale row must not keep 3 alongside it.
    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &[
            episode(1, Some(1)),
            episode(2, Some(2)),
            episode(4, Some(3)),
        ],
        &[],
        &[],
    )
    .await;
    let renumbered = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes after renumbering");
    assert_eq!(
        contiguous_by_number(&renumbered),
        vec![
            ("1".to_string(), Some("1".to_string()), Some(1)),
            ("2".to_string(), Some("2".to_string()), Some(2)),
            // Only the contiguous column is cleared; raw keeps its value.
            ("3".to_string(), Some("3".to_string()), None),
            ("4".to_string(), Some("4".to_string()), Some(3)),
        ]
    );
    assert_eq!(
        app.services
            .catalog
            .shows
            .find_episode_by_title_and_absolute_number(&title.id, "3")
            .await
            .expect("absolute lookup")
            .and_then(|episode| episode.episode_number),
        Some("4".to_string()),
        "the contiguous 3 names exactly one episode"
    );

    // A response naming no episodes says nothing about the stored ones.
    app.create_series_seasons_and_episodes(&title, &seasons, &[], &[], &[])
        .await;
    let after_empty = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes after an empty response");
    assert_eq!(
        contiguous_by_number(&after_empty),
        contiguous_by_number(&renumbered)
    );
}

#[tokio::test]
async fn series_hydration_refreshes_an_episode_the_same_response_names_twice() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Twice Named Cour".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb_id", "880377")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 880_003,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let episode = |number: i32, name: &str| EpisodeMetadata {
        tvdb_id: 880_400 + i64::from(number),
        tmdb_id: None,
        episode_number: number,
        name: name.to_string(),
        aired: "2026-01-01".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: String::new(),
    };

    // The second row for episode 2 is judged against the episode the first
    // row created, so it refreshes that episode instead of creating another.
    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &[
            episode(1, "Opening"),
            episode(2, "First Spelling"),
            episode(2, "Second Spelling"),
            episode(3, "Closing"),
        ],
        &[],
        &[],
    )
    .await;

    let collection = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections")
        .into_iter()
        .next()
        .expect("collection created");
    let mut stored = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes")
        .into_iter()
        .map(|episode| (episode.episode_number.unwrap_or_default(), episode.title))
        .collect::<Vec<_>>();
    stored.sort();
    assert_eq!(
        stored,
        vec![
            ("1".to_string(), Some("Opening".to_string())),
            ("2".to_string(), Some("Second Spelling".to_string())),
            ("3".to_string(), Some("Closing".to_string())),
        ]
    );
}

#[tokio::test]
async fn anime_hybrid_movie_mapping_creates_series_movie_link() {
    let (app, user) = bootstrap();
    let app = app.with_test_overrides(|services| {
        services.with_metadata_gateway(Arc::new(MockMetadataGateway {
            movies: HashMap::from([(
                131_963,
                MovieMetadata {
                    target_key: None,
                    smg_id: None,
                    primary_source: "tvdb".into(),
                    tvdb_id: Some(131_963),
                    name: "Iron Rail".into(),
                    slug: "iron-rail".into(),
                    year: Some(2020),
                    content_status: "Released".into(),
                    overview: "A train mission.".into(),
                    poster_url: "https://example.com/iron-rail.jpg".into(),
                    background_url: None,
                    language: "eng".into(),
                    original_language: Some("jpn".into()),
                    runtime_minutes: 117,
                    sort_title: "Iron Rail".into(),
                    imdb_id: "tt11032374".into(),
                    tmdb_id: None,
                    popularity: None,
                    anidb_id: None,
                    canonical_tags: vec![],
                    studio: "ufotable".into(),
                    tmdb_release_date: Some("2020-10-16".into()),
                    ratings: Default::default(),
                    credits: Vec::new(),
                    ..Default::default()
                },
            )]),
        }))
    });
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Blade Summit".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb_id", "348545")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![
        SeasonMetadata {
            tvdb_id: 10,
            tmdb_id: None,
            number: 0,
            label: "Specials".into(),
            episode_type: "special".into(),
            poster_url: None,
        },
        SeasonMetadata {
            tvdb_id: 11,
            tmdb_id: None,
            number: 1,
            label: "Season 1".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
    ];
    let episodes = vec![
        EpisodeMetadata {
            tvdb_id: 1001,
            tmdb_id: None,
            episode_number: 1,
            name: "Cruelty".into(),
            aired: "2019-04-06".into(),
            runtime_minutes: 24,
            is_filler: false,
            is_recap: false,
            overview: "Episode 1".into(),
            absolute_number: "1".into(),
            contiguous_absolute_number: None,
            season_number: 1,
            image_url: String::new(),
        },
        EpisodeMetadata {
            tvdb_id: 1002,
            tmdb_id: None,
            episode_number: 26,
            name: "New Mission".into(),
            aired: "2019-09-28".into(),
            runtime_minutes: 24,
            is_filler: false,
            is_recap: false,
            overview: "Episode 26".into(),
            absolute_number: "26".into(),
            contiguous_absolute_number: None,
            season_number: 1,
            image_url: String::new(),
        },
        EpisodeMetadata {
            tvdb_id: 2001,
            tmdb_id: None,
            episode_number: 1,
            name: "Iron Rail".into(),
            aired: "2020-10-10".into(),
            runtime_minutes: 117,
            is_filler: false,
            is_recap: false,
            overview: "Special cut".into(),
            absolute_number: String::new(),
            contiguous_absolute_number: None,
            season_number: 0,
            image_url: String::new(),
        },
    ];
    let anime_mappings = vec![AnimeMapping {
        mal_id: Some(40456),
        mal_dub_id: None,
        anilist_id: None,
        anidb_id: None,
        kitsu_id: None,
        simkl_id: None,
        thetvdb_id: Some(348545),
        themoviedb_id: Some(438759),
        imdb_id: None,
        trakt_id: None,
        alt_tvdb_id: Some(131_963),
        thetvdb_season: Some(0),
        thetvdb_part: None,
        score: None,
        anime_media_type: "TV".into(),
        global_media_type: "series".into(),
        status: "finished".into(),
        mapping_type: String::new(),
        episode_mappings: vec![AnimeEpisodeMapping {
            tvdb_season: 0,
            episode_start: 1,
            episode_end: 1,
        }],
    }];
    let anime_movies = vec![AnimeMovie {
        movie_tvdb_id: Some(131_963),
        movie_tmdb_id: Some(438759),
        movie_imdb_id: Some("tt11032374".into()),
        movie_mal_id: Some(40456),
        movie_anidb_id: None,
        name: "Iron Rail".into(),
        slug: "iron-rail".into(),
        year: Some(2020),
        content_status: "released".into(),
        overview: "Blade Summit: Ember Rail".into(),
        poster_url: "poster".into(),
        language: "eng".into(),
        runtime_minutes: 117,
        sort_title: "Iron Rail".into(),
        imdb_id: "tt11032374".into(),
        studio: "ufotable".into(),
        digital_release_date: Some("2020-10-16".into()),
        association_confidence: "high".into(),
        continuity_status: "canon".into(),
        movie_form: "movie".into(),
        placement: "ordered".into(),
        confidence: "high".into(),
        signal_summary: "TVDB marked special as critical to story".into(),
    }];

    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &episodes,
        &anime_mappings,
        &anime_movies,
    )
    .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    assert!(
        collections
            .iter()
            .all(|collection| collection.label.as_deref() != Some("Iron Rail"))
    );
    let links = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list series movie links");
    assert_eq!(links.len(), 1);
    let link = &links[0];
    assert_eq!(link.movie.title, "Iron Rail");
    assert_eq!(link.movie.tvdb_id.as_deref(), Some("131963"));
    assert_eq!(link.movie.imdb_id.as_deref(), Some("tt11032374"));
    assert_eq!(link.continuity_status.as_deref(), Some("canon"));
    assert_eq!(link.association_confidence.as_deref(), Some("high"));

    let specials = collections
        .iter()
        .find(|collection| collection.collection_type == CollectionType::Specials)
        .expect("specials collection should exist");
    let specials_episodes = app
        .list_episodes(&user, &specials.id)
        .await
        .expect("list specials episodes");
    assert_eq!(specials_episodes.len(), 1);
    assert_eq!(specials_episodes[0].title.as_deref(), Some("Iron Rail"));
    assert_eq!(
        link.linked_episode_id.as_deref(),
        Some(specials_episodes[0].id.as_str())
    );
}

#[tokio::test]
async fn series_season_zero_creates_canonical_specials_collection() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Halted Ambitions".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![
        SeasonMetadata {
            tvdb_id: 80,
            tmdb_id: None,
            number: 0,
            label: "Specials".into(),
            episode_type: "special".into(),
            poster_url: None,
        },
        SeasonMetadata {
            tvdb_id: 81,
            tmdb_id: None,
            number: 1,
            label: "Season 1".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
    ];
    let episodes = vec![
        EpisodeMetadata {
            tvdb_id: 8001,
            tmdb_id: None,
            episode_number: 1,
            name: "Special Episode".into(),
            aired: "2003-11-01".into(),
            runtime_minutes: 22,
            is_filler: false,
            is_recap: false,
            overview: "Special".into(),
            absolute_number: String::new(),
            contiguous_absolute_number: None,
            season_number: 0,
            image_url: String::new(),
        },
        EpisodeMetadata {
            tvdb_id: 8101,
            tmdb_id: None,
            episode_number: 1,
            name: "Pilot".into(),
            aired: "2003-11-02".into(),
            runtime_minutes: 22,
            is_filler: false,
            is_recap: false,
            overview: "Episode 1".into(),
            absolute_number: "1".into(),
            contiguous_absolute_number: None,
            season_number: 1,
            image_url: String::new(),
        },
    ];

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    let specials = collections
        .iter()
        .find(|collection| {
            collection.collection_type == CollectionType::Specials
                || (collection.collection_type == CollectionType::Season
                    && collection.collection_index == "0")
        })
        .expect("specials collection should exist");
    assert_eq!(specials.collection_type, CollectionType::Specials);
    assert_eq!(specials.collection_index, "0");
    assert!(!specials.monitored);
}

#[tokio::test]
async fn new_regular_season_without_episodes_is_monitored_when_title_is_monitored() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Future Season Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 92,
        tmdb_id: None,
        number: 2,
        label: "Season 2".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];

    app.create_series_seasons_and_episodes(&title, &seasons, &[], &[], &[])
        .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    let season = collections
        .iter()
        .find(|collection| {
            collection.collection_type == CollectionType::Season
                && collection.collection_index == "2"
        })
        .expect("season two collection should exist");

    assert!(
        season.monitored,
        "new regular seasons should auto-monitor for monitored titles even before episodes exist"
    );
}

#[tokio::test]
async fn new_regular_season_without_episodes_is_not_monitored_when_monitor_type_is_none() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Manual Season Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                options: scryer_domain::TitleOptions::from_tag_bag(&[
                    "scryer:monitor-type:none".to_string()
                ]),
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 93,
        tmdb_id: None,
        number: 2,
        label: "Season 2".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];

    app.create_series_seasons_and_episodes(&title, &seasons, &[], &[], &[])
        .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    let season = collections
        .iter()
        .find(|collection| {
            collection.collection_type == CollectionType::Season
                && collection.collection_index == "2"
        })
        .expect("season two collection should exist");

    assert!(
        !season.monitored,
        "monitor-type:none should keep new empty regular seasons unmonitored"
    );
}

#[tokio::test]
async fn rehydrating_existing_regular_season_preserves_manual_unmonitored_state() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Existing Season Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let existing_collection = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "2".to_string(),
            label: Some("Season 2".to_string()),
            ordered_path: None,
            narrative_order: Some("2".to_string()),
            first_episode_number: None,
            last_episode_number: None,
            monitored: false,
            created_at: Utc::now(),
        })
        .await
        .expect("seed existing season collection");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 94,
        tmdb_id: None,
        number: 2,
        label: "Season 2".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];

    app.create_series_seasons_and_episodes(&title, &seasons, &[], &[], &[])
        .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    let season = collections
        .iter()
        .find(|collection| {
            collection.collection_type == CollectionType::Season
                && collection.collection_index == "2"
        })
        .expect("season two collection should exist");

    assert_eq!(season.id, existing_collection.id);
    assert!(
        !season.monitored,
        "rehydration should not retroactively flip existing manually unmonitored seasons"
    );
}

/// A refresh neither rewrites a season or an episode of an unknown type nor
/// makes a second one beside it, and new episodes join the season kept there.
#[tokio::test]
async fn a_refresh_leaves_rows_of_an_unknown_type_alone_and_makes_none_beside_them() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Untyped Rows Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let shows = &app.services.catalog.shows;
    let mut untyped_seasons = Vec::new();
    for number in ["0", "2"] {
        untyped_seasons.push(
            shows
                .create_collection(Collection {
                    id: format!("untyped-season-{number}"),
                    title_id: title.id.clone(),
                    collection_type: CollectionType::Unknown,
                    collection_index: number.to_string(),
                    label: Some("Volume".to_string()),
                    ordered_path: None,
                    narrative_order: None,
                    first_episode_number: None,
                    last_episode_number: None,
                    monitored: true,
                    created_at: Utc::now(),
                })
                .await
                .expect("seed untyped collection"),
        );
    }
    let untyped_episode = shows
        .create_episode(Episode {
            layout: None,
            id: "untyped-episode".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(untyped_seasons[1].id.clone()),
            episode_type: scryer_domain::EpisodeType::Unknown,
            episode_number: Some("1".to_string()),
            season_number: Some("2".to_string()),
            episode_label: None,
            title: Some("Chapter".to_string()),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: Some(40),
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("seed untyped episode");

    let season = |number: i32| SeasonMetadata {
        tvdb_id: 9_400 + i64::from(number),
        tmdb_id: None,
        number,
        label: format!("Season {number}"),
        episode_type: "official".into(),
        poster_url: None,
    };
    let episode = |season_number: i32, episode_number: i32| EpisodeMetadata {
        tvdb_id: 94_000 + i64::from(season_number * 10 + episode_number),
        tmdb_id: None,
        episode_number,
        name: format!("Episode {episode_number}"),
        aired: "2026-01-01".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: "Overview".into(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number,
        image_url: String::new(),
    };
    let seasons = [season(0), season(1), season(2)];
    let episodes = [episode(0, 1), episode(1, 1), episode(2, 1), episode(2, 2)];
    for _ in 0..2 {
        app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
            .await;
    }

    let collections = shows
        .list_collections_for_title(&title.id)
        .await
        .expect("list collections");
    assert_eq!(collections.len(), 3);
    for untyped in &untyped_seasons {
        let stored = collections
            .iter()
            .find(|collection| collection.collection_index == untyped.collection_index)
            .expect("the season's place is kept");
        assert_eq!(stored.id, untyped.id);
        assert_eq!(stored.collection_type, CollectionType::Unknown);
        assert_eq!(stored.label.as_deref(), Some("Volume"));
    }

    let stored = shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes");
    assert_eq!(stored.len(), 4);
    let at = |season: &str, number: &str| {
        stored
            .iter()
            .find(|episode| {
                episode.season_number.as_deref() == Some(season)
                    && episode.episode_number.as_deref() == Some(number)
            })
            .expect("the episode is stored")
    };
    let kept = at("2", "1");
    assert_eq!(kept.id, untyped_episode.id);
    assert_eq!(kept.title.as_deref(), Some("Chapter"));
    assert_eq!(kept.air_date, None);
    assert_eq!(kept.tvdb_id, None);
    assert_eq!(kept.contiguous_absolute_number, Some(40));
    assert_eq!(
        at("2", "2").collection_id.as_ref(),
        Some(&untyped_seasons[1].id)
    );
    assert_eq!(
        at("0", "1").collection_id.as_ref(),
        Some(&untyped_seasons[0].id)
    );
}

#[tokio::test]
async fn series_rollout_reuses_legacy_season_zero_specials_collection() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Legacy Specials Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let legacy_specials = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "0".into(),
            Some("Season 0".into()),
            None,
            None,
            None,
        )
        .await
        .expect("create legacy season zero collection");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 90,
        tmdb_id: None,
        number: 0,
        label: "Specials".into(),
        episode_type: "special".into(),
        poster_url: None,
    }];
    let episodes = vec![EpisodeMetadata {
        tvdb_id: 9001,
        tmdb_id: None,
        episode_number: 1,
        name: "Pilot Special".into(),
        aired: "2004-01-01".into(),
        runtime_minutes: 22,
        is_filler: false,
        is_recap: false,
        overview: "Legacy special".into(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number: 0,
        image_url: String::new(),
    }];

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    let logical_specials: Vec<&Collection> = collections
        .iter()
        .filter(|collection| {
            collection.collection_type == CollectionType::Specials
                || (collection.collection_type == CollectionType::Season
                    && collection.collection_index == "0")
        })
        .collect();
    assert_eq!(logical_specials.len(), 1);
    assert_eq!(logical_specials[0].id, legacy_specials.id);
    assert_eq!(logical_specials[0].collection_type, CollectionType::Season);

    let episodes = app
        .list_episodes(&user, &legacy_specials.id)
        .await
        .expect("list legacy season zero episodes");
    assert_eq!(episodes.len(), 1);
}

#[tokio::test]
async fn anime_mapping_without_movie_link_does_not_create_series_movie_link() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Given".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb_id", "361218")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![
        SeasonMetadata {
            tvdb_id: 20,
            tmdb_id: None,
            number: 0,
            label: "Specials".into(),
            episode_type: "special".into(),
            poster_url: None,
        },
        SeasonMetadata {
            tvdb_id: 21,
            tmdb_id: None,
            number: 1,
            label: "Season 1".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
    ];
    let episodes = vec![
        EpisodeMetadata {
            tvdb_id: 3001,
            tmdb_id: None,
            episode_number: 1,
            name: "Kids in the Chorus".into(),
            aired: "2019-07-12".into(),
            runtime_minutes: 23,
            is_filler: false,
            is_recap: false,
            overview: "Episode 1".into(),
            absolute_number: "1".into(),
            contiguous_absolute_number: None,
            season_number: 1,
            image_url: String::new(),
        },
        EpisodeMetadata {
            tvdb_id: 3002,
            tmdb_id: None,
            episode_number: 1,
            name: "OVA".into(),
            aired: "2020-02-01".into(),
            runtime_minutes: 23,
            is_filler: false,
            is_recap: false,
            overview: "Special".into(),
            absolute_number: String::new(),
            contiguous_absolute_number: None,
            season_number: 0,
            image_url: String::new(),
        },
    ];
    let anime_mappings = vec![AnimeMapping {
        mal_id: Some(40421),
        mal_dub_id: None,
        anilist_id: None,
        anidb_id: None,
        kitsu_id: None,
        simkl_id: None,
        thetvdb_id: Some(361218),
        themoviedb_id: None,
        imdb_id: None,
        trakt_id: None,
        alt_tvdb_id: None,
        thetvdb_season: Some(0),
        thetvdb_part: None,
        score: None,
        anime_media_type: "TV".into(),
        global_media_type: "series".into(),
        status: "finished".into(),
        mapping_type: String::new(),
        episode_mappings: vec![AnimeEpisodeMapping {
            tvdb_season: 0,
            episode_start: 1,
            episode_end: 1,
        }],
    }];

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &anime_mappings, &[])
        .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    assert!(
        collections
            .iter()
            .all(|collection| collection.collection_type != CollectionType::Movie)
    );
    let links = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list series movie links");
    assert!(links.is_empty(), "unexpected series movie link created");
}

#[tokio::test]
async fn anime_hydration_persists_scoped_anibridge_ids_for_episode_and_full_season() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "The Apiary Almanac".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb_id", "431162")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![SeasonMetadata {
        tvdb_id: 4_311_622,
        tmdb_id: None,
        number: 2,
        label: "Season 2".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let episodes = (1..=24)
        .map(|episode_number| EpisodeMetadata {
            tvdb_id: 431_162_200 + i64::from(episode_number),
            tmdb_id: None,
            episode_number,
            name: format!("Episode {episode_number}"),
            aired: "2025-01-10".into(),
            runtime_minutes: 24,
            is_filler: false,
            is_recap: false,
            overview: String::new(),
            absolute_number: episode_number.to_string(),
            contiguous_absolute_number: None,
            season_number: 2,
            image_url: String::new(),
        })
        .collect::<Vec<_>>();
    let anime_mappings = vec![AnimeMapping {
        mal_id: Some(58514),
        mal_dub_id: Some(999_58514),
        anilist_id: Some(176301),
        anidb_id: Some(18562),
        kitsu_id: Some(48924),
        simkl_id: Some(231_001),
        thetvdb_id: Some(431162),
        themoviedb_id: Some(156_067),
        imdb_id: Some(2_024_544),
        trakt_id: Some(314_159),
        alt_tvdb_id: None,
        thetvdb_season: Some(2),
        thetvdb_part: Some(1),
        score: Some(1.0),
        anime_media_type: "TV".into(),
        global_media_type: "series".into(),
        status: "current".into(),
        mapping_type: "R".into(),
        episode_mappings: vec![AnimeEpisodeMapping {
            tvdb_season: 2,
            episode_start: 1,
            episode_end: 24,
        }],
    }];

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &anime_mappings, &[])
        .await;

    let collections = app
        .services
        .catalog
        .shows
        .list_collections_for_title(&title.id)
        .await
        .expect("list collections");
    let season_two = collections
        .iter()
        .find(|collection| collection.collection_index == "2")
        .expect("season two collection");
    let collection_ids = app
        .services
        .catalog
        .shows
        .list_collection_external_ids(&season_two.id)
        .await
        .expect("list collection external ids");
    assert!(
        collection_ids.iter().any(|id| {
            id.source == "anilist"
                && id.external_id == "176301"
                && id.source_scope.as_deref() == Some("R")
        }),
        "expected full-season scoped AniList ID"
    );
    assert!(
        collection_ids
            .iter()
            .any(|id| id.source == "simkl" && id.external_id == "231001"),
        "expected all available AniBridge ID sources to be persisted"
    );

    let episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes");
    let episode_23 = episodes
        .iter()
        .find(|episode| {
            episode.season_number.as_deref() == Some("2")
                && episode.episode_number.as_deref() == Some("23")
        })
        .expect("season two episode 23");
    let episode_ids = app
        .services
        .catalog
        .shows
        .list_episode_external_ids(&episode_23.id)
        .await
        .expect("list episode external ids");
    assert!(
        episode_ids.iter().any(|id| {
            id.source == "anilist"
                && id.external_id == "176301"
                && id.source_scope.as_deref() == Some("R")
        }),
        "expected episode-scoped AniList ID"
    );
}

#[tokio::test]
async fn anime_movies_create_series_movie_links_without_collection_metadata() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Stoneguard".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                options: scryer_domain::TitleOptions::from_tag_bag(&[
                    "scryer:monitor-specials:false".to_string(),
                ]),
                external_ids: vec![ExternalId::new("tvdb_id", "267440")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![
        SeasonMetadata {
            tvdb_id: 50,
            tmdb_id: None,
            number: 0,
            label: "Specials".into(),
            episode_type: "special".into(),
            poster_url: None,
        },
        SeasonMetadata {
            tvdb_id: 51,
            tmdb_id: None,
            number: 1,
            label: "Season 1".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
        SeasonMetadata {
            tvdb_id: 52,
            tmdb_id: None,
            number: 2,
            label: "Season 2".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
    ];
    let episodes = vec![
        EpisodeMetadata {
            tvdb_id: 5001,
            tmdb_id: None,
            episode_number: 1,
            name: "To You, in 2000 Winters".into(),
            aired: "2013-04-07".into(),
            runtime_minutes: 24,
            is_filler: false,
            is_recap: false,
            overview: "Episode 1".into(),
            absolute_number: "1".into(),
            contiguous_absolute_number: None,
            season_number: 1,
            image_url: String::new(),
        },
        EpisodeMetadata {
            tvdb_id: 6001,
            tmdb_id: None,
            episode_number: 1,
            name: "Iron Colossus".into(),
            aired: "2017-04-01".into(),
            runtime_minutes: 24,
            is_filler: false,
            is_recap: false,
            overview: "Episode 1".into(),
            absolute_number: "26".into(),
            contiguous_absolute_number: None,
            season_number: 2,
            image_url: String::new(),
        },
    ];

    let anime_movies = vec![
        AnimeMovie {
            movie_tvdb_id: Some(379088),
            movie_tmdb_id: Some(379088),
            movie_imdb_id: Some("tt3865768".into()),
            movie_mal_id: Some(23775),
            movie_anidb_id: None,
            name: "Stoneguard: Amber Bow and Quiver".into(),
            slug: "amber-bow-and-quiver".into(),
            year: Some(2014),
            content_status: "released".into(),
            overview: "Recap of episodes 1-13.".into(),
            poster_url: "poster-stoneguard".into(),
            language: "eng".into(),
            runtime_minutes: 120,
            sort_title: "Amber Bow and Quiver".into(),
            imdb_id: "tt3865768".into(),
            studio: "WIT Studio".into(),
            digital_release_date: Some("2014-11-22".into()),
            association_confidence: "high".into(),
            continuity_status: "unknown".into(),
            movie_form: "recap".into(),
            placement: "specials".into(),
            confidence: "high".into(),
            signal_summary: "TVDB special category marks this as a recap".into(),
        },
        AnimeMovie {
            movie_tvdb_id: Some(131963),
            movie_tmdb_id: Some(438759),
            movie_imdb_id: Some("tt11032374".into()),
            movie_mal_id: Some(40456),
            movie_anidb_id: None,
            name: "Iron Rail".into(),
            slug: "iron-rail".into(),
            year: Some(2020),
            content_status: "released".into(),
            overview: "Canon bridge movie".into(),
            poster_url: "poster-ds".into(),
            language: "eng".into(),
            runtime_minutes: 117,
            sort_title: "Iron Rail".into(),
            imdb_id: "tt11032374".into(),
            studio: "ufotable".into(),
            digital_release_date: Some("2020-10-16".into()),
            association_confidence: "high".into(),
            continuity_status: "canon".into(),
            movie_form: "movie".into(),
            placement: "ordered".into(),
            confidence: "high".into(),
            signal_summary: "TVDB marked special as critical to story".into(),
        },
    ];

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &anime_movies)
        .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    let specials = collections
        .iter()
        .find(|collection| collection.collection_type == CollectionType::Specials)
        .expect("specials collection should exist");
    assert!(!specials.monitored);
    assert!(
        collections
            .iter()
            .all(|collection| collection.collection_type != CollectionType::Movie)
    );
    let links = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list series movie links");
    assert_eq!(links.len(), 2);
    let recap = links
        .iter()
        .find(|link| link.movie.title == "Stoneguard: Amber Bow and Quiver")
        .expect("recap movie link");
    assert_eq!(recap.movie_form.as_deref(), Some("recap"));
    assert!(recap.linked_episode_id.is_none());
    assert!(
        !recap.monitored,
        "recaps require an explicit operator choice"
    );
    let explicitly_disabled_recap = app
        .set_series_movie_monitored(&user, &recap.id, false)
        .await
        .expect("record explicit disabled choice");
    assert_eq!(explicitly_disabled_recap.monitoring_override, Some(false));
    let ordered = links
        .iter()
        .find(|link| link.movie.title == "Iron Rail")
        .expect("ordered movie link");
    assert_eq!(ordered.continuity_status.as_deref(), Some("canon"));
    assert!(ordered.linked_episode_id.is_none());
    assert!(
        !ordered.monitored,
        "derived links stay unmonitored until the title explicitly uses All or Missing"
    );

    app.update_title_metadata(
        &user,
        &title.id,
        None,
        None,
        Some(scryer_domain::TitleSettingsPatch {
            monitor_type: Some(Some(scryer_domain::MonitorType::AllEpisodes)),
            ..Default::default()
        }),
    )
    .await
    .expect("set explicit all monitor mode");
    let all_links = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list policy-selected links");
    let all_ordered = all_links
        .iter()
        .find(|link| link.movie.title == "Iron Rail")
        .expect("ordered movie link");
    let all_recap = all_links
        .iter()
        .find(|link| link.movie.title == "Stoneguard: Amber Bow and Quiver")
        .expect("recap movie link");
    assert!(all_ordered.monitored);
    assert!(!all_recap.monitored);

    app.update_title_metadata(
        &user,
        &title.id,
        None,
        None,
        Some(scryer_domain::TitleSettingsPatch {
            monitor_type: Some(Some(scryer_domain::MonitorType::MissingAndFutureEpisodes)),
            ..Default::default()
        }),
    )
    .await
    .expect("set explicit missing monitor mode");
    let missing_links = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list missing-policy links");
    let missing_ordered = missing_links
        .iter()
        .find(|link| link.movie.title == "Iron Rail")
        .expect("ordered movie link");
    assert!(missing_ordered.monitored);

    app.set_series_movie_monitored(&user, &missing_ordered.id, false)
        .await
        .expect("explicitly disable canonical movie");
    app.update_title_metadata(
        &user,
        &title.id,
        None,
        None,
        Some(scryer_domain::TitleSettingsPatch {
            monitor_type: Some(Some(scryer_domain::MonitorType::AllEpisodes)),
            ..Default::default()
        }),
    )
    .await
    .expect("refresh explicit all monitor mode");
    let overridden = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list overridden links")
        .into_iter()
        .find(|link| link.id == missing_ordered.id)
        .expect("canonical movie link");
    assert_eq!(overridden.monitoring_override, Some(false));
    assert!(!overridden.monitored);
}

#[tokio::test]
async fn anime_series_movie_refresh_updates_localized_movie_entity_metadata() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Vanguard Academy".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![
        SeasonMetadata {
            tvdb_id: 10,
            tmdb_id: None,
            number: 0,
            label: "Specials".into(),
            episode_type: "special".into(),
            poster_url: None,
        },
        SeasonMetadata {
            tvdb_id: 11,
            tmdb_id: None,
            number: 1,
            label: "Season 1".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
    ];
    let episodes = vec![
        EpisodeMetadata {
            tvdb_id: 1001,
            tmdb_id: None,
            episode_number: 1,
            name: "Episode 1".into(),
            aired: "2018-04-03".into(),
            runtime_minutes: 24,
            is_filler: false,
            is_recap: false,
            overview: "Episode 1".into(),
            absolute_number: "1".into(),
            contiguous_absolute_number: None,
            season_number: 1,
            image_url: String::new(),
        },
        EpisodeMetadata {
            tvdb_id: 2001,
            tmdb_id: None,
            episode_number: 1,
            name: "Twin Sentinels".into(),
            aired: "2018-08-03".into(),
            runtime_minutes: 96,
            is_filler: false,
            is_recap: false,
            overview: "Movie special".into(),
            absolute_number: String::new(),
            contiguous_absolute_number: None,
            season_number: 0,
            image_url: String::new(),
        },
    ];
    let anime_mappings = vec![AnimeMapping {
        mal_id: Some(36665),
        mal_dub_id: None,
        anilist_id: None,
        anidb_id: None,
        kitsu_id: None,
        simkl_id: None,
        thetvdb_id: Some(305074),
        themoviedb_id: Some(505262),
        imdb_id: None,
        trakt_id: None,
        alt_tvdb_id: Some(149921),
        thetvdb_season: Some(0),
        thetvdb_part: None,
        score: None,
        anime_media_type: "TV".into(),
        global_media_type: "series".into(),
        status: "finished".into(),
        mapping_type: String::new(),
        episode_mappings: vec![AnimeEpisodeMapping {
            tvdb_season: 0,
            episode_start: 1,
            episode_end: 1,
        }],
    }];

    let japanese_movie = AnimeMovie {
        movie_tvdb_id: Some(149921),
        movie_tmdb_id: Some(505262),
        movie_imdb_id: Some("tt5626028".into()),
        movie_mal_id: Some(36665),
        movie_anidb_id: None,
        name: "星界学園 THE MOVIE ～二人の英雄～".into(),
        slug: "my-hero-academia-the-movie-two-heroes".into(),
        year: Some(2018),
        content_status: "released".into(),
        overview: "日本語概要".into(),
        poster_url: "poster-ja".into(),
        language: "jpn".into(),
        runtime_minutes: 96,
        sort_title: "星界学園 THE MOVIE ～二人の英雄～".into(),
        imdb_id: "tt5626028".into(),
        studio: "Bones".into(),
        digital_release_date: Some("2018-08-03".into()),
        association_confidence: "high".into(),
        continuity_status: "canon".into(),
        movie_form: "movie".into(),
        placement: "ordered".into(),
        confidence: "high".into(),
        signal_summary: "TVDB special linked to movie".into(),
    };

    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &episodes,
        &anime_mappings,
        std::slice::from_ref(&japanese_movie),
    )
    .await;

    let english_movie = AnimeMovie {
        name: "Vanguard Academy: Twin Sentinels".into(),
        overview: "English overview".into(),
        poster_url: "poster-en".into(),
        language: "eng".into(),
        sort_title: "Vanguard Academy: Twin Sentinels".into(),
        ..japanese_movie.clone()
    };

    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &episodes,
        &anime_mappings,
        std::slice::from_ref(&english_movie),
    )
    .await;

    let links = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list series movie links");
    assert_eq!(links.len(), 1);
    let link = &links[0];

    assert_eq!(
        link.movie.title.as_str(),
        "Vanguard Academy: Twin Sentinels"
    );
    assert_eq!(link.movie.overview.as_deref(), Some("English overview"));
    assert_eq!(link.movie.language.as_deref(), Some("eng"));
}

#[tokio::test]
async fn anime_specials_refresh_updates_localized_series_movie_metadata() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Stoneguard".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let seasons = vec![
        SeasonMetadata {
            tvdb_id: 10,
            tmdb_id: None,
            number: 0,
            label: "Specials".into(),
            episode_type: "special".into(),
            poster_url: None,
        },
        SeasonMetadata {
            tvdb_id: 11,
            tmdb_id: None,
            number: 1,
            label: "Season 1".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
    ];
    let episodes = vec![EpisodeMetadata {
        tvdb_id: 1001,
        tmdb_id: None,
        episode_number: 1,
        name: "Episode 1".into(),
        aired: "2013-04-07".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: "Episode 1".into(),
        absolute_number: "1".into(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: String::new(),
    }];

    let japanese_special = AnimeMovie {
        movie_tvdb_id: Some(379088),
        movie_tmdb_id: Some(379088),
        movie_imdb_id: Some("tt3865768".into()),
        movie_mal_id: Some(23775),
        movie_anidb_id: None,
        name: "石衛 前編～紅蓮の弓矢～".into(),
        slug: "amber-bow-and-quiver".into(),
        year: Some(2014),
        content_status: "released".into(),
        overview: "日本語概要".into(),
        poster_url: "poster-ja".into(),
        language: "jpn".into(),
        runtime_minutes: 120,
        sort_title: "石衛 前編～紅蓮の弓矢～".into(),
        imdb_id: "tt3865768".into(),
        studio: "WIT Studio".into(),
        digital_release_date: Some("2014-11-22".into()),
        association_confidence: "high".into(),
        continuity_status: "unknown".into(),
        movie_form: "recap".into(),
        placement: "specials".into(),
        confidence: "high".into(),
        signal_summary: "TVDB special category marks this as a recap".into(),
    };

    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &episodes,
        &[],
        std::slice::from_ref(&japanese_special),
    )
    .await;

    let english_special = AnimeMovie {
        name: "Stoneguard: Amber Bow and Quiver".into(),
        overview: "English recap overview".into(),
        poster_url: "poster-en".into(),
        language: "eng".into(),
        sort_title: "Stoneguard: Amber Bow and Quiver".into(),
        ..japanese_special.clone()
    };

    app.create_series_seasons_and_episodes(
        &title,
        &seasons,
        &episodes,
        &[],
        std::slice::from_ref(&english_special),
    )
    .await;

    let links = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list series movie links");
    assert_eq!(links.len(), 1);
    let link = &links[0];

    assert_eq!(link.movie.title, "Stoneguard: Amber Bow and Quiver");
    assert_eq!(
        link.movie.overview.as_deref(),
        Some("English recap overview")
    );
    assert_eq!(link.movie.language.as_deref(), Some("eng"));
}

#[tokio::test]
async fn read_collection_by_id_returns_item() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Read Collection".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,

                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");

    let found = app
        .get_collection(&user, &collection.id)
        .await
        .expect("get collection")
        .expect("found collection");

    assert_eq!(found.id, collection.id);
    assert_eq!(found.collection_index, collection.collection_index);
}

#[tokio::test]
async fn read_episode_by_id_returns_item() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Read Episode".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,

                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");

    let episode = app
        .create_episode(
            &user,
            title.id.clone(),
            Some(collection.id.clone()),
            "standard".into(),
            Some("1".into()),
            Some("1".into()),
            Some("Pilot".into()),
            Some("Pilot".into()),
            None,
            Some(1_200),
            false,
            false,
        )
        .await
        .expect("create episode");

    let found = app
        .get_episode(&user, &episode.id)
        .await
        .expect("get episode")
        .expect("found episode");

    assert_eq!(found.id, episode.id);
    assert_eq!(found.episode_number, episode.episode_number);
}

#[tokio::test]
async fn delete_collection_removes_collection_entry() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Collection Delete".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,

                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");

    app.delete_collection(&user, &collection.id)
        .await
        .expect("delete collection");

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    assert!(collections.is_empty());
}

#[tokio::test]
async fn delete_episode_removes_episode_entry() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Episode Delete".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,

                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");

    let episode = app
        .create_episode(
            &user,
            title.id.clone(),
            Some(collection.id.clone()),
            "standard".into(),
            Some("1".into()),
            Some("1".into()),
            Some("Pilot".into()),
            Some("Pilot".into()),
            None,
            Some(1_200),
            false,
            false,
        )
        .await
        .expect("create episode");

    app.delete_episode(&user, &episode.id)
        .await
        .expect("delete episode");

    let episodes = app
        .list_episodes(&user, &collection.id)
        .await
        .expect("list episodes");
    assert!(episodes.is_empty(), "expected episode to be deleted");
}

#[tokio::test]
async fn update_collection_changes_fields() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Update Collection".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,

                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            Some("s1".into()),
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");

    let updated = app
        .update_collection(
            &user,
            collection.id.clone(),
            Some("arc".into()),
            None,
            Some("Arc One".into()),
            Some("arc-one".into()),
            None,
            Some("13".into()),
            None,
        )
        .await
        .expect("update collection");

    assert_eq!(updated.collection_type, CollectionType::Arc);
    assert_eq!(updated.label, Some("Arc One".into()));
    assert_eq!(updated.ordered_path, Some("arc-one".into()));
    assert_eq!(updated.last_episode_number, Some("13".into()));
    assert_eq!(updated.collection_index, "1");
}

#[tokio::test]
async fn update_episode_changes_fields() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Update Episode".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,

                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");

    let episode = app
        .create_episode(
            &user,
            title.id.clone(),
            Some(collection.id.clone()),
            "standard".into(),
            Some("1".into()),
            Some("1".into()),
            Some("Pilot".into()),
            Some("Pilot".into()),
            None,
            Some(1_200),
            false,
            false,
        )
        .await
        .expect("create episode");

    let updated = app
        .update_episode(
            &user,
            episode.id.clone(),
            Some("special".into()),
            Some("E01".into()),
            None,
            None,
            Some("Pilot Updated".into()),
            Some("2026-01-01".into()),
            Some(1_800),
            Some(true),
            None,
            None,
            Some(collection.id.clone()),
            Some("Updated overview".into()),
        )
        .await
        .expect("update episode");

    assert_eq!(updated.episode_type, scryer_domain::EpisodeType::Special);
    assert_eq!(updated.episode_number, Some("E01".into()));
    assert_eq!(updated.title, Some("Pilot Updated".into()));
    assert_eq!(updated.air_date, Some("2026-01-01".into()));
    assert_eq!(updated.overview, Some("Updated overview".into()));
    assert_eq!(updated.duration_seconds, Some(1_800));
    assert!(updated.has_multi_audio);
    assert!(!updated.has_subtitle);
}

async fn advanced_title(
    app: &AppUseCase,
    user: &User,
    name: &str,
    facet: MediaFacet,
    selection: scryer_domain::MonitorSelection,
) -> Title {
    let library_id = scryer_domain::default_library_id_for_facet(&facet);
    app.add_title_with_options_patch_outcome_in_library(
        user,
        NewTitle {
            name: name.into(),
            facet,
            monitored: true,
            options: scryer_domain::TitleOptions::from_tag_bag(&[
                "scryer:monitor-type:advanced".to_string()
            ]),
            external_ids: vec![],
            min_availability: None,
            ..Default::default()
        },
        library_id,
        TitleOptionsPatch {
            monitor_selection: Some(Some(selection)),
            ..TitleOptionsPatch::default()
        },
    )
    .await
    .expect("create advanced title")
    .title
}

#[tokio::test]
async fn advanced_monitoring_only_monitors_selected_seasons_and_their_episodes() {
    let (app, user) = bootstrap();
    let title = advanced_title(
        &app,
        &user,
        "Advanced Show",
        MediaFacet::Series,
        scryer_domain::MonitorSelection {
            seasons: vec![2],
            series_movies: vec![],
        },
    )
    .await;

    let seasons = vec![
        SeasonMetadata {
            tvdb_id: 101,
            tmdb_id: None,
            number: 1,
            label: "Season 1".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
        SeasonMetadata {
            tvdb_id: 102,
            tmdb_id: None,
            number: 2,
            label: "Season 2".into(),
            episode_type: "official".into(),
            poster_url: None,
        },
    ];
    let episodes = vec![
        EpisodeMetadata {
            tvdb_id: 10101,
            tmdb_id: None,
            episode_number: 1,
            name: "S1E1".into(),
            // Already aired: proves advanced ignores air-date policy entirely.
            aired: "2001-01-01".into(),
            runtime_minutes: 22,
            is_filler: false,
            is_recap: false,
            overview: String::new(),
            absolute_number: "1".into(),
            contiguous_absolute_number: None,
            season_number: 1,
            image_url: String::new(),
        },
        EpisodeMetadata {
            tvdb_id: 10201,
            tmdb_id: None,
            episode_number: 1,
            name: "S2E1".into(),
            aired: "2002-01-01".into(),
            runtime_minutes: 22,
            is_filler: false,
            is_recap: false,
            overview: String::new(),
            absolute_number: "2".into(),
            contiguous_absolute_number: None,
            season_number: 2,
            image_url: String::new(),
        },
    ];

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;

    let collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    let season_one = collections
        .iter()
        .find(|collection| collection.collection_index == "1")
        .expect("season 1 collection");
    let season_two = collections
        .iter()
        .find(|collection| collection.collection_index == "2")
        .expect("season 2 collection");
    assert!(!season_one.monitored, "unselected season stays unmonitored");
    assert!(season_two.monitored, "selected season is monitored");

    let season_one_episodes = app
        .list_episodes(&user, &season_one.id)
        .await
        .expect("list season 1 episodes");
    let season_two_episodes = app
        .list_episodes(&user, &season_two.id)
        .await
        .expect("list season 2 episodes");
    assert!(season_one_episodes.iter().all(|episode| !episode.monitored));
    assert!(
        !season_two_episodes.is_empty()
            && season_two_episodes.iter().all(|episode| episode.monitored)
    );
}

#[tokio::test]
async fn advanced_monitoring_monitors_only_the_selected_series_movies() {
    let (app, user) = bootstrap();
    let title = advanced_title(
        &app,
        &user,
        "Advanced Anime",
        MediaFacet::Anime,
        scryer_domain::MonitorSelection {
            seasons: vec![1],
            series_movies: vec![scryer_domain::MonitorSelectionMovie {
                name: "Iron Rail".into(),
                external_ids: vec![ExternalId::new("tvdb", "131963")],
            }],
        },
    )
    .await;

    let seasons = vec![SeasonMetadata {
        tvdb_id: 201,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let episodes = vec![EpisodeMetadata {
        tvdb_id: 20101,
        tmdb_id: None,
        episode_number: 1,
        name: "S1E1".into(),
        aired: "2013-04-07".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: "1".into(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: String::new(),
    }];
    let anime_movies = vec![
        AnimeMovie {
            movie_tvdb_id: Some(131963),
            movie_tmdb_id: Some(438759),
            movie_imdb_id: Some("tt11032374".into()),
            movie_mal_id: Some(40456),
            movie_anidb_id: None,
            name: "Iron Rail".into(),
            slug: "iron-rail".into(),
            year: Some(2020),
            content_status: "released".into(),
            overview: "Canon bridge movie".into(),
            poster_url: "poster-ds".into(),
            language: "eng".into(),
            runtime_minutes: 117,
            sort_title: "Iron Rail".into(),
            imdb_id: "tt11032374".into(),
            studio: "ufotable".into(),
            digital_release_date: Some("2020-10-16".into()),
            association_confidence: "high".into(),
            continuity_status: "canon".into(),
            movie_form: "movie".into(),
            placement: "ordered".into(),
            confidence: "high".into(),
            signal_summary: "canon".into(),
        },
        AnimeMovie {
            movie_tvdb_id: Some(222222),
            movie_tmdb_id: Some(222222),
            movie_imdb_id: Some("tt2222222".into()),
            movie_mal_id: Some(2222),
            movie_anidb_id: None,
            name: "Unselected Canon Movie".into(),
            slug: "unselected".into(),
            year: Some(2021),
            content_status: "released".into(),
            overview: "Also canon, but not picked".into(),
            poster_url: "poster-unselected".into(),
            language: "eng".into(),
            runtime_minutes: 100,
            sort_title: "Unselected Canon Movie".into(),
            imdb_id: "tt2222222".into(),
            studio: "ufotable".into(),
            digital_release_date: Some("2021-10-16".into()),
            association_confidence: "high".into(),
            continuity_status: "canon".into(),
            movie_form: "movie".into(),
            placement: "ordered".into(),
            confidence: "high".into(),
            signal_summary: "canon".into(),
        },
    ];

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &anime_movies)
        .await;

    let links = app
        .list_series_movie_links(&user, &title.id)
        .await
        .expect("list series movie links");
    assert_eq!(links.len(), 2);
    let selected = links
        .iter()
        .find(|link| link.movie.title == "Iron Rail")
        .expect("selected movie link");
    let unselected = links
        .iter()
        .find(|link| link.movie.title == "Unselected Canon Movie")
        .expect("unselected movie link");
    assert!(selected.monitored, "selected canon movie is monitored");
    assert!(
        !unselected.monitored,
        "canon movies outside the selection stay unmonitored"
    );
}

/// Each regular season's flag and monitored episode numbers after a show
/// with three episodes in seasons 1 and 2 is created under `monitor_type`.
async fn pilot_monitoring_after_add(monitor_type: &str) -> Vec<(String, bool, Vec<String>)> {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic Pilot Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                options: scryer_domain::TitleOptions::from_tag_bag(&[format!(
                    "scryer:monitor-type:{monitor_type}"
                )]),
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let seasons = (1..=2)
        .map(|number| SeasonMetadata {
            tvdb_id: 880_400 + i64::from(number),
            tmdb_id: None,
            number,
            label: format!("Season {number}"),
            episode_type: "official".into(),
            poster_url: None,
        })
        .collect::<Vec<_>>();
    let episodes = (1..=2)
        .flat_map(|season| (1..=3).map(move |number| (season, number)))
        .map(|(season, number)| EpisodeMetadata {
            tvdb_id: 880_500 + i64::from(season * 10 + number),
            tmdb_id: None,
            episode_number: number,
            name: format!("Episode {season}x{number}"),
            aired: "2020-01-01".into(),
            runtime_minutes: 24,
            is_filler: false,
            is_recap: false,
            overview: String::new(),
            absolute_number: String::new(),
            contiguous_absolute_number: None,
            season_number: season,
            image_url: String::new(),
        })
        .collect::<Vec<_>>();
    app.create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    let mut collections = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections");
    collections.retain(|collection| collection.collection_type == CollectionType::Season);
    collections.sort_by(|a, b| a.collection_index.cmp(&b.collection_index));
    let mut seen = Vec::new();
    for collection in collections {
        let monitored = app
            .list_episodes(&user, &collection.id)
            .await
            .expect("list episodes")
            .into_iter()
            .filter(|episode| episode.monitored)
            .filter_map(|episode| episode.episode_number)
            .collect::<Vec<_>>();
        seen.push((collection.collection_index, collection.monitored, monitored));
    }
    seen
}

/// A pilot-type show with three episodes in each of seasons 1 to 3, refreshed
/// once `open` lists the (season, episode) pairs monitored by hand, with a
/// fourth episode added to every season (filler when `new_filler`). Returns
/// whether each season's new episode came in monitored.
async fn pilot_refresh_adds_an_episode(
    monitor_type: &str,
    facet: MediaFacet,
    open: &[(i32, i32)],
    new_filler: bool,
) -> Vec<(i32, bool)> {
    let (app, user) = bootstrap();
    let mut options = scryer_domain::TitleOptions {
        monitor_type: scryer_domain::MonitorType::from_code(monitor_type),
        ..Default::default()
    };
    if facet == MediaFacet::Anime {
        options.filler_policy = Some(scryer_domain::FillerPolicy::SkipFiller);
    }
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic Pilot Refresh Show".into(),
                facet,
                monitored: true,
                options,
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let seasons = (1..=3)
        .map(|number| SeasonMetadata {
            tvdb_id: 881_400 + i64::from(number),
            tmdb_id: None,
            number,
            label: format!("Season {number}"),
            episode_type: "official".into(),
            poster_url: None,
        })
        .collect::<Vec<_>>();
    let episode = |season: i32, number: i32| EpisodeMetadata {
        tvdb_id: 881_500 + i64::from(season * 10 + number),
        tmdb_id: None,
        episode_number: number,
        name: format!("Episode {season}x{number}"),
        aired: "2020-01-01".into(),
        runtime_minutes: 24,
        is_filler: number == 4 && new_filler,
        is_recap: false,
        overview: String::new(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number: season,
        image_url: String::new(),
    };
    let first = (1..=3)
        .flat_map(|season| (1..=3).map(move |number| (season, number)))
        .map(|(season, number)| episode(season, number))
        .collect::<Vec<_>>();
    app.create_series_seasons_and_episodes(&title, &seasons, &first, &[], &[])
        .await;
    let stored = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes");
    for (season, number) in open {
        let id = stored
            .iter()
            .find(|row| {
                row.season_number.as_deref() == Some(&season.to_string())
                    && row.episode_number.as_deref() == Some(&number.to_string())
            })
            .map(|row| row.id.clone())
            .expect("opened episode");
        app.services
            .catalog
            .shows
            .update_episode(
                &id,
                crate::contracts::EpisodeUpdate {
                    monitored: Some(true),
                    ..Default::default()
                },
            )
            .await
            .expect("open season");
    }
    let refreshed = (1..=3)
        .flat_map(|season| (1..=4).map(move |number| (season, number)))
        .map(|(season, number)| episode(season, number))
        .collect::<Vec<_>>();
    app.create_series_seasons_and_episodes(&title, &seasons, &refreshed, &[], &[])
        .await;
    let stored = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes");
    (1..=3)
        .map(|season| {
            let added = stored
                .iter()
                .find(|row| {
                    row.season_number.as_deref() == Some(&season.to_string())
                        && row.episode_number.as_deref() == Some("4")
                })
                .expect("added episode");
            (season, added.monitored)
        })
        .collect()
}

/// Under Pilot, a refresh adds an episode to an untouched season 1
/// unmonitored, so the season stays at its pilot.
#[tokio::test]
async fn a_pilot_refresh_leaves_a_new_episode_of_an_untouched_season_unmonitored() {
    let added = pilot_refresh_adds_an_episode("pilot", MediaFacet::Series, &[], false).await;
    assert_eq!(added[0], (1, false));
}

/// Under Pilot, a season 1 already monitored in full follows the show: the
/// episode a refresh adds is monitored.
#[tokio::test]
async fn a_pilot_refresh_monitors_a_new_episode_of_an_opened_season() {
    let added =
        pilot_refresh_adds_an_episode("pilot", MediaFacet::Series, &[(1, 2), (1, 3)], false).await;
    assert_eq!(added[0], (1, true));
}

/// Under every-season pilots, only the opened season follows the show.
#[tokio::test]
async fn an_all_season_pilots_refresh_follows_only_opened_seasons() {
    let added =
        pilot_refresh_adds_an_episode("allseasonpilots", MediaFacet::Series, &[(2, 2)], false)
            .await;
    assert_eq!(added, vec![(1, false), (2, true), (3, false)]);
}

/// A new filler episode of an opened season stays unmonitored under
/// skip-filler.
#[tokio::test]
async fn a_new_filler_episode_of_an_opened_pilot_season_stays_unmonitored() {
    let added =
        pilot_refresh_adds_an_episode("allseasonpilots", MediaFacet::Anime, &[(2, 2)], true).await;
    assert_eq!(added[1], (2, false));
}

/// Pilot monitors season 1's first episode only. Season 1 reads monitored,
/// as a season with one hand-monitored episode does.
#[tokio::test]
async fn a_pilot_show_monitors_only_the_first_episode_of_season_one() {
    assert_eq!(
        pilot_monitoring_after_add("pilot").await,
        vec![
            ("1".to_string(), true, vec!["1".to_string()]),
            ("2".to_string(), false, vec![]),
        ]
    );
}

/// Every-season pilots monitor each season with its first episode only.
#[tokio::test]
async fn an_all_season_pilots_show_monitors_the_first_episode_of_every_season() {
    assert_eq!(
        pilot_monitoring_after_add("allseasonpilots").await,
        vec![
            ("1".to_string(), true, vec!["1".to_string()]),
            ("2".to_string(), true, vec!["1".to_string()]),
        ]
    );
}

/// First season monitors every episode of season 1 and leaves later seasons
/// unmonitored.
#[tokio::test]
async fn a_first_season_show_monitors_every_episode_of_season_one_only() {
    assert_eq!(
        pilot_monitoring_after_add("firstseason").await,
        vec![
            (
                "1".to_string(),
                true,
                vec!["1".to_string(), "2".to_string(), "3".to_string()]
            ),
            ("2".to_string(), false, vec![]),
        ]
    );
}

/// Under first season, a refresh monitors a new season 1 episode and leaves
/// new episodes of unopened later seasons unmonitored.
#[tokio::test]
async fn a_first_season_refresh_follows_season_one_only() {
    let added = pilot_refresh_adds_an_episode("firstseason", MediaFacet::Series, &[], false).await;
    assert_eq!(added, vec![(1, true), (2, false), (3, false)]);
}

/// Under first season, a later season opened in full (as a rolling lifecycle
/// rule does) follows the show: the episode a refresh adds is monitored.
#[tokio::test]
async fn a_first_season_refresh_monitors_a_new_episode_of_an_opened_season() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic First Season Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                options: scryer_domain::TitleOptions::from_tag_bag(&[
                    "scryer:monitor-type:firstseason".to_string(),
                ]),
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let seasons = (1..=3)
        .map(|number| SeasonMetadata {
            tvdb_id: 882_400 + i64::from(number),
            tmdb_id: None,
            number,
            label: format!("Season {number}"),
            episode_type: "official".into(),
            poster_url: None,
        })
        .collect::<Vec<_>>();
    let episodes = |count: i32| {
        (1..=3)
            .flat_map(move |season| (1..=count).map(move |number| (season, number)))
            .map(|(season, number)| EpisodeMetadata {
                tvdb_id: 882_500 + i64::from(season * 10 + number),
                tmdb_id: None,
                episode_number: number,
                name: format!("Episode {season}x{number}"),
                aired: "2020-01-01".into(),
                runtime_minutes: 24,
                is_filler: false,
                is_recap: false,
                overview: String::new(),
                absolute_number: String::new(),
                contiguous_absolute_number: None,
                season_number: season,
                image_url: String::new(),
            })
            .collect::<Vec<_>>()
    };
    app.create_series_seasons_and_episodes(&title, &seasons, &episodes(3), &[], &[])
        .await;

    let season_two = app
        .list_collections(&user, &title.id)
        .await
        .expect("list collections")
        .into_iter()
        .find(|collection| {
            collection.collection_type == CollectionType::Season
                && collection.collection_index == "2"
        })
        .expect("season 2");
    let shows = &app.services.catalog.shows;
    shows
        .set_collections_monitored(std::slice::from_ref(&season_two.id), true)
        .await
        .expect("monitor season 2");
    for episode in shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes")
        .into_iter()
        .filter(|row| row.season_number.as_deref() == Some("2"))
    {
        shows
            .update_episode(
                &episode.id,
                crate::contracts::EpisodeUpdate {
                    monitored: Some(true),
                    ..Default::default()
                },
            )
            .await
            .expect("monitor season 2 episode");
    }

    app.create_series_seasons_and_episodes(&title, &seasons, &episodes(4), &[], &[])
        .await;
    let stored = shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes");
    let added = (1..=3)
        .map(|season| {
            let row = stored
                .iter()
                .find(|row| {
                    row.season_number.as_deref() == Some(&season.to_string())
                        && row.episode_number.as_deref() == Some("4")
                })
                .expect("added episode");
            (season, row.monitored)
        })
        .collect::<Vec<_>>();
    assert_eq!(added, vec![(1, true), (2, true), (3, false)]);
}
