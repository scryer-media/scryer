//! Series hydration through SMG's title surface (`titles` by SMG title id).
//! SMG always serves the title surface, so a series it cannot answer is a
//! clear hydration failure.

use super::*;

fn season(number: i32, tvdb_id: i64, tmdb_id: Option<i64>) -> SeasonMetadata {
    SeasonMetadata {
        tvdb_id,
        tmdb_id,
        number,
        label: format!("Season {number}"),
        episode_type: "default".to_string(),
        poster_url: None,
    }
}

fn episode(
    season_number: i32,
    episode_number: i32,
    tvdb_id: i64,
    tmdb_id: Option<i64>,
) -> EpisodeMetadata {
    EpisodeMetadata {
        tvdb_id,
        tmdb_id,
        episode_number,
        name: format!("Episode {season_number}x{episode_number}"),
        aired: "2026-01-01".to_string(),
        runtime_minutes: 30,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number,
        image_url: String::new(),
    }
}

/// A series TMDB owns: SMG serves it with `tvdb_id: null`.
fn tmdb_primary_series(smg_id: i64, tmdb_id: i64, name: &str) -> SeriesMetadata {
    SeriesMetadata {
        smg_id: Some(smg_id),
        primary_source: "tmdb".to_string(),
        tvdb_id: 0,
        tmdb_id: Some(tmdb_id),
        name: name.to_string(),
        sort_name: name.to_string(),
        slug: name.to_ascii_lowercase().replace(' ', "-"),
        year: Some(2026),
        content_status: "continuing".to_string(),
        first_aired: "2026-01-01".to_string(),
        seasons: vec![season(1, 0, Some(tmdb_id * 10 + 1))],
        episodes: vec![
            episode(1, 1, 0, Some(tmdb_id * 100 + 1)),
            episode(1, 2, 0, Some(tmdb_id * 100 + 2)),
        ],
        ..Default::default()
    }
}

/// A series only the anime catalogues know: SMG serves it with no TVDB or TMDB
/// id on the series, its seasons or its episodes.
fn anime_primary_series(smg_id: i64, anidb_id: i64, name: &str) -> SeriesMetadata {
    SeriesMetadata {
        smg_id: Some(smg_id),
        primary_source: "anime".to_string(),
        name: name.to_string(),
        sort_name: name.to_string(),
        slug: name.to_ascii_lowercase().replace(' ', "-"),
        year: Some(2026),
        content_status: "continuing".to_string(),
        first_aired: "2026-01-01".to_string(),
        overview: "Only the anime catalogues know this one.".to_string(),
        external_ids: vec![ExternalId::with_kind(
            "anidb",
            "anime",
            anidb_id.to_string(),
        )],
        seasons: vec![season(0, 0, None), season(1, 0, None)],
        episodes: vec![
            episode(0, 1, 0, None),
            episode(1, 1, 0, None),
            episode(1, 2, 0, None),
        ],
        ..Default::default()
    }
}

/// A TVDB-backed series, as either surface serves it.
pub(super) fn tvdb_series(tvdb_id: i64, smg_id: Option<i64>, name: &str) -> SeriesMetadata {
    SeriesMetadata {
        smg_id,
        primary_source: "tvdb".to_string(),
        tvdb_id,
        name: name.to_string(),
        sort_name: name.to_string(),
        slug: name.to_ascii_lowercase().replace(' ', "-"),
        year: Some(2026),
        content_status: "continuing".to_string(),
        first_aired: "2026-01-01".to_string(),
        seasons: vec![season(1, tvdb_id * 10 + 1, None)],
        episodes: vec![
            episode(1, 1, tvdb_id * 100 + 1, None),
            episode(1, 2, tvdb_id * 100 + 2, None),
        ],
        ..Default::default()
    }
}

#[derive(Default)]
pub(super) struct SeriesTitleGateway {
    /// Answer `get_series_titles` with a gateway error.
    failing: bool,
    /// Series the title surface serves.
    titles: Vec<SeriesMetadata>,
    redirects: Vec<(i64, i64)>,
    title_calls: Mutex<Vec<(Vec<SeriesTitleRef>, bool, bool)>>,
    /// When set, no ref resolves and this is the reason SMG gives.
    unresolved: std::sync::Mutex<Option<TitleResolutionReason>>,
    /// Series TVDB ids asked of the TVDB-keyed `metadataBulk` document.
    /// Series hydration never uses it, so every test expects this to stay empty.
    metadata_bulk_calls: Mutex<Vec<i64>>,
    /// When set, every served series carries this community bridge instead of
    /// its own, so a test can change what SMG numbers between hydrations.
    served_bridge: std::sync::Mutex<Option<scryer_domain::AnimeNumberingBridge>>,
}

impl SeriesTitleGateway {
    pub(super) fn serving(titles: Vec<SeriesMetadata>) -> Self {
        Self {
            titles,
            ..Default::default()
        }
    }

    pub(super) fn failing() -> Self {
        Self {
            failing: true,
            ..Default::default()
        }
    }
}

