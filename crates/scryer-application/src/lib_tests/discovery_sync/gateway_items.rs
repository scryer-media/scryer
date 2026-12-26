//! Titles discovery stores no item for, opened by target key through the
//! metadata gateway when the caller asks for that.

use super::*;
use crate::{
    MovieTitleBulkResult, MovieTitleRef, SeriesMetadata, SeriesTitleBulkResult, SeriesTitleRef,
    TitleExternalRef, TitleResolution,
};
use scryer_domain::{LibraryPermission, User};

const FILM_KEY: &str = "tmdb:movie:61001";
const SERIES_KEY: &str = "tvdb:series:62001";
const ANIME_SERIES_MAL_KEY: &str = "mal:anime:63001";

/// What the gateway was asked, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
enum TitleRead {
    Movies(Vec<MovieTitleRef>),
    Series(Vec<SeriesTitleRef>),
    Resolve(Vec<TitleExternalRef>),
}

/// Knows one film, one series and one anime series.
#[derive(Default)]
struct TitleGateway {
    failing: bool,
    /// The gateway's adult answer for every title, whose tags then all say the
    /// opposite.
    adult: Option<bool>,
    reads: Mutex<Vec<TitleRead>>,
}

fn harbor_lights() -> MovieMetadata {
    MovieMetadata {
        smg_id: Some(501),
        tvdb_id: Some(61_002),
        tmdb_id: Some(61_001),
        imdb_id: "tt0061003".to_string(),
        name: "Harbor Lights".to_string(),
        year: Some(1987),
        overview: "A lighthouse keeper takes in a stranger.".to_string(),
        poster_url: "https://image.tmdb.org/t/p/original/harbor.jpg".to_string(),
        canonical_tags: canonical_genre_tags(&["Drama"]),
        ..MovieMetadata::default()
    }
}

fn the_long_tide() -> SeriesMetadata {
    SeriesMetadata {
        smg_id: Some(502),
        tvdb_id: 62_001,
        tmdb_id: Some(62_002),
        name: "The Long Tide".to_string(),
        canonical_tags: canonical_genre_tags(&["Drama"]),
        ..SeriesMetadata::default()
    }
}

fn paper_lantern_club() -> SeriesMetadata {
    SeriesMetadata {
        smg_id: Some(503),
        tvdb_id: 63_002,
        name: "Paper Lantern Club".to_string(),
        external_ids: vec![
            ExternalId::with_kind("mal", "anime", "63001"),
            // The film the series lists beside its own ids.
            ExternalId::with_kind("tmdb", "movie", "61001"),
        ],
        canonical_tags: canonical_genre_tags(&["Anime"]),
        ..SeriesMetadata::default()
    }
}

impl TitleGateway {
    fn mark(&self, is_adult: &mut bool, tags: &mut [scryer_domain::CanonicalMediaTag]) {
        let Some(adult) = self.adult else {
            return;
        };
        *is_adult = adult;
        for tag in tags {
            tag.is_adult = !adult;
        }
    }

    async fn record(&self, read: TitleRead) -> AppResult<()> {
        self.reads.lock().await.push(read);
        if self.failing {
            return Err(AppError::Repository("the gateway is unavailable".into()));
        }
        Ok(())
    }
}

