//! The per-library episode overlay switch: offered only for series and anime
//! libraries, refused while the instance has the facet turned off, and kept
//! when a change leaves it out.

use super::facet_disabled_jobs::set_disabled_facets;
use super::overlay_settings_store::{SettingsOnlyOverlayStore, settings_only_overlays};
use super::*;
use crate::overlays::{PosterOverlayLibraryConfig, reasons};

fn library(id: &str, facet: MediaFacet) -> PosterOverlayLibraryConfig {
    PosterOverlayLibraryConfig {
        library_id: id.to_string(),
        library_name: format!("Fixture {id}"),
        facet: facet.as_str().to_string(),
        enabled: false,
        episodes_enabled: false,
        template_id: None,
    }
}

async fn app_with_libraries() -> (AppUseCase, User, Arc<SettingsOnlyOverlayStore>) {
    let (app, user) = bootstrap();
    let store = Arc::new(SettingsOnlyOverlayStore::default());
    *store.libraries.lock().expect("libraries") = vec![
        library("films", MediaFacet::Movie),
        library("shows", MediaFacet::Series),
        library("cartoons", MediaFacet::Anime),
    ];
    let overlays = settings_only_overlays(store.clone());
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));
    (app, user, store)
}

fn stored(store: &SettingsOnlyOverlayStore, id: &str) -> PosterOverlayLibraryConfig {
    store
        .libraries
        .lock()
        .expect("libraries")
        .iter()
        .find(|library| library.library_id == id)
        .cloned()
        .expect("library is listed")
}

#[tokio::test]
async fn episode_overlays_switch_on_for_series_and_anime_and_stay_when_left_out() {
    let (app, user, store) = app_with_libraries().await;
    for id in ["shows", "cartoons"] {
        app.set_poster_overlay_library(&user, id, false, Some(true), None)
            .await
            .expect("series and anime libraries take episode overlays");
        let after = stored(&store, id);
        assert!(after.episodes_enabled, "{id} episode switch is on");
        assert!(!after.enabled, "{id} poster switch is untouched");
    }

    // A change that leaves the episode switch out keeps it.
    app.set_poster_overlay_library(&user, "shows", true, None, None)
        .await
        .expect("poster switch changes alone");
    let after = stored(&store, "shows");
    assert!(after.enabled);
    assert!(after.episodes_enabled, "left out keeps the episode switch");

    // Switching it off only clears the flag.
    app.set_poster_overlay_library(&user, "shows", true, Some(false), None)
        .await
        .expect("episode switch turns off");
    let after = stored(&store, "shows");
    assert!(after.enabled);
    assert!(!after.episodes_enabled);
}

#[tokio::test]
async fn episode_overlays_are_refused_for_a_movie_library_with_a_reason() {
    let (app, user, store) = app_with_libraries().await;
    let error = app
        .set_poster_overlay_library(&user, "films", true, Some(true), None)
        .await
        .expect_err("a movie library has no episodes");
    assert_eq!(
        error.validation_reason(),
        Some(reasons::EPISODE_OVERLAYS_FACET_UNSUPPORTED)
    );
    assert_eq!(stored(&store, "films"), library("films", MediaFacet::Movie));

    // Turning it off, or leaving it out, is never refused.
    app.set_poster_overlay_library(&user, "films", true, Some(false), None)
        .await
        .expect("off is accepted for any library");
    assert!(stored(&store, "films").enabled);
}

#[tokio::test]
async fn episode_overlays_are_refused_while_the_facet_is_turned_off() {
    let (app, user, store) = app_with_libraries().await;
    set_disabled_facets(&app, &[MediaFacet::Anime]).await;
    let error = app
        .set_poster_overlay_library(&user, "cartoons", false, Some(true), None)
        .await
        .expect_err("a turned-off facet takes nothing new");
    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::settings::FACET_DISABLED)
    );
    assert!(!stored(&store, "cartoons").episodes_enabled);

    // The series facet is still on, so the refusal above is the facet's.
    app.set_poster_overlay_library(&user, "shows", false, Some(true), None)
        .await
        .expect("an enabled facet takes episode overlays");
    assert!(stored(&store, "shows").episodes_enabled);
}