#[async_trait]
impl MetadataGateway for SeriesTitleGateway {
    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Err(AppError::Repository(
            "not used by series hydration tests".into(),
        ))
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        Err(AppError::Repository(
            "not used by series hydration tests".into(),
        ))
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Err(AppError::Repository(
            "not used by series hydration tests".into(),
        ))
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Err(AppError::Repository(
            "not used by series hydration tests".into(),
        ))
    }

    async fn get_movie(&self, tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        Err(AppError::NotFound(format!("movie {tvdb_id}")))
    }

    async fn get_metadata_bulk(
        &self,
        _movie_tvdb_ids: &[i64],
        series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        self.metadata_bulk_calls
            .lock()
            .await
            .extend(series_tvdb_ids.iter().copied());
        Ok(BulkMetadataResult::default())
    }

    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        _language: &str,
        include_episodes: bool,
        include_episode_orders: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        self.title_calls.lock().await.push((
            refs.to_vec(),
            include_episodes,
            include_episode_orders,
        ));
        if self.failing {
            return Err(AppError::Repository("fixture title surface failure".into()));
        }
        let mut result = SeriesTitleBulkResult {
            redirects: self.redirects.clone(),
            ..Default::default()
        };
        let unresolved = *self.unresolved.lock().expect("unresolved reason lock");
        for (ref_index, series_ref) in refs.iter().enumerate() {
            if let Some(reason) = unresolved {
                result.missing_ref_indexes.push(ref_index);
                result.unresolved_reasons.insert(ref_index, reason);
                continue;
            }
            let target_smg_id = series_ref.smg_id.map(|smg_id| {
                self.redirects
                    .iter()
                    .find(|(from, _)| *from == smg_id)
                    .map_or(smg_id, |(_, to)| *to)
            });
            let series = self.titles.iter().find(|series| {
                target_smg_id.is_some_and(|smg_id| series.smg_id == Some(smg_id))
                    || series_ref
                        .tvdb_id
                        .is_some_and(|tvdb_id| series.tvdb_id == tvdb_id)
                    || series_ref
                        .tmdb_id
                        .is_some_and(|tmdb_id| series.tmdb_id == Some(tmdb_id))
                    || series_ref.anidb_id.is_some_and(|anidb_id| {
                        series.external_ids.iter().any(|external_id| {
                            external_id.source == "anidb"
                                && external_id.value == anidb_id.to_string()
                        })
                    })
            });
            match series {
                Some(series) => {
                    let mut series = series.clone();
                    if let Some(bridge) = self
                        .served_bridge
                        .lock()
                        .expect("served bridge lock")
                        .clone()
                    {
                        series.anime_numbering_bridge = Some(bridge);
                    }
                    result.by_ref_index.insert(ref_index, series);
                }
                None => result.missing_ref_indexes.push(ref_index),
            }
        }
        Ok(result)
    }
}

fn series_title(name: &str, external_ids: Vec<ExternalId>) -> NewTitle {
    NewTitle {
        name: name.to_string(),
        facet: MediaFacet::Series,
        monitored: true,
        tags: vec![],
        external_ids,
        min_availability: None,
        ..Default::default()
    }
}

fn target(title: &Title) -> crate::catalog_workflow::HydrationTarget {
    crate::catalog_workflow::HydrationTarget {
        title: title.clone(),
        requested_tvdb_id: None,
        requested_movie_ref: None,
        sync_wanted_after_completion: false,
        source: crate::catalog_workflow::HydrationSource::Interactive,
    }
}

fn external_id_values(title: &Title, source: &str) -> Vec<String> {
    title
        .external_ids
        .iter()
        .filter(|external_id| external_id.source == source)
        .map(|external_id| external_id.value.clone())
        .collect()
}

/// `(season, episode, tvdb_id, tmdb_id)` for every stored episode, sorted.
async fn stored_episodes(
    app: &AppUseCase,
    user: &User,
    title_id: &str,
) -> Vec<(String, String, Option<String>, Option<String>)> {
    let mut episodes = Vec::new();
    for collection in app
        .list_collections(user, title_id)
        .await
        .expect("collections should load")
    {
        for episode in app
            .list_episodes(user, &collection.id)
            .await
            .expect("episodes should load")
        {
            episodes.push((
                episode.season_number.unwrap_or_default(),
                episode.episode_number.unwrap_or_default(),
                episode.tvdb_id,
                episode.tmdb_id,
            ));
        }
    }
    episodes.sort();
    episodes
}

