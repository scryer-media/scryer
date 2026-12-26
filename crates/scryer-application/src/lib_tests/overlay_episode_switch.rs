//! The per-library episode overlay switch: offered only for series and anime
//! libraries, refused while the instance has the facet turned off, and kept
//! when a change leaves it out. Also the library's episode template choice.

use super::facet_disabled_jobs::set_disabled_facets;
use super::overlay_settings_store::{
    SettingsOnlyOverlayStore, settings_only_overlays, settings_only_overlays_keeping_masters,
};
use super::*;
use crate::overlays::{
    OverlayTemplateShape, PosterOverlayLibraryConfig, PosterOverlayTemplate, reasons,
    template_digest,
};

fn library(id: &str, facet: MediaFacet) -> PosterOverlayLibraryConfig {
    PosterOverlayLibraryConfig {
        library_id: id.to_string(),
        library_name: format!("Fixture {id}"),
        facet: Ok(facet),
        enabled: false,
        episodes_enabled: false,
        template_id: None,
        episode_template_id: None,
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
        app.set_poster_overlay_library(&user, id, false, Some(true), None, None)
            .await
            .expect("series and anime libraries take episode overlays");
        let after = stored(&store, id);
        assert!(after.episodes_enabled, "{id} episode switch is on");
        assert!(!after.enabled, "{id} poster switch is untouched");
    }

    // A change that leaves the episode switch out keeps it.
    app.set_poster_overlay_library(&user, "shows", true, None, None, None)
        .await
        .expect("poster switch changes alone");
    let after = stored(&store, "shows");
    assert!(after.enabled);
    assert!(after.episodes_enabled, "left out keeps the episode switch");

    // Switching it off only clears the flag.
    app.set_poster_overlay_library(&user, "shows", true, Some(false), None, None)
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
        .set_poster_overlay_library(&user, "films", true, Some(true), None, None)
        .await
        .expect_err("a movie library has no episodes");
    assert_eq!(
        error.validation_reason(),
        Some(reasons::OverlayReason::EpisodeOverlaysFacetUnsupported.code())
    );
    assert_eq!(stored(&store, "films"), library("films", MediaFacet::Movie));

    // Turning it off, or leaving it out, is never refused.
    app.set_poster_overlay_library(&user, "films", true, Some(false), None, None)
        .await
        .expect("off is accepted for any library");
    assert!(stored(&store, "films").enabled);
}

#[tokio::test]
async fn episode_overlays_are_refused_while_the_facet_is_turned_off() {
    let (app, user, store) = app_with_libraries().await;
    set_disabled_facets(&app, &[MediaFacet::Anime]).await;
    let error = app
        .set_poster_overlay_library(&user, "cartoons", false, Some(true), None, None)
        .await
        .expect_err("a turned-off facet takes nothing new");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::FacetDisabled)
    );
    assert!(!stored(&store, "cartoons").episodes_enabled);

    // The series facet is still on, so the refusal above is the facet's.
    app.set_poster_overlay_library(&user, "shows", false, Some(true), None, None)
        .await
        .expect("an enabled facet takes episode overlays");
    assert!(stored(&store, "shows").episodes_enabled);
}