#[async_trait]
impl MetadataGateway for TitleGateway {
    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Err(unused_gateway_call())
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        Err(unused_gateway_call())
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Err(unused_gateway_call())
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Err(unused_gateway_call())
    }

    async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        Err(unused_gateway_call())
    }

    async fn get_metadata_bulk(
        &self,
        _movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        Err(unused_gateway_call())
    }

    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        _language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        self.record(TitleRead::Movies(refs.to_vec())).await?;
        let mut film = harbor_lights();
        self.mark(&mut film.is_adult, &mut film.canonical_tags);
        Ok(MovieTitleBulkResult {
            by_ref_index: refs
                .iter()
                .enumerate()
                .filter(|(_, title)| {
                    title.tmdb_id == film.tmdb_id
                        || title.imdb_id.as_deref() == Some(film.imdb_id.as_str())
                })
                .map(|(index, _)| (index, film.clone()))
                .collect(),
            ..MovieTitleBulkResult::default()
        })
    }

    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        _language: &str,
        _include_episodes: bool,
        _include_episode_orders: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        self.record(TitleRead::Series(refs.to_vec())).await?;
        let mut known = [the_long_tide(), paper_lantern_club()];
        for series in &mut known {
            self.mark(&mut series.is_adult, &mut series.canonical_tags);
        }
        Ok(SeriesTitleBulkResult {
            by_ref_index: refs
                .iter()
                .enumerate()
                .filter_map(|(index, title)| {
                    known
                        .iter()
                        .find(|series| {
                            title.tvdb_id == Some(series.tvdb_id)
                                || (title.smg_id.is_some() && title.smg_id == series.smg_id)
                        })
                        .map(|series| (index, series.clone()))
                })
                .collect(),
            ..SeriesTitleBulkResult::default()
        })
    }

    async fn resolve_titles(
        &self,
        refs: &[TitleExternalRef],
        kind: &str,
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        assert!(!create_missing, "opening a title must not create one");
        self.record(TitleRead::Resolve(refs.to_vec())).await?;
        let series = paper_lantern_club();
        Ok(refs
            .iter()
            .enumerate()
            .map(|(ref_index, title)| {
                let smg_id = title
                    .external_ids
                    .iter()
                    .any(|id| id.source == "mal" && id.value == "63001")
                    .then_some(series.smg_id)
                    .flatten();
                TitleResolution {
                    ref_index,
                    resolved: smg_id.is_some(),
                    smg_id,
                    kind: kind.to_string(),
                    primary_source: "tvdb".to_string(),
                    redirected_from: None,
                    created: false,
                    external_ids: Vec::new(),
                    reason: if smg_id.is_some() {
                        crate::TitleResolutionReason::ExternalId
                    } else {
                        crate::TitleResolutionReason::NotFound
                    },
                }
            })
            .collect())
    }
}

struct Fixture {
    app: crate::AppUseCase,
    gateway: Arc<TitleGateway>,
    titles: Arc<super::super::MockTitleRepo>,
}

fn fixture(gateway: TitleGateway) -> Fixture {
    let gateway = Arc::new(gateway);
    let (app, _admin, titles) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let app = app.with_test_overrides(|builder| {
        builder.with_discovery_store(Arc::new(RecordingDiscoveryRepository::default()))
    });
    Fixture {
        app,
        gateway,
        titles,
    }
}

/// A viewer who may see and request titles of `facets` only.
fn viewer_of(facets: &[MediaFacet]) -> User {
    let permissions = [LibraryPermission::View, LibraryPermission::Request];
    let library_ids = facets
        .iter()
        .map(scryer_domain::default_library_id_for_facet)
        .collect::<Vec<_>>();
    let grants = library_ids
        .iter()
        .map(|library_id| (library_id.as_str(), permissions.as_slice()))
        .collect::<Vec<_>>();
    library_permission_user_with_grants("panel-viewer", &grants)
}