#[tokio::test]
async fn a_tmdb_primary_series_hydrates_by_its_smg_title_id() {
    let smg_id = 3_100_001;
    let tmdb_id = 71_001;
    let gateway = Arc::new(SeriesTitleGateway {
        titles: vec![tmdb_primary_series(smg_id, tmdb_id, "TMDB Only Show")],
        ..Default::default()
    });
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let created = app
        .add_title_with_outcome(
            &user,
            series_title(
                "TMDB Only Show",
                vec![ExternalId::with_kind("smg", "title", smg_id.to_string())],
            ),
        )
        .await
        .expect("title should be created")
        .title;

    let hydrated = app
        .hydrate_title_single_apq_with_language(target(&created), "eng")
        .await
        .expect("a TMDB-primary series should hydrate by SMG title id");

    assert!(hydrated.metadata_fetched_at.is_some());
    assert_eq!(hydrated.name, "TMDB Only Show");
    assert_eq!(
        external_id_values(&hydrated, "smg"),
        vec![smg_id.to_string()]
    );
    assert_eq!(
        external_id_values(&hydrated, "tmdb"),
        vec![tmdb_id.to_string()]
    );
    assert!(external_id_values(&hydrated, "tvdb").is_empty());
    assert_eq!(
        stored_episodes(&app, &user, &hydrated.id).await,
        vec![
            (
                "1".to_string(),
                "1".to_string(),
                None,
                Some((tmdb_id * 100 + 1).to_string())
            ),
            (
                "1".to_string(),
                "2".to_string(),
                None,
                Some((tmdb_id * 100 + 2).to_string())
            ),
        ]
    );
    let title_calls = gateway.title_calls.lock().await;
    assert_eq!(title_calls.len(), 1);
    assert_eq!(title_calls[0].0[0].smg_id, Some(smg_id));
    assert!(
        title_calls[0].1 && title_calls[0].2,
        "single hydration asks for episodes and orders"
    );
    assert!(gateway.metadata_bulk_calls.lock().await.is_empty());
}

fn anime_title(name: &str, anidb_id: i64) -> NewTitle {
    NewTitle {
        facet: MediaFacet::Anime,
        ..series_title(
            name,
            vec![ExternalId::with_kind(
                "anidb",
                "anime",
                anidb_id.to_string(),
            )],
        )
    }
}

#[tokio::test]
async fn an_anime_primary_series_hydrates_and_refreshes_by_its_anidb_id() {
    let smg_id = 3_110_001;
    let anidb_id = 91_001;
    let gateway = Arc::new(SeriesTitleGateway {
        titles: vec![anime_primary_series(smg_id, anidb_id, "Lanternfold")],
        ..Default::default()
    });
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let created = app
        .add_title_with_outcome(&user, anime_title("Lanternfold", anidb_id))
        .await
        .expect("title should be created")
        .title;

    let hydrated = app
        .hydrate_title_single_apq_with_language(target(&created), "eng")
        .await
        .expect("an anime-only series should hydrate by its AniDB id");
    let expected = vec![
        ("0".to_string(), "1".to_string(), None, None),
        ("1".to_string(), "1".to_string(), None, None),
        ("1".to_string(), "2".to_string(), None, None),
    ];
    assert!(hydrated.metadata_fetched_at.is_some());
    assert_eq!(
        external_id_values(&hydrated, "smg"),
        vec![smg_id.to_string()]
    );
    assert!(external_id_values(&hydrated, "tvdb").is_empty());
    assert!(external_id_values(&hydrated, "tmdb").is_empty());
    assert_eq!(stored_episodes(&app, &user, &hydrated.id).await, expected);

    let refreshed = app
        .hydrate_title_single_apq_with_language(target(&hydrated), "eng")
        .await
        .expect("a refresh should find the same series");
    assert_eq!(
        stored_episodes(&app, &user, &refreshed.id).await,
        expected,
        "episodes without provider ids are matched by season and number"
    );
    let title_calls = gateway.title_calls.lock().await;
    assert_eq!(title_calls[0].0[0].anidb_id, Some(anidb_id));
    assert_eq!(title_calls[1].0[0].smg_id, Some(smg_id));
}

#[tokio::test]
async fn a_series_the_gateway_is_filling_waits_instead_of_failing() {
    use crate::error_reasons::catalog::AnimeSeriesReason;

    let anidb_id = 91_002;
    let gateway = Arc::new(SeriesTitleGateway {
        titles: vec![anime_primary_series(3_110_002, anidb_id, "Tidewarden")],
        ..Default::default()
    });
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let created = app
        .add_title_with_outcome(&user, anime_title("Tidewarden", anidb_id))
        .await
        .expect("title should be created")
        .title;

    for (answer, expected) in [
        (
            TitleResolutionReason::AnimePending,
            Some(AnimeSeriesReason::Pending),
        ),
        (
            TitleResolutionReason::TemporarilyUnavailable,
            Some(AnimeSeriesReason::Pending),
        ),
        (
            TitleResolutionReason::AniDbRecordUnavailable,
            Some(AnimeSeriesReason::AniDbRecordUnavailable),
        ),
        (
            TitleResolutionReason::AniDbUnknown,
            Some(AnimeSeriesReason::AniDbIdUnknown),
        ),
        (TitleResolutionReason::NotFound, None),
    ] {
        *gateway.unresolved.lock().expect("unresolved reason lock") = Some(answer);
        let error = app
            .hydrate_title_single_apq_with_language(target(&created), "eng")
            .await
            .expect_err("SMG has no metadata to give");
        assert_eq!(AnimeSeriesReason::of(&error), expected, "{answer:?}");

        let outcome = app
            .hydrate_titles_bulk(vec![target(&created)])
            .await
            .expect("the batch should run");
        assert!(outcome.hydrated_titles.is_empty());
        let failure = &outcome.failed_titles[&created.id];
        assert_eq!(failure.anime_series, expected, "{answer:?}");
        assert_eq!(
            failure.waiting(),
            expected.filter(|reason| reason.is_waiting()),
            "{answer:?}"
        );
    }

    *gateway.unresolved.lock().expect("unresolved reason lock") = None;
    let outcome = app
        .hydrate_titles_bulk(vec![target(&created)])
        .await
        .expect("the batch should run");
    assert!(outcome.hydrated_titles.contains_key(&created.id));
}