#[tokio::test]
async fn the_disk_estimate_is_the_baked_average_times_the_library_size() {
    use crate::overlays::{
        EPISODE_OVERLAY_BYTES_PER_EPISODE, OverlayDiskEstimateParts, OverlayDiskUsage,
        POSTER_OVERLAY_BYTES_PER_TITLE,
    };
    use std::sync::atomic::Ordering::SeqCst;

    let (app, user, store) = app_with_libraries().await;
    {
        let mut sizes = store.library_sizes.lock().expect("library sizes");
        sizes.insert("shows".into(), (12, 480));
        sizes.insert("films".into(), (30, 0));
    }
    let both = OverlayDiskEstimateParts {
        posters: true,
        episodes: true,
    };

    let shows = app
        .poster_overlay_disk_estimate(&user, "shows", both)
        .await
        .expect("estimate");
    assert_eq!(
        shows.posters,
        OverlayDiskUsage {
            items: 12,
            bytes: 12 * POSTER_OVERLAY_BYTES_PER_TITLE
        }
    );
    assert_eq!(
        shows.episodes,
        Some(OverlayDiskUsage {
            items: 480,
            bytes: 480 * EPISODE_OVERLAY_BYTES_PER_EPISODE
        })
    );
    assert_eq!(store.count_reads.load(SeqCst), 2);

    // A movie library takes no episode overlays: no episode count is read.
    let films = app
        .poster_overlay_disk_estimate(&user, "films", both)
        .await
        .expect("estimate");
    assert_eq!(films.posters.items, 30);
    assert_eq!(films.episodes, None);
    assert_eq!(store.count_reads.load(SeqCst), 3);

    // Only the parts asked for are read.
    let episodes_only = app
        .poster_overlay_disk_estimate(
            &user,
            "shows",
            OverlayDiskEstimateParts {
                posters: false,
                episodes: true,
            },
        )
        .await
        .expect("estimate");
    assert_eq!(episodes_only.posters, OverlayDiskUsage::default());
    assert_eq!(episodes_only.episodes.map(|usage| usage.items), Some(480));
    assert_eq!(store.count_reads.load(SeqCst), 4);

    let missing = app
        .poster_overlay_disk_estimate(&user, "nowhere", both)
        .await
        .expect_err("an unknown library has no estimate");
    assert!(
        matches!(
            missing,
            crate::AppError::NotFoundReason { reason, .. }
                if reason == crate::overlays::reasons::OverlayReason::LibraryNotFound.code()
        ),
        "{missing:?}"
    );
}

#[tokio::test]
async fn opening_the_master_status_reads_the_failures_and_never_walks_the_episodes() {
    use crate::overlays::{EpisodeMasterCountParts, EpisodeMasterLibraryCounts};
    use std::sync::atomic::Ordering::SeqCst;

    let (app, user, store) = app_with_libraries().await;
    for id in ["shows", "cartoons"] {
        app.set_poster_overlay_library(&user, id, false, Some(true), None, None)
            .await
            .expect("episode switch turns on");
    }
    *store.master_counts.lock().expect("master counts") = vec![EpisodeMasterLibraryCounts {
        library_id: "shows".into(),
        with_file: 40,
        ready: 30,
        failed: 0,
        pending: 5,
        top_failure_reason: None,
    }];
    *store.master_failures.lock().expect("master failures") = vec![
        (
            "shows".into(),
            "OVERLAY_EPISODE_STILL_UNAVAILABLE".into(),
            2,
        ),
        (
            "shows".into(),
            "OVERLAY_EPISODE_STILL_FETCH_FAILED".into(),
            3,
        ),
    ];

    // What the section shows when it opens: failures only.
    let opened = app
        .poster_overlay_episode_masters(
            &user,
            EpisodeMasterCountParts {
                episodes: false,
                failures: true,
            },
        )
        .await
        .expect("failures");
    assert_eq!(
        store.master_walks.load(SeqCst),
        0,
        "no episode walk on open"
    );
    assert_eq!(store.master_failure_reads.load(SeqCst), 1);
    let shows = opened
        .iter()
        .find(|row| row.library_id == "shows")
        .expect("shows");
    assert_eq!(shows.failed, 5);
    assert_eq!(
        shows.top_failure_reason.as_deref(),
        Some("OVERLAY_EPISODE_STILL_FETCH_FAILED")
    );
    assert_eq!(shows.with_file, 0);
    let cartoons = opened
        .iter()
        .find(|row| row.library_id == "cartoons")
        .expect("a switched-on library with no failures is listed");
    assert_eq!(
        (cartoons.failed, cartoons.top_failure_reason.as_deref()),
        (0, None)
    );
    assert!(opened.iter().all(|row| row.library_id != "films"));

    // The operator's count walks the episodes once and keeps the failures
    // from their own statement.
    let counted = app
        .poster_overlay_episode_masters(
            &user,
            EpisodeMasterCountParts {
                episodes: true,
                failures: true,
            },
        )
        .await
        .expect("counts");
    assert_eq!(store.master_walks.load(SeqCst), 1);
    let shows = counted
        .iter()
        .find(|row| row.library_id == "shows")
        .expect("shows");
    assert_eq!(
        (shows.with_file, shows.ready, shows.failed, shows.pending),
        (40, 30, 5, 5)
    );
}

