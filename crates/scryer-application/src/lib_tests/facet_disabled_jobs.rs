use super::*;

pub(super) async fn set_disabled_facets(app: &AppUseCase, facets: &[MediaFacet]) {
    let facets = facets.iter().map(MediaFacet::as_str).collect::<Vec<_>>();
    app.services
        .config
        .settings
        .upsert_setting_json(
            crate::SETTINGS_SCOPE_SYSTEM,
            crate::DISABLED_FACETS_KEY,
            None,
            serde_json::to_string(&facets).expect("serialize the disabled facets"),
            "test",
            None,
        )
        .await
        .expect("store the disabled facets");
}

/// While a facet is turned off for the instance, its scheduled refresh ticks
/// record no job run and start no scan, and a manual refresh or scan of it is
/// refused with a reason the client can act on. Turning it back on lets the
/// same scheduled tick record a run again.
#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn a_disabled_facet_runs_no_scheduled_refresh_and_refuses_manual_scans() {
    let (mut app, user) = bootstrap_with_scan_unmatched_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );
    let jobs = Arc::new(RecordingJobRunRepo::default());
    app.services.events.job_runs = jobs.clone();
    app.complete_setup(&user).await.expect("complete setup");
    set_disabled_facets(&app, &[MediaFacet::Anime]).await;

    for trigger in [
        crate::JobTriggerSource::ScheduledStartup,
        crate::JobTriggerSource::ScheduledInterval,
    ] {
        app.run_scheduled_job_now(crate::JobKey::BackgroundLibraryRefreshAnime, trigger)
            .await
            .expect("a scheduled tick of a disabled facet is skipped quietly");
    }
    assert!(jobs.runs.lock().await.is_empty(), "no job run is recorded");
    assert!(
        app.active_library_scan_sessions().await.is_empty(),
        "no scan is started"
    );

    for key in [
        crate::JobKey::BackgroundLibraryRefreshAnime,
        crate::JobKey::LibraryScanAnime,
    ] {
        let error = app
            .trigger_job(&user, key)
            .await
            .expect_err("a manual job of a disabled facet is refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SettingsReason::parse),
            Some(crate::SettingsReason::FacetDisabled)
        );
    }
    let error = app
        .trigger_library_scan(&user, MediaFacet::Anime)
        .await
        .expect_err("a manual scan of a disabled facet is refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::FacetDisabled)
    );
    assert!(jobs.runs.lock().await.is_empty(), "no job run is recorded");

    // The same tick records a run once the facet is on again, so the
    // assertions above are not satisfied by a tick that never records one.
    set_disabled_facets(&app, &[]).await;
    let _ = app
        .run_scheduled_job_now(
            crate::JobKey::BackgroundLibraryRefreshAnime,
            crate::JobTriggerSource::ScheduledInterval,
        )
        .await;
    assert!(
        !jobs.runs.lock().await.is_empty(),
        "an enabled facet's scheduled refresh records a run"
    );
}