#[test]
fn a_series_ref_reads_anime_ids_only_when_no_show_id_names_the_series() {
    let ids = |external_ids: &[(&str, &str, &str)]| {
        SeriesTitleRef::from_external_ids(
            &external_ids
                .iter()
                .map(|(source, kind, value)| ExternalId::with_kind(*source, *kind, *value))
                .collect::<Vec<_>>(),
        )
    };

    let anime_only = ids(&[("anidb", "anime", "91003"), ("mal", "series", "92003")]);
    assert_eq!(anime_only.anidb_id, Some(91_003));
    assert_eq!(anime_only.mal_id, Some(92_003));
    assert!(anime_only.has_identity());
    assert!(anime_only.is_anime_creatable());

    let anilist_only = ids(&[("anilist", "anime", "93003")]);
    assert!(anilist_only.has_identity());
    assert!(!anilist_only.is_anime_creatable());

    let tvdb_backed = ids(&[("anidb", "anime", "91003"), ("tvdb", "series", "81003")]);
    assert_eq!(tvdb_backed.tvdb_id, Some(81_003));
    assert_eq!(tvdb_backed.anidb_id, None);
    assert!(!tvdb_backed.is_anime_creatable());

    let unusable = ids(&[("anidb", "movie", "91003"), ("mal", "anime", "0")]);
    assert!(!unusable.has_identity());
}

#[tokio::test]
async fn a_tvdb_series_hydrates_identically_by_tvdb_ref_or_smg_id() {
    let tvdb_id = 81_001;
    let smg_id = 3_200_001;

    let mut outcomes = Vec::new();
    for external_ids in [
        // Not yet linked to SMG: resolved by its TVDB ref on the title surface.
        vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
        // Already linked: addressed by SMG title id.
        vec![
            ExternalId::new("tvdb".to_string(), tvdb_id.to_string()),
            ExternalId::with_kind("smg", "title", smg_id.to_string()),
        ],
    ] {
        let gateway = Arc::new(SeriesTitleGateway {
            titles: vec![tvdb_series(tvdb_id, Some(smg_id), "TVDB Show")],
            ..Default::default()
        });
        let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
        let created = app
            .add_title_with_outcome(&user, series_title("TVDB Show", external_ids))
            .await
            .expect("title should be created")
            .title;
        let hydrated = app
            .hydrate_title_single_apq_with_language(target(&created), "eng")
            .await
            .expect("a TVDB series should hydrate through the title surface");
        let title_calls = gateway.title_calls.lock().await;
        assert_eq!(title_calls.len(), 1);
        assert_eq!(title_calls[0].0[0].tvdb_id, Some(tvdb_id));
        assert!(gateway.metadata_bulk_calls.lock().await.is_empty());
        outcomes.push((
            hydrated.name.clone(),
            external_id_values(&hydrated, "tvdb"),
            external_id_values(&hydrated, "tmdb"),
            external_id_values(&hydrated, "smg"),
            stored_episodes(&app, &user, &hydrated.id).await,
        ));
    }

    assert_eq!(outcomes[0], outcomes[1]);
    let outcome = &outcomes[0];
    assert_eq!(outcome.0, "TVDB Show");
    assert_eq!(outcome.1, vec![tvdb_id.to_string()]);
    assert_eq!(outcome.3, vec![smg_id.to_string()]);
    assert_eq!(
        outcome.4,
        vec![
            (
                "1".to_string(),
                "1".to_string(),
                Some((tvdb_id * 100 + 1).to_string()),
                None
            ),
            (
                "1".to_string(),
                "2".to_string(),
                Some((tvdb_id * 100 + 2).to_string()),
                None
            ),
        ]
    );
}

#[tokio::test]
async fn a_tvdb_series_the_title_surface_cannot_resolve_fails_clearly() {
    let tvdb_id = 81_002;
    let gateway = Arc::new(SeriesTitleGateway::default());
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let created = app
        .add_title_with_outcome(
            &user,
            series_title(
                "Unseeded Show",
                vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
            ),
        )
        .await
        .expect("title should be created")
        .title;

    let error = app
        .hydrate_title_single_apq_with_language(target(&created), "eng")
        .await
        .expect_err("a series SMG cannot resolve has no fallback");
    assert!(
        error
            .to_string()
            .contains("SMG could not resolve the series from its external ids"),
        "unexpected error: {error}"
    );
    assert!(gateway.metadata_bulk_calls.lock().await.is_empty());
}

