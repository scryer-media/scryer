//! Facets left out of a discovery answer: the ones turned off for the
//! instance, and the ones a viewer hid for themselves.

use super::watched_rails::{home_for, store_setting};
use super::*;
use crate::ports::UserUiSettingsRepository;
use crate::{
    SavedFilter, SavedFilterDraft, SavedFilterScope, SavedFilterUpdate, UiCatalogViewUpdate,
    UiDashboardBreakpoint, UiDashboardLayout, UiSettings, UiSettingsFacet, UiSettingsUpdate,
    UiTourOutcome,
};
use scryer_domain::{LibraryPermission, User};

const ANIME_FILM: &str = "tmdb:movie:20000";
const ANIME_SERIES: &str = "tvdb:series:20001";

/// Every user has the same preferences, but for who shows adult titles.
pub(in crate::lib_tests) struct ViewerSettings {
    pub(in crate::lib_tests) hidden_facets: Vec<UiSettingsFacet>,
    pub(in crate::lib_tests) hide_watched: bool,
    /// The ids of the users who opted in to adult titles. They are shown them
    /// only while the instance allows adult content too.
    pub(in crate::lib_tests) adult_shown_to: Vec<String>,
}

/// Turns the administrator's adult content switch on or off.
pub(in crate::lib_tests) async fn allow_adult_content(app: &crate::AppUseCase, allowed: bool) {
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            crate::ADULT_CONTENT_ALLOWED_KEY,
            None,
            allowed.to_string(),
            "test",
            None,
        )
        .await
        .expect("store the setting");
}

fn unused<T>() -> AppResult<T> {
    Err(AppError::Repository("not used here".into()))
}

#[async_trait]
impl UserUiSettingsRepository for ViewerSettings {
    async fn get_by_user_id(&self, user_id: &str) -> AppResult<Option<UiSettings>> {
        let mut settings = UiSettings::defaults_for_user(user_id.to_string());
        settings.hidden_facets = self.hidden_facets.clone();
        settings.discovery_hide_watched = self.hide_watched;
        settings.discovery_show_adult =
            crate::AdultOptIn::from_saved(self.adult_shown_to.iter().any(|id| id == user_id));
        Ok(Some(settings))
    }
    async fn upsert(&self, _: &str, _: UiSettingsUpdate) -> AppResult<UiSettings> {
        unused()
    }
    async fn set_catalog_view(&self, _: &str, _: UiCatalogViewUpdate) -> AppResult<UiSettings> {
        unused()
    }
    async fn set_dashboard_layout(&self, _: &str, _: UiDashboardLayout) -> AppResult<UiSettings> {
        unused()
    }
    async fn reset_dashboard_layouts(
        &self,
        _: &str,
        _: Option<UiDashboardBreakpoint>,
    ) -> AppResult<Option<UiSettings>> {
        unused()
    }
    async fn record_tours(&self, _: &str, _: &[String], _: UiTourOutcome) -> AppResult<UiSettings> {
        unused()
    }
    async fn list_saved_filters(
        &self,
        _: &str,
        _: Option<SavedFilterScope>,
    ) -> AppResult<Vec<SavedFilter>> {
        unused()
    }
    async fn count_saved_filters(&self, _: &str, _: SavedFilterScope) -> AppResult<usize> {
        unused()
    }
    async fn create_saved_filter(&self, _: &str, _: SavedFilterDraft) -> AppResult<SavedFilter> {
        unused()
    }
    async fn update_saved_filter(
        &self,
        _: &str,
        _: &str,
        _: SavedFilterUpdate,
    ) -> AppResult<Option<SavedFilter>> {
        unused()
    }
    async fn delete_saved_filter(&self, _: &str, _: &str) -> AppResult<bool> {
        unused()
    }
    async fn set_default_saved_filter(
        &self,
        _: &str,
        _: SavedFilterScope,
        _: Option<&str>,
    ) -> AppResult<bool> {
        unused()
    }
}

/// The section fixture with an anime film and an anime series leading the
/// pool, and a viewer who may discover all three facets.
async fn mixed_fixture(
    username: &str,
    hidden: Vec<UiSettingsFacet>,
) -> (DiscoverySectionFixture, User) {
    let mut fixture = discovery_section_fixture(username, 60).await;
    fixture.app = fixture.app.with_test_overrides(|builder| {
        builder.with_user_ui_settings_store(Arc::new(ViewerSettings {
            hidden_facets: hidden,
            hide_watched: true,
            adult_shown_to: Vec::new(),
        }))
    });
    {
        let mut items = fixture.discovery.items.lock().await;
        items[0].content_type = Some("anime".to_string());
        items[1].content_type = Some("anime".to_string());
        items[1].target_kind = "series".to_string();
        items[1].target_key = ANIME_SERIES.to_string();
    }
    let permissions = [LibraryPermission::View, LibraryPermission::Request];
    let series = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let anime = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    let viewer = library_permission_user_with_grants(
        username,
        &[
            (fixture.movie_library_id.as_str(), permissions.as_slice()),
            (series.as_str(), permissions.as_slice()),
            (anime.as_str(), permissions.as_slice()),
        ],
    );
    (fixture, viewer)
}

