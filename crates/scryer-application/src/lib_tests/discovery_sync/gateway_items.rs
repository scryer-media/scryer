//! Titles discovery stores no item for, opened by target key through the
//! metadata gateway when the caller asks for that.

use super::*;
use crate::{
    DiscoveryTitleMedia, MetadataEntity, TitleCredit, TitleExternalRef, TitlePanel, TitlePanelCard,
    TitlePanelRequest, TitleResolution, TitleTrailer, TitleTrailerSite,
};
use scryer_domain::{LibraryPermission, User};

const FILM_KEY: &str = "tmdb:movie:61001";
const SERIES_KEY: &str = "tvdb:series:62001";
const ANIME_SERIES_MAL_KEY: &str = "mal:anime:63001";

/// What the gateway was asked, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
enum TitleRead {
    /// Which title the ids name.
    Resolve(Vec<TitleExternalRef>),
    /// The title of a gateway id, with its card or without.
    Panel { smg_id: i64, card: bool },
}

/// Knows one film, one series and one anime series.
#[derive(Default)]
struct TitleGateway {
    failing: std::sync::atomic::AtomicBool,
    /// The gateway's adult answer for every title, whose tags then all say the
    /// opposite.
    adult: Option<bool>,
    reads: Mutex<Vec<TitleRead>>,
}

fn harbor_lights() -> TitlePanelCard {
    TitlePanelCard {
        smg_id: Some(501),
        tvdb_id: Some(61_002),
        tmdb_id: Some(61_001),
        imdb_id: Some("tt0061003".to_string()),
        name: "Harbor Lights".to_string(),
        year: Some(1987),
        overview: "A lighthouse keeper takes in a stranger.".to_string(),
        poster_url: "https://image.tmdb.org/t/p/original/harbor.jpg".to_string(),
        canonical_tags: canonical_genre_tags(&["Drama"]),
        ..TitlePanelCard::default()
    }
}

fn the_long_tide() -> TitlePanelCard {
    TitlePanelCard {
        smg_id: Some(502),
        tvdb_id: Some(62_001),
        tmdb_id: Some(62_002),
        name: "The Long Tide".to_string(),
        canonical_tags: canonical_genre_tags(&["Drama"]),
        ..TitlePanelCard::default()
    }
}

fn paper_lantern_club() -> TitlePanelCard {
    TitlePanelCard {
        smg_id: Some(503),
        tvdb_id: Some(63_002),
        name: "Paper Lantern Club".to_string(),
        external_ids: vec![
            ExternalId::with_kind("mal", "anime", "63001"),
            // The film the series lists beside its own ids.
            ExternalId::with_kind("tmdb", "movie", "61001"),
        ],
        canonical_tags: canonical_genre_tags(&["Anime"]),
        ..TitlePanelCard::default()
    }
}

/// The gateway's id for a title named by `id` as one of `kind`.
fn smg_id_named(kind: &str, id: &ExternalId) -> Option<i64> {
    [
        ("movie", harbor_lights()),
        ("series", the_long_tide()),
        ("series", paper_lantern_club()),
    ]
    .into_iter()
    .find(|(known_kind, title)| {
        let value = Some(id.value.clone());
        *known_kind == kind
            && match id.source.as_str() {
                "tvdb" => title.tvdb_id.map(|id| id.to_string()) == value,
                "tmdb" => title.tmdb_id.map(|id| id.to_string()) == value,
                "imdb" => title.imdb_id == value,
                source => title
                    .external_ids
                    .iter()
                    .any(|known| known.source == source && known.value == id.value),
            }
    })
    .and_then(|(_, title)| title.smg_id)
}