#[tokio::test]
async fn a_redirected_series_smg_id_is_persisted() {
    let old_smg_id = 3_300_001;
    let new_smg_id = 3_300_002;
    let tmdb_id = 71_003;
    let gateway = Arc::new(SeriesTitleGateway {
        titles: vec![tmdb_primary_series(new_smg_id, tmdb_id, "Merged Show")],
        redirects: vec![(old_smg_id, new_smg_id)],
        ..Default::default()
    });
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway);
    let created = app
        .add_title_with_outcome(
            &user,
            series_title(
                "Merged Show",
                vec![ExternalId::with_kind(
                    "smg",
                    "title",
                    old_smg_id.to_string(),
                )],
            ),
        )
        .await
        .expect("title should be created")
        .title;

    let outcome = app
        .hydrate_titles_bulk(vec![target(&created)])
        .await
        .expect("the batch should run");
    let hydrated = outcome
        .hydrated_titles
        .get(&created.id)
        .expect("the redirected series should hydrate");
    assert_eq!(
        external_id_values(hydrated, "smg"),
        vec![new_smg_id.to_string()]
    );

    let stored = app
        .get_title(&user, &created.id)
        .await
        .expect("title should load")
        .expect("title should exist");
    assert_eq!(
        external_id_values(&stored, "smg"),
        vec![new_smg_id.to_string()]
    );
}

#[tokio::test]
async fn a_series_missing_from_smg_without_a_tvdb_id_fails_clearly() {
    let smg_id = 3_400_001;
    let gateway = Arc::new(SeriesTitleGateway::default());
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let created = app
        .add_title_with_outcome(
            &user,
            series_title(
                "Vanished Show",
                vec![ExternalId::with_kind("smg", "title", smg_id.to_string())],
            ),
        )
        .await
        .expect("title should be created")
        .title;

    let error = app
        .hydrate_title_single_apq_with_language(target(&created), "eng")
        .await
        .expect_err("a series SMG no longer has cannot hydrate");
    assert!(
        error
            .to_string()
            .contains(&format!("SMG has no series for title id {smg_id}")),
        "unexpected error: {error}"
    );

    let outcome = app
        .hydrate_titles_bulk(vec![target(&created)])
        .await
        .expect("the batch should run");
    assert_eq!(
        outcome
            .failed_titles
            .get(&created.id)
            .map(|failure| failure.message.as_str()),
        Some("bulk metadata response missing title")
    );
    assert!(gateway.metadata_bulk_calls.lock().await.is_empty());
}

#[tokio::test]
async fn bulk_series_hydration_serves_both_surfaces_and_skips_episode_orders() {
    let tmdb_smg_id = 3_500_001;
    let tmdb_id = 71_005;
    let tvdb_id = 81_005;
    let tvdb_smg_id = 3_500_002;
    let gateway = Arc::new(SeriesTitleGateway {
        titles: vec![
            tmdb_primary_series(tmdb_smg_id, tmdb_id, "Bulk TMDB Show"),
            tvdb_series(tvdb_id, Some(tvdb_smg_id), "Bulk TVDB Show"),
        ],
        ..Default::default()
    });
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let tmdb_title = app
        .add_title_with_outcome(
            &user,
            series_title(
                "Bulk TMDB Show",
                vec![ExternalId::with_kind(
                    "smg",
                    "title",
                    tmdb_smg_id.to_string(),
                )],
            ),
        )
        .await
        .expect("title should be created")
        .title;
    let tvdb_title = app
        .add_title_with_outcome(
            &user,
            series_title(
                "Bulk TVDB Show",
                vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
            ),
        )
        .await
        .expect("title should be created")
        .title;

    let outcome = app
        .hydrate_titles_bulk(vec![target(&tmdb_title), target(&tvdb_title)])
        .await
        .expect("the batch should run");
    assert!(
        outcome.failed_titles.is_empty(),
        "{:?}",
        outcome.failed_titles
    );
    let hydrated_tmdb = outcome
        .hydrated_titles
        .get(&tmdb_title.id)
        .expect("TMDB series hydrates");
    let hydrated_tvdb = outcome
        .hydrated_titles
        .get(&tvdb_title.id)
        .expect("TVDB series hydrates");
    assert_eq!(
        external_id_values(hydrated_tmdb, "tmdb"),
        vec![tmdb_id.to_string()]
    );
    assert_eq!(
        external_id_values(hydrated_tvdb, "tvdb"),
        vec![tvdb_id.to_string()]
    );
    assert_eq!(stored_episodes(&app, &user, &tmdb_title.id).await.len(), 2);
    assert_eq!(stored_episodes(&app, &user, &tvdb_title.id).await.len(), 2);

    let title_calls = gateway.title_calls.lock().await;
    assert_eq!(title_calls.len(), 1, "one titles request for the chunk");
    assert!(title_calls[0].1, "bulk hydration asks for episodes");
    assert!(
        !title_calls[0].2,
        "bulk hydration never asks for episode orders"
    );
    assert!(gateway.metadata_bulk_calls.lock().await.is_empty());
}