fn template(id: &str, shape: OverlayTemplateShape) -> PosterOverlayTemplate {
    let now = chrono::Utc::now();
    PosterOverlayTemplate {
        id: id.into(),
        name: format!("Fixture {id}"),
        svg: "<svg/>".into(),
        content_hash: template_digest("<svg/>"),
        shape,
        countdown_style: crate::overlays::PosterCountdownStyle::default(),
        created_at: now,
        updated_at: now,
    }
}

#[tokio::test]
async fn a_library_chooses_an_episode_template_of_the_episode_shape_and_it_is_drawn_again() {
    let (app, user) = bootstrap();
    let store = Arc::new(SettingsOnlyOverlayStore::default());
    *store.libraries.lock().expect("libraries") = vec![
        library("films", MediaFacet::Movie),
        PosterOverlayLibraryConfig {
            episodes_enabled: true,
            ..library("shows", MediaFacet::Series)
        },
    ];
    *store.templates.lock().expect("templates") = vec![
        template("poster-look", OverlayTemplateShape::Poster),
        template("episode-look", OverlayTemplateShape::Episode),
    ];
    let overlays = settings_only_overlays_keeping_masters(store.clone());
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));
    let renders_asked = || {
        app.poster_overlays()
            .expect("overlays")
            .take_episode_master_request()
            .renders
    };

    app.set_poster_overlay_library(
        &user,
        "shows",
        false,
        None,
        None,
        Some(Some("episode-look")),
    )
    .await
    .expect("an episode template is chosen");
    let after = stored(&store, "shows");
    assert_eq!(after.episode_template_id.as_deref(), Some("episode-look"));
    assert!(after.episodes_enabled && after.template_id.is_none());
    assert!(renders_asked(), "the episodes are drawn with it");

    // The same choice again changes nothing and asks for nothing.
    app.set_poster_overlay_library(
        &user,
        "shows",
        false,
        None,
        None,
        Some(Some("episode-look")),
    )
    .await
    .expect("the same choice");
    assert!(!renders_asked());

    // Leaving it out keeps it.
    app.set_poster_overlay_library(&user, "shows", true, None, None, None)
        .await
        .expect("poster switch alone");
    assert_eq!(
        stored(&store, "shows").episode_template_id.as_deref(),
        Some("episode-look")
    );
    assert!(!renders_asked());

    // A template of the other shape is refused either way round.
    for (poster, episode) in [
        (None, Some(Some("poster-look"))),
        (Some("episode-look"), None),
    ] {
        let error = app
            .set_poster_overlay_library(&user, "shows", true, None, poster, episode)
            .await
            .expect_err("the shape must match the use");
        assert_eq!(
            error.validation_reason(),
            Some(reasons::OverlayReason::TemplateShapeMismatch.code())
        );
    }
    let after = stored(&store, "shows");
    assert_eq!(after.episode_template_id.as_deref(), Some("episode-look"));
    assert_eq!(after.template_id, None);

    // A movie library takes no episode template.
    let error = app
        .set_poster_overlay_library(
            &user,
            "films",
            false,
            None,
            None,
            Some(Some("episode-look")),
        )
        .await
        .expect_err("a movie library has no episodes");
    assert_eq!(
        error.validation_reason(),
        Some(reasons::OverlayReason::EpisodeOverlaysFacetUnsupported.code())
    );
    assert_eq!(stored(&store, "films").episode_template_id, None);

    // Null returns the library to the default episode template.
    app.set_poster_overlay_library(&user, "shows", true, None, None, Some(None))
        .await
        .expect("back to the default");
    assert_eq!(stored(&store, "shows").episode_template_id, None);
    assert!(renders_asked());

    // Naming the default episode template is the same choice as null: the
    // library row names none, and nothing is drawn again.
    app.set_poster_overlay_library(
        &user,
        "shows",
        true,
        None,
        None,
        Some(Some(crate::overlays::DEFAULT_EPISODE_TEMPLATE_ID)),
    )
    .await
    .expect("the default by name");
    assert_eq!(stored(&store, "shows").episode_template_id, None);
    assert!(!renders_asked());
    app.set_poster_overlay_library(&user, "shows", true, None, None, Some(Some("episode-look")))
        .await
        .expect("an episode template is chosen");
    app.set_poster_overlay_library(
        &user,
        "shows",
        true,
        None,
        None,
        Some(Some(crate::overlays::DEFAULT_EPISODE_TEMPLATE_ID)),
    )
    .await
    .expect("the default by name");
    assert_eq!(stored(&store, "shows").episode_template_id, None);
}