fn every_facet() -> [MediaFacet; 3] {
    [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
}

fn ask(target_key: &str, look_up_facet: Option<MediaFacet>) -> DiscoveryItemDetailQuery {
    DiscoveryItemDetailQuery {
        target_key: target_key.to_string(),
        include_unresolved: true,
        look_up_facet,
    }
}

#[tokio::test]
async fn a_title_discovery_does_not_store_opens_from_the_gateway() {
    let fixture = fixture(TitleGateway::default());
    let viewer = viewer_of(&every_facet());

    let film = fixture
        .app
        .discovery_item_detail(&viewer, ask(FILM_KEY, Some(MediaFacet::Movie)))
        .await
        .expect("detail should load")
        .expect("the gateway knows the film");
    assert_eq!(film.target_key, FILM_KEY);
    assert_eq!(film.target_kind, "movie");
    assert_eq!(film.content_type.as_deref(), Some("movie"));
    assert_eq!(film.display_title, "Harbor Lights");
    assert_eq!(film.year, Some(1987));
    assert!(film.poster_url.is_some());
    assert!(!film.owned_in_input);
    assert_eq!(film.resolved_title_id, None);
    assert_eq!(
        film.external_ids
            .iter()
            .map(|id| id.key.as_str())
            .collect::<Vec<_>>(),
        [
            "tvdb:movie:61002",
            FILM_KEY,
            "imdb:title:tt0061003",
            "smg:movie:501"
        ]
    );
    // One read, of the asked id and nothing else.
    assert_eq!(
        *fixture.gateway.reads.lock().await,
        [TitleRead::Movies(vec![MovieTitleRef {
            tmdb_id: Some(61_001),
            ..MovieTitleRef::default()
        }])]
    );
}

#[tokio::test]
async fn the_gateway_and_not_the_tags_says_whether_an_opened_title_is_adult() {
    for adult in [false, true] {
        let fixture = fixture(TitleGateway {
            adult: Some(adult),
            ..TitleGateway::default()
        });
        let viewer = viewer_of(&every_facet());
        let shown_to_viewer = Arc::new(super::hidden_facets::ViewerSettings {
            hidden_facets: Vec::new(),
            hide_watched: false,
            adult_shown_to: vec![viewer.id.clone()],
        });
        let app = fixture
            .app
            .with_test_overrides(|builder| builder.with_user_ui_settings_store(shown_to_viewer));
        for (target_key, facet) in [
            (FILM_KEY, MediaFacet::Movie),
            (SERIES_KEY, MediaFacet::Series),
        ] {
            for allowed in [false, true] {
                super::hidden_facets::allow_adult_content(&app, allowed).await;
                let item = app
                    .discovery_item_detail(&viewer, ask(target_key, Some(facet.clone())))
                    .await
                    .expect("detail should load");
                // An adult title opens only once the instance allows them.
                assert_eq!(item.is_some(), allowed || !adult, "{target_key}");
                if let Some(item) = item {
                    assert_eq!(item.is_adult, adult, "{target_key}");
                }
            }
        }
    }
}

#[tokio::test]
async fn a_key_without_a_kind_opens_the_title_under_its_leading_id() {
    let fixture = fixture(TitleGateway::default());
    let viewer = viewer_of(&every_facet());

    let film = fixture
        .app
        .discovery_item_detail(
            &viewer,
            ask("imdb:title:tt0061003", Some(MediaFacet::Movie)),
        )
        .await
        .expect("detail should load")
        .expect("the gateway knows the film");
    assert_eq!(film.target_key, "tvdb:movie:61002");

    let anime = fixture
        .app
        .discovery_item_detail(&viewer, ask(ANIME_SERIES_MAL_KEY, Some(MediaFacet::Anime)))
        .await
        .expect("detail should load")
        .expect("the gateway knows the series");
    assert_eq!(anime.target_key, "tvdb:series:63002");
    assert_eq!(anime.target_kind, "series");
    assert_eq!(anime.content_type.as_deref(), Some("anime"));
    assert!(
        anime.external_ids.iter().all(|id| id.key != FILM_KEY),
        "a listed film's id is not the series' own"
    );
}

#[tokio::test]
async fn a_caller_that_does_not_ask_reads_stored_items_only() {
    let fixture = fixture(TitleGateway::default());
    let viewer = viewer_of(&every_facet());

    let detail = fixture
        .app
        .discovery_item_detail(&viewer, ask(FILM_KEY, None))
        .await
        .expect("detail should load");
    assert_eq!(detail, None);
    let excluded = DiscoveryItemDetailQuery {
        include_unresolved: false,
        ..ask(FILM_KEY, Some(MediaFacet::Movie))
    };
    let detail = fixture
        .app
        .discovery_item_detail(&viewer, excluded)
        .await
        .expect("detail should load");
    assert_eq!(detail, None);
    let components = fixture
        .app
        .discovery_item_rank_components(&viewer, ask(FILM_KEY, Some(MediaFacet::Movie)))
        .await
        .expect("components should load");
    assert!(components.is_none());
    assert!(fixture.gateway.reads.lock().await.is_empty());
}

#[tokio::test]
async fn a_title_the_gateway_does_not_know_gives_no_item() {
    let fixture = fixture(TitleGateway::default());
    let viewer = viewer_of(&every_facet());

    for (target_key, facet, reads) in [
        ("tmdb:movie:69999", MediaFacet::Movie, 1),
        ("anilist:anime:69999", MediaFacet::Anime, 1),
        ("tmdb:movie:unknown", MediaFacet::Movie, 0),
    ] {
        fixture.gateway.reads.lock().await.clear();
        let detail = fixture
            .app
            .discovery_item_detail(&viewer, ask(target_key, Some(facet)))
            .await
            .expect("detail should load");
        assert_eq!(detail, None, "{target_key}");
        assert_eq!(
            fixture.gateway.reads.lock().await.len(),
            reads,
            "{target_key}"
        );
    }
}

#[tokio::test]
async fn a_viewer_who_may_not_discover_the_title_gets_no_item() {
    let fixture = fixture(TitleGateway::default());

    let series_viewer = viewer_of(&[MediaFacet::Series]);
    let detail = fixture
        .app
        .discovery_item_detail(&series_viewer, ask(FILM_KEY, Some(MediaFacet::Series)))
        .await
        .expect("detail should load");
    assert_eq!(detail, None);
    assert!(
        fixture.gateway.reads.lock().await.is_empty(),
        "no film could be shown, so none is read"
    );

    // Asked for as a series, the gateway's answer still says it is anime.
    let detail = fixture
        .app
        .discovery_item_detail(
            &series_viewer,
            ask("tvdb:series:63002", Some(MediaFacet::Series)),
        )
        .await
        .expect("detail should load");
    assert_eq!(detail, None);
    let detail = fixture
        .app
        .discovery_item_detail(&series_viewer, ask(SERIES_KEY, Some(MediaFacet::Series)))
        .await
        .expect("detail should load");
    assert_eq!(
        detail.map(|item| item.display_title),
        Some("The Long Tide".to_string())
    );
}

#[tokio::test]
async fn a_title_of_a_facet_turned_off_for_the_instance_gives_no_item() {
    let fixture = fixture(TitleGateway::default());
    let viewer = viewer_of(&every_facet());
    fixture
        .app
        .services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            crate::DISABLED_FACETS_KEY,
            None,
            "[\"movie\"]".to_string(),
            "test",
            None,
        )
        .await
        .expect("turn the facet off");

    let detail = fixture
        .app
        .discovery_item_detail(&viewer, ask(FILM_KEY, Some(MediaFacet::Movie)))
        .await
        .expect("detail should load");
    assert_eq!(detail, None);
}