#[tokio::test]
async fn series_hydration_fails_clearly_when_the_title_surface_errors() {
    let tvdb_id = 81_006;
    let smg_id = 3_600_001;
    let gateway = Arc::new(SeriesTitleGateway {
        failing: true,
        ..Default::default()
    });
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let tvdb_title = app
        .add_title_with_outcome(
            &user,
            series_title(
                "TVDB Bulk Show",
                vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
            ),
        )
        .await
        .expect("title should be created")
        .title;
    let tmdb_title = app
        .add_title_with_outcome(
            &user,
            series_title(
                "TMDB Bulk Show",
                vec![ExternalId::with_kind("smg", "title", smg_id.to_string())],
            ),
        )
        .await
        .expect("title should be created")
        .title;

    let error = app
        .hydrate_title_single_apq_with_language(target(&tvdb_title), "eng")
        .await
        .expect_err("a TVDB series surfaces the title-surface error");
    assert!(
        error.to_string().contains("fixture title surface failure"),
        "unexpected error: {error}"
    );

    let outcome = app
        .hydrate_titles_bulk(vec![target(&tvdb_title), target(&tmdb_title)])
        .await
        .expect("a gateway error fails the titles, not the batch");
    assert!(outcome.hydrated_titles.is_empty());
    for title in [&tvdb_title, &tmdb_title] {
        let reason = outcome
            .failed_titles
            .get(&title.id)
            .expect("every series in the chunk fails");
        assert!(reason.contains("fixture title surface failure"), "{reason}");
    }
    assert!(gateway.metadata_bulk_calls.lock().await.is_empty());
}

// Library numbering through real hydration: the availability tag follows
// what SMG numbers (or what the title froze), and a Community title is laid
// out from the bridge the hydration carried, single or bulk.

const LAYOUT_AVAILABLE_TAG: &str = "scryer:community-layout:available";
const COMMUNITY_NUMBERING_TAG: &str = "scryer:library-numbering:community";

fn split_cour_bridge(second_season: Option<i32>) -> scryer_domain::AnimeNumberingBridge {
    let cour =
        |anidb_id: i64, season_number, start: i32, end: i32| scryer_domain::AnimeCommunitySeason {
            index: 1,
            anidb_id: Some(anidb_id),
            ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                community_episode_start: 1,
                community_episode_end: Some(end - start + 1),
                tvdb_season: 1,
                tvdb_episode_start: start,
                tvdb_episode_end: Some(end),
            }],
            season_number,
            display_title: Some("Fixture Cour".into()),
            ..Default::default()
        };
    scryer_domain::AnimeNumberingBridge {
        generated_on: "2026-01-01".into(),
        seasons: vec![cour(62_001, None, 1, 2), cour(62_002, second_season, 3, 4)],
        ..Default::default()
    }
}

/// An anime TVDB season of four episodes the community splits in two.
fn split_cour_series(tvdb_id: i64) -> SeriesMetadata {
    let mut series = tvdb_series(tvdb_id, Some(tvdb_id + 1_000_000), "Fixture Cour Show");
    series.episodes = (1..=4)
        .map(|number| episode(1, number, tvdb_id * 100 + i64::from(number), None))
        .collect();
    series.anime_numbering_bridge = Some(split_cour_bridge(Some(2)));
    series
}

async fn layout_hydration_fixture(
    tvdb_id: i64,
    tags: Vec<String>,
) -> (
    AppUseCase,
    Arc<SeriesTitleGateway>,
    Arc<MockShowRepo>,
    Title,
) {
    let gateway = Arc::new(SeriesTitleGateway {
        titles: vec![split_cour_series(tvdb_id)],
        ..Default::default()
    });
    let (app, user, titles) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let shows = Arc::new(MockShowRepo {
        titles: Some(titles),
        ..MockShowRepo::default()
    });
    let app = app.with_test_overrides(|services| services.with_shows(shows.clone()));
    let mut request = series_title(
        "Fixture Cour Show",
        vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
    );
    request.facet = MediaFacet::Anime;
    request.assign_from_tag_bag(&tags);
    let created = app
        .add_title_with_outcome(&user, request)
        .await
        .expect("title should be created")
        .title;
    (app, gateway, shows, created)
}

async fn episode_layouts(shows: &MockShowRepo) -> Vec<(String, Option<(i32, i32)>)> {
    let mut rows = shows
        .episodes
        .lock()
        .await
        .iter()
        .map(|episode| {
            (
                episode.episode_number.clone().unwrap_or_default(),
                episode
                    .layout
                    .as_ref()
                    .map(|layout| (layout.season_number, layout.episode_number)),
            )
        })
        .collect::<Vec<_>>();
    rows.sort();
    rows
}

/// Whether the title's synthesised tag bag carries `tag`.
fn has_tag(title: &Title, tag: &str) -> bool {
    title
        .legacy_tag_bag()
        .iter()
        .any(|candidate| candidate == tag)
}