fn media_of(smg_id: i64, entity: MetadataEntity) -> DiscoveryTitleMedia {
    DiscoveryTitleMedia {
        entity,
        smg_title_id: Some(smg_id),
        slug: Some(format!("title-{smg_id}")),
        status: Some("Released".to_string()),
        runtime_minutes: Some(97),
        studio: None,
        season_count: None,
        certification_label: None,
        credits: vec![TitleCredit {
            person_name: "Ada Example".to_string(),
            ..TitleCredit::default()
        }],
        trailers: vec![TitleTrailer {
            site: TitleTrailerSite::Youtube,
            key: "abc".to_string(),
            url: "https://example.test/abc".to_string(),
            language: None,
            name: None,
            kind: None,
            official: None,
        }],
        watch_providers: Vec::new(),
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
        if self.failing.load(std::sync::atomic::Ordering::SeqCst) {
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

    async fn resolve_titles(
        &self,
        refs: &[TitleExternalRef],
        kind: &str,
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        assert!(!create_missing, "opening a title must not create one");
        self.record(TitleRead::Resolve(refs.to_vec())).await?;
        Ok(refs
            .iter()
            .enumerate()
            .map(|(ref_index, title)| {
                let smg_id = title
                    .external_ids
                    .iter()
                    .find_map(|id| smg_id_named(kind, id));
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

    async fn title_panel(&self, request: &TitlePanelRequest<'_>) -> AppResult<Option<TitlePanel>> {
        self.record(TitleRead::Panel {
            smg_id: request.smg_title_id,
            card: request.include_card,
        })
        .await?;
        let card = [harbor_lights(), the_long_tide(), paper_lantern_club()]
            .into_iter()
            .find(|title| title.smg_id == Some(request.smg_title_id));
        Ok(card.map(|mut card| {
            self.mark(&mut card.is_adult, &mut card.canonical_tags);
            TitlePanel {
                card: request.include_card.then_some(card),
                media: media_of(request.smg_title_id, request.entity),
            }
        }))
    }
}

struct Fixture {
    app: crate::AppUseCase,
    gateway: Arc<TitleGateway>,
    discovery: Arc<RecordingDiscoveryRepository>,
    titles: Arc<super::super::MockTitleRepo>,
}

fn fixture(gateway: TitleGateway) -> Fixture {
    let gateway = Arc::new(gateway);
    let (app, _admin, titles) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let discovery = Arc::new(RecordingDiscoveryRepository::default());
    let app = app.with_test_overrides(|builder| builder.with_discovery_store(discovery.clone()));
    Fixture {
        app,
        gateway,
        discovery,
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

fn resolve_of(external_ids: Vec<ExternalId>) -> TitleRead {
    TitleRead::Resolve(vec![TitleExternalRef {
        smg_id: None,
        external_ids,
    }])
}

fn rated(country: &str, certification: &str) -> crate::types::ContentRating {
    crate::types::ContentRating {
        country: country.to_string(),
        certifications: vec![crate::types::ContentCertification {
            value: certification.to_string(),
            source: "tmdb".to_string(),
            release_type: None,
        }],
        age_rating: None,
        age_rating_source: None,
    }
}

/// Stores a title in the public feed every viewer of its facet reads.
async fn store_public(fixture: &Fixture, target_key: &str, media_kind: &str) {
    const RUN: &str = "public-panel";
    *fixture.discovery.state.lock().await = Some(DiscoverySyncStateRecord {
        last_public_feed_generation_id: Some(RUN.to_string()),
        ..DiscoverySyncStateRecord::default()
    });
    let mut item = discovery_item_record(
        RUN,
        RUN,
        None,
        target_key,
        "Stored Title",
        media_kind,
        1.0,
        &["Drama"],
        &[],
        false,
        true,
    );
    item.content_type = Some(media_kind.to_string());
    item.external_ids.clear();
    item.content_ratings = vec![rated("GB", "15"), rated("US", "PG-13")];
    fixture.discovery.items.lock().await.push(item);
}

#[tokio::test]
async fn a_stored_title_reads_its_media_in_two_calls_and_reopens_in_none() {
    let viewer = viewer_of(&every_facet());
    for (target_key, media_kind, facet, smg_id, asked) in [
        (
            FILM_KEY,
            "movie",
            MediaFacet::Movie,
            501,
            ExternalId::with_kind("tmdb", "movie", "61001"),
        ),
        (
            SERIES_KEY,
            "series",
            MediaFacet::Series,
            502,
            ExternalId::with_kind("tvdb", "series", "62001"),
        ),
        (
            ANIME_SERIES_MAL_KEY,
            "anime",
            MediaFacet::Anime,
            503,
            ExternalId::new("mal", "63001"),
        ),
    ] {
        let fixture = fixture(TitleGateway::default());
        store_public(&fixture, target_key, media_kind).await;
        let wanted = || ask(target_key, Some(facet.clone()));

        // The detail is the stored item and asks the gateway nothing.
        let detail = fixture
            .app
            .discovery_item_detail(&viewer, wanted())
            .await
            .expect("detail should load")
            .expect("discovery stores the title");
        assert_eq!(detail.display_title, "Stored Title");
        assert!(fixture.gateway.reads.lock().await.is_empty());

        for _ in 0..2 {
            let media = fixture
                .app
                .discovery_title_media(&viewer, wanted())
                .await
                .expect("media should load")
                .expect("the title opens");
            assert_eq!(media.smg_title_id, Some(smg_id), "{target_key}");
            assert_eq!(media.trailers.len(), 1);
            assert_eq!(media.certification_label.as_deref(), Some("PG-13"));
            assert_eq!(
                *fixture.gateway.reads.lock().await,
                [
                    resolve_of(vec![asked.clone()]),
                    TitleRead::Panel {
                        smg_id,
                        card: false
                    },
                ],
                "{target_key}"
            );
        }
    }
}

#[tokio::test]
async fn an_unstored_title_s_item_and_media_share_one_read() {
    let fixture = fixture(TitleGateway::default());
    let viewer = viewer_of(&every_facet());

    let (detail, media) = tokio::join!(
        fixture
            .app
            .discovery_item_detail(&viewer, ask(ANIME_SERIES_MAL_KEY, Some(MediaFacet::Anime))),
        fixture
            .app
            .discovery_title_media(&viewer, ask(ANIME_SERIES_MAL_KEY, Some(MediaFacet::Anime))),
    );
    let item = detail
        .expect("detail should load")
        .expect("the gateway knows the series");
    assert_eq!(
        media.expect("media should load"),
        Some(media_of(503, MetadataEntity::Series))
    );
    assert_eq!(fixture.gateway.reads.lock().await.len(), 2);

    // The panel is then opened under the key the item answered with.
    let media = fixture
        .app
        .discovery_title_media(&viewer, ask(&item.target_key, Some(MediaFacet::Anime)))
        .await
        .expect("media should load");
    assert!(media.is_some());
    assert_eq!(fixture.gateway.reads.lock().await.len(), 2);
}

#[tokio::test]
async fn media_is_given_exactly_to_viewers_the_title_opens_for() {
    for stored in [false, true] {
        let fixture = fixture(TitleGateway::default());
        if stored {
            store_public(&fixture, FILM_KEY, "movie").await;
        }
        let allowed = viewer_of(&[MediaFacet::Movie]);
        let other = viewer_of(&[MediaFacet::Series]);
        // The allowed viewer's read is kept, and still not given to the other.
        for (viewer, opens) in [(&other, false), (&allowed, true), (&other, false)] {
            let before = fixture.gateway.reads.lock().await.len();
            let query = || ask(FILM_KEY, Some(MediaFacet::Movie));
            let detail = fixture
                .app
                .discovery_item_detail(viewer, query())
                .await
                .expect("detail should load");
            let media = fixture
                .app
                .discovery_title_media(viewer, query())
                .await
                .expect("media should load");
            assert_eq!(detail.is_some(), opens, "stored {stored}");
            assert_eq!(media.is_some(), opens, "stored {stored}");
            if !opens {
                assert_eq!(fixture.gateway.reads.lock().await.len(), before);
            }
        }
    }
}

#[tokio::test]
async fn an_adult_title_s_media_needs_both_switches() {
    for stored in [false, true] {
        let fixture = fixture(TitleGateway {
            adult: Some(true),
            ..TitleGateway::default()
        });
        if stored {
            store_public(&fixture, FILM_KEY, "movie").await;
            for item in fixture.discovery.items.lock().await.iter_mut() {
                item.is_adult = true;
            }
        }
        let showing = viewer_of(&every_facet());
        let mut default_viewer = viewer_of(&every_facet());
        default_viewer.id = "panel-viewer-default".to_string();
        let settings = Arc::new(super::hidden_facets::ViewerSettings {
            hidden_facets: Vec::new(),
            hide_watched: false,
            adult_shown_to: vec![showing.id.clone()],
        });
        let app = fixture
            .app
            .with_test_overrides(|builder| builder.with_user_ui_settings_store(settings));
        for (allowed, viewer, opens) in [
            (true, &showing, true),
            (true, &default_viewer, false),
            (false, &showing, false),
        ] {
            super::hidden_facets::allow_adult_content(&app, allowed).await;
            let media = app
                .discovery_title_media(viewer, ask(FILM_KEY, Some(MediaFacet::Movie)))
                .await
                .expect("media should load");
            assert_eq!(
                media.is_some(),
                opens,
                "stored {stored}, instance {allowed}"
            );
        }
    }
}

#[tokio::test]
async fn a_stored_title_the_gateway_does_not_know_has_empty_media() {
    let fixture = fixture(TitleGateway::default());
    store_public(&fixture, "tmdb:movie:69999", "movie").await;
    let media = fixture
        .app
        .discovery_title_media(
            &viewer_of(&every_facet()),
            ask("tmdb:movie:69999", Some(MediaFacet::Movie)),
        )
        .await
        .expect("media should load")
        .expect("the title itself opens");
    assert_eq!(media.smg_title_id, None);
    assert!(media.trailers.is_empty() && media.credits.is_empty());
}

#[tokio::test]
async fn a_failed_media_read_is_an_error_and_the_next_one_succeeds() {
    let fixture = fixture(TitleGateway {
        failing: true.into(),
        ..TitleGateway::default()
    });
    store_public(&fixture, FILM_KEY, "movie").await;
    let viewer = viewer_of(&every_facet());
    let failed = fixture
        .app
        .discovery_title_media(&viewer, ask(FILM_KEY, Some(MediaFacet::Movie)))
        .await;
    assert!(matches!(failed, Err(AppError::Repository(_))));
    fixture
        .gateway
        .failing
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let media = fixture
        .app
        .discovery_title_media(&viewer, ask(FILM_KEY, Some(MediaFacet::Movie)))
        .await
        .expect("media should load");
    assert!(media.is_some());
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
    // Looked up by the asked id and nothing else, then read once.
    assert_eq!(
        *fixture.gateway.reads.lock().await,
        [
            resolve_of(vec![ExternalId::with_kind("tmdb", "movie", "61001")]),
            TitleRead::Panel {
                smg_id: 501,
                card: true
            },
        ]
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
        failing: true.into(),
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