#[tokio::test]
async fn a_title_in_a_readable_library_is_marked_owned() {
    let fixture = fixture(TitleGateway::default());
    // The library knows the film by another id than the one asked for.
    let mut owned = test_title(
        "owned-harbor-lights",
        "Harbor Lights",
        MediaFacet::Movie,
        vec![("tvdb_movie", "61002")],
    );
    owned.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    fixture.titles.store.lock().await.push(owned);

    let film = fixture
        .app
        .discovery_item_detail(
            &viewer_of(&every_facet()),
            ask(FILM_KEY, Some(MediaFacet::Movie)),
        )
        .await
        .expect("detail should load")
        .expect("the gateway knows the film");
    assert!(film.owned_in_input);
    assert!(film.resolved);
    assert_eq!(
        film.resolved_title_id.as_deref(),
        Some("owned-harbor-lights")
    );
}

#[tokio::test]
async fn a_gateway_failure_is_an_error_and_is_asked_again() {
    let fixture = fixture(TitleGateway {
        failing: true,
        ..TitleGateway::default()
    });
    let viewer = viewer_of(&every_facet());

    for reads in 1..=2 {
        let failed = fixture
            .app
            .discovery_item_detail(&viewer, ask(FILM_KEY, Some(MediaFacet::Movie)))
            .await;
        assert!(matches!(failed, Err(AppError::Repository(_))));
        assert_eq!(fixture.gateway.reads.lock().await.len(), reads);
    }
}