#[tokio::test]
async fn single_hydration_lays_out_a_community_title_and_marks_it_available() {
    let (app, _gateway, shows, created) =
        layout_hydration_fixture(82_001, vec![COMMUNITY_NUMBERING_TAG.into()]).await;

    let hydrated = app
        .hydrate_title_single_apq_with_language(target(&created), "eng")
        .await
        .expect("hydrate");

    assert!(has_tag(&hydrated, LAYOUT_AVAILABLE_TAG));
    assert_eq!(
        episode_layouts(&shows).await,
        vec![
            ("1".into(), None),
            ("2".into(), None),
            ("3".into(), Some((2, 1))),
            ("4".into(), Some((2, 2))),
        ]
    );
}

#[tokio::test]
async fn bulk_hydration_lays_out_a_community_title() {
    let (app, _gateway, shows, created) =
        layout_hydration_fixture(82_002, vec![COMMUNITY_NUMBERING_TAG.into()]).await;

    let outcome = app
        .hydrate_titles_bulk(vec![target(&created)])
        .await
        .expect("hydrate");

    assert!(has_tag(
        &outcome.hydrated_titles[&created.id],
        LAYOUT_AVAILABLE_TAG
    ));
    assert_eq!(
        episode_layouts(&shows).await,
        vec![
            ("1".into(), None),
            ("2".into(), None),
            ("3".into(), Some((2, 1))),
            ("4".into(), Some((2, 2))),
        ]
    );
}

#[tokio::test]
async fn an_official_title_is_marked_available_and_never_laid_out() {
    let (app, gateway, shows, created) = layout_hydration_fixture(82_003, vec![]).await;

    let hydrated = app
        .hydrate_title_single_apq_with_language(target(&created), "eng")
        .await
        .expect("hydrate");
    assert!(has_tag(&hydrated, LAYOUT_AVAILABLE_TAG));
    assert_eq!(
        shows
            .layout_writes
            .load(std::sync::atomic::Ordering::SeqCst),
        0
    );

    // SMG stops numbering every entry and nothing is frozen: no longer
    // available.
    *gateway.served_bridge.lock().expect("served bridge lock") = Some(split_cour_bridge(None));
    let hydrated = app
        .hydrate_title_single_apq_with_language(target(&hydrated), "eng")
        .await
        .expect("hydrate again");
    assert!(!has_tag(&hydrated, LAYOUT_AVAILABLE_TAG));
    assert!(
        episode_layouts(&shows)
            .await
            .iter()
            .all(|(_, layout)| layout.is_none())
    );
}

#[tokio::test]
async fn a_withdrawn_numbering_keeps_the_frozen_layout_and_its_availability() {
    let (app, gateway, shows, created) =
        layout_hydration_fixture(82_004, vec![COMMUNITY_NUMBERING_TAG.into()]).await;
    let hydrated = app
        .hydrate_title_single_apq_with_language(target(&created), "eng")
        .await
        .expect("hydrate");
    let laid_out = episode_layouts(&shows).await;

    *gateway.served_bridge.lock().expect("served bridge lock") = Some(split_cour_bridge(None));
    let hydrated = app
        .hydrate_title_single_apq_with_language(target(&hydrated), "eng")
        .await
        .expect("hydrate again");

    assert!(has_tag(&hydrated, LAYOUT_AVAILABLE_TAG));
    assert_eq!(episode_layouts(&shows).await, laid_out);
}

#[tokio::test]
async fn a_first_still_from_the_image_refresh_asks_for_the_titles_masters() {
    use super::overlay_settings_store::{
        SettingsOnlyOverlayStore, settings_only_overlays_keeping_masters,
    };
    let tvdb_id = 83_001;
    let mut served = tvdb_series(tvdb_id, None, "Refreshed Stills");
    served.episodes[0].image_url = "https://image.tmdb.org/t/p/original/refreshed.jpg".into();
    let gateway = Arc::new(SeriesTitleGateway {
        titles: vec![served.clone()],
        ..Default::default()
    });
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway);
    let overlays =
        settings_only_overlays_keeping_masters(Arc::new(SettingsOnlyOverlayStore::default()));
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));
    let asked = || {
        app.poster_overlays()
            .expect("overlays")
            .take_episode_master_request()
    };
    let created = app
        .add_title_with_outcome(
            &user,
            series_title(
                "Refreshed Stills",
                vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
            ),
        )
        .await
        .expect("title should be created")
        .title;
    // The episodes exist without stills.
    let mut stillless = served.episodes.clone();
    for episode in &mut stillless {
        episode.image_url = String::new();
    }
    app.create_series_seasons_and_episodes(&created, &served.seasons, &stillless, &[], &[])
        .await;
    assert!(asked().is_empty());

    // The refresh brings the first still: the title's masters are asked for.
    app.run_title_image_cache_refresh()
        .await
        .expect("image refresh");
    let request = asked();
    assert_eq!(
        request.titles.into_iter().collect::<Vec<_>>(),
        vec![created.id.clone()]
    );

    // A second refresh changes nothing: nothing asked.
    app.run_title_image_cache_refresh()
        .await
        .expect("image refresh again");
    assert!(asked().is_empty());
}