async fn home_keys(
    fixture: &DiscoverySectionFixture,
    viewer: &User,
    apply_my_hidden_facets: bool,
) -> HashSet<String> {
    let home = fixture
        .app
        .discovery_home(
            viewer,
            DiscoveryHomeQuery {
                include_public: false,
                include_personalized: true,
                include_unresolved: true,
                limit_per_section: 25,
                filters: DiscoveryHomeFilters::default(),
                apply_my_hidden_facets,
            },
        )
        .await
        .expect("home should load");
    home.personalized_sections
        .iter()
        .flat_map(|section| &section.items)
        .chain(home.hero_item.as_ref())
        .map(|item| item.target_key.clone())
        .collect()
}

async fn top_rated_page(
    fixture: &DiscoverySectionFixture,
    viewer: &User,
    apply_my_hidden_facets: bool,
) -> (Vec<String>, i64) {
    let mut query = discovery_section_items_query("top_rated", 25, 0, 25);
    query.apply_my_hidden_facets = apply_my_hidden_facets;
    let page = fixture
        .app
        .discovery_items(viewer, query)
        .await
        .expect("section page should load");
    (
        page.items.into_iter().map(|item| item.target_key).collect(),
        page.total_count,
    )
}

#[tokio::test]
async fn hiding_anime_drops_its_series_and_keeps_its_films_without_a_gap() {
    let (fixture, viewer) = mixed_fixture("hidden-anime", vec![UiSettingsFacet::Anime]).await;

    let shown = home_keys(&fixture, &viewer, true).await;
    assert!(shown.contains(ANIME_FILM), "an anime film is a Movie now");
    assert!(!shown.contains(ANIME_SERIES));
    let (keys, total) = top_rated_page(&fixture, &viewer, true).await;
    assert!(!keys.contains(&ANIME_SERIES.to_string()));
    assert_eq!(keys.len(), 25, "another title takes the place");

    // A caller that does not ask sees what it saw before.
    assert!(
        home_keys(&fixture, &viewer, false)
            .await
            .contains(ANIME_SERIES)
    );
    assert_eq!(top_rated_page(&fixture, &viewer, false).await.1, total + 1);
}

#[tokio::test]
async fn a_facet_turned_off_for_the_instance_is_left_out_for_every_caller() {
    let (fixture, viewer) = mixed_fixture("disabled-anime", Vec::new()).await;
    assert!(
        home_keys(&fixture, &viewer, false)
            .await
            .contains(ANIME_SERIES)
    );
    store_setting(&fixture, crate::DISABLED_FACETS_KEY, "[\"anime\"]").await;

    for apply_my_hidden_facets in [false, true] {
        let shown = home_keys(&fixture, &viewer, apply_my_hidden_facets).await;
        assert!(shown.contains(ANIME_FILM));
        assert!(!shown.contains(ANIME_SERIES));
    }
    let catalog = fixture
        .app
        .catalog_discovery(
            &viewer,
            CatalogDiscoveryQuery {
                facet: MediaFacet::Anime,
                library_ids: Vec::new(),
                include_unresolved: true,
                limit_per_group: 6,
                max_groups: 6,
            },
        )
        .await
        .expect("catalog discovery should load");
    assert!(catalog.groups.is_empty());
}

#[tokio::test]
async fn a_facet_turned_off_keeps_its_library_graph() {
    let (fixture, viewer) = mixed_fixture("disabled-graph", Vec::new()).await;
    store_setting(&fixture, crate::DISABLED_FACETS_KEY, "[\"movie\"]").await;
    let at = Utc.timestamp_opt(3_000, 0).unwrap();
    fixture
        .discovery
        .commit_library_graph(&crate::LibraryGraphSnapshotRecord {
            run: crate::LibraryGraphRunRecord {
                id: "graph-movie".to_string(),
                facet: "movie".to_string(),
                axis: "SEMANTIC".to_string(),
                status: "complete".to_string(),
                subject_count: 0,
                submitted_count: 0,
                generated_at: None,
                error_code: None,
                error_text: None,
                retry_after_seconds: None,
                omitted_subject_keys: Vec::new(),
                started_at: at,
                completed_at: Some(at),
                created_at: at,
                updated_at: at,
            },
            nodes: Vec::new(),
            edges: Vec::new(),
            clusters: Vec::new(),
        })
        .await
        .expect("seed the graph");

    let graph = fixture
        .app
        .library_graph(
            &viewer,
            crate::LibraryGraphQuery {
                facet: MediaFacet::Movie,
                library_ids: Vec::new(),
                known_view_key: None,
            },
        )
        .await
        .expect("the graph should load");
    assert!(graph.is_some());
    assert!(home_for(&fixture, &viewer).await.hero_item.is_none());
}