fn disabled_facets(facets: Vec<MediaFacet>) -> crate::UpdateGeneralSettings {
    crate::UpdateGeneralSettings {
        api_explorer_enabled: None,
        experimental_features_enabled: None,
        disabled_facets: Some(facets),
        hidden_subsystems: None,
        personalized_discovery_enabled: None,
        discovery_country: None,
        srrdb_filename_recovery_enabled: None,
        thediscdb_lookup_enabled: None,
        adult_content_allowed: None,
        local_network_announce_enabled: None,
        keep_history_forever: None,
        history_retention_days: None,
        image_cache_max_size_mb: None,
        plugin_http_ca_bundle_pem: None,
    }
}

/// A facet turned off asks for one library-wide overlay pass, which gives
/// its titles their originals back; turning one back on asks for none.
#[tokio::test]
async fn turning_a_facet_off_asks_for_a_library_wide_overlay_pass() {
    let (app, user, _store) = app_with_libraries().await;
    let queued = || {
        app.poster_overlays()
            .expect("overlays")
            .pass_progress()
            .queued
    };
    assert!(!queued());

    app.update_general_settings(&user, disabled_facets(vec![MediaFacet::Anime]))
        .await
        .expect("the facet goes off");
    assert!(queued());

    let (app, user, _store) = app_with_libraries().await;
    set_disabled_facets(&app, &[MediaFacet::Anime]).await;
    app.update_general_settings(&user, disabled_facets(Vec::new()))
        .await
        .expect("the facet comes back on");
    assert!(
        !app.poster_overlays()
            .expect("overlays")
            .pass_progress()
            .queued
    );
}

/// A library whose facet this version cannot read is worked on by nothing:
/// its overlays can be switched off, but not on.
#[tokio::test]
async fn overlays_cannot_be_switched_on_for_a_library_with_an_unreadable_facet() {
    let (app, user, store) = app_with_libraries().await;
    let mut unreadable = library("ashen", MediaFacet::Movie);
    unreadable.facet = Err(scryer_domain::UnreadableFacet);
    store.libraries.lock().expect("libraries").push(unreadable);

    let error = app
        .set_poster_overlay_library(&user, "ashen", true, None, None, None)
        .await
        .expect_err("nothing new is done for it");
    assert!(matches!(
        error,
        AppError::NotFoundReason { reason, .. } if reason == reasons::OverlayReason::LibraryNotFound.code()
    ));
    assert!(!stored(&store, "ashen").enabled);

    for library in store.libraries.lock().expect("libraries").iter_mut() {
        library.enabled |= library.library_id == "ashen";
    }
    app.set_poster_overlay_library(&user, "ashen", false, None, None, None)
        .await
        .expect("off is always accepted");
    assert!(!stored(&store, "ashen").enabled);
}