fn order_entry(
    tvdb_id: i64,
    season_number: i32,
    episode_number: i32,
) -> scryer_domain::EpisodeOrderEntry {
    scryer_domain::EpisodeOrderEntry {
        tvdb_id,
        season_number: Some(season_number),
        episode_number: Some(episode_number),
        name: format!("Disc {tvdb_id}"),
        aired: "2026-02-02".to_string(),
        runtime_minutes: Some(22),
        ..Default::default()
    }
}

/// A series whose second and last aired episode is two parts on disc.
fn series_with_split_finale(tvdb_id: i64, name: &str) -> SeriesMetadata {
    let (first, finale) = (tvdb_id * 100 + 1, tvdb_id * 100 + 2);
    SeriesMetadata {
        episode_orders: vec![
            scryer_domain::EpisodeOrderSet {
                season_type: "official".to_string(),
                entries: vec![order_entry(first, 1, 1), order_entry(finale, 1, 2)],
            },
            scryer_domain::EpisodeOrderSet {
                season_type: "dvd".to_string(),
                entries: vec![
                    order_entry(first, 1, 1),
                    order_entry(tvdb_id * 100 + 51, 1, 2),
                    order_entry(tvdb_id * 100 + 52, 1, 3),
                ],
            },
        ],
        ..tvdb_series(tvdb_id, None, name)
    }
}

fn numbered(rows: &[(&str, &str, i64)]) -> Vec<(String, String, Option<String>, Option<String>)> {
    rows.iter()
        .map(|(season, episode, tvdb_id)| {
            (
                season.to_string(),
                episode.to_string(),
                Some(tvdb_id.to_string()),
                None,
            )
        })
        .collect()
}

#[tokio::test]
async fn only_a_series_pinned_to_an_order_takes_its_episodes_from_it() {
    use scryer_domain::{NumberingBridgeSource, ReleaseNumbering};
    let (pinned_id, auto_id) = (84_001, 84_002);
    let gateway = Arc::new(SeriesTitleGateway::serving(vec![
        series_with_split_finale(pinned_id, "Glass Causeway"),
        series_with_split_finale(auto_id, "Paper Lighthouse"),
    ]));
    let (app, user, _) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let mut targets = Vec::new();
    for (tvdb_id, name, numbering) in [
        (auto_id, "Paper Lighthouse", None),
        (pinned_id, "Glass Causeway", Some(ReleaseNumbering::Dvd)),
    ] {
        let mut request = series_title(
            name,
            vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
        );
        request.options.release_numbering = numbering;
        let created = app
            .add_title_with_outcome(&user, request)
            .await
            .expect("title should be created")
            .title;
        targets.push(target(&created));
    }
    let (auto, pinned) = (targets[0].title.id.clone(), targets[1].title.id.clone());

    let outcome = app
        .hydrate_titles_bulk(targets.clone())
        .await
        .expect("the batch should run");
    assert_eq!(outcome.hydrated_titles.len(), 2);

    let aired = numbered(&[("1", "1", auto_id * 100 + 1), ("1", "2", auto_id * 100 + 2)]);
    let disc = numbered(&[
        ("1", "1", pinned_id * 100 + 1),
        ("1", "2", pinned_id * 100 + 51),
        ("1", "3", pinned_id * 100 + 52),
    ]);
    assert_eq!(stored_episodes(&app, &user, &auto).await, aired);
    assert_eq!(stored_episodes(&app, &user, &pinned).await, disc);
    let shows = &app.services.catalog.shows;
    assert_eq!(
        shows
            .get_followed_episode_order(&pinned)
            .await
            .expect("read the followed order"),
        Some(NumberingBridgeSource::TvdbDvd)
    );
    assert_eq!(
        shows
            .get_followed_episode_order(&auto)
            .await
            .expect("read the followed order"),
        None
    );
    assert!(
        shows
            .get_anime_numbering_bridge(&pinned)
            .await
            .expect("read the bridge")
            .is_none(),
        "rows that carry the order's numbers need no translation"
    );
    {
        let calls = gateway.title_calls.lock().await;
        let asked = calls
            .iter()
            .map(|(refs, _, orders)| (refs[0].tvdb_id, refs.len(), *orders))
            .collect::<Vec<_>>();
        assert_eq!(
            asked,
            [(Some(auto_id), 1, false), (Some(pinned_id), 1, true)],
            "orders are asked for only where the episodes follow one"
        );
    }

    // A single hydration carries the orders for every series; auto still
    // lists the aired episodes.
    app.hydrate_title_single_apq_with_language(targets[0].clone(), "eng")
        .await
        .expect("hydrate the auto series");
    assert_eq!(stored_episodes(&app, &user, &auto).await, aired);

    // A second pass over the pinned series keeps its rows.
    let before = shows
        .list_episodes_for_title(&pinned)
        .await
        .expect("list episodes")
        .into_iter()
        .map(|episode| episode.id)
        .collect::<std::collections::BTreeSet<_>>();
    app.hydrate_titles_bulk(vec![targets[1].clone()])
        .await
        .expect("the batch should run");
    assert_eq!(stored_episodes(&app, &user, &pinned).await, disc);
    let after = shows
        .list_episodes_for_title(&pinned)
        .await
        .expect("list episodes")
        .into_iter()
        .map(|episode| episode.id)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(after, before);
}
