//! Library roots on a network share outside a scan: the health check and the
//! one-time cleanup of folders an old rename left.

use super::*;
use crate::error_reasons::fs_safety as reasons;
use scryer_disk::test_support::{ConnectRefusal, TestShare};

const FEATURE_FOLDER: &str = "Movies/Synthetic Feature (2001)";

async fn movie_app(share: &TestShare) -> (AppUseCase, User) {
    let (app, user, _) = bootstrap_movie_scan_app(
        &share.path("Movies"),
        Vec::new(),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    share.reset_calls();
    (app, user)
}

/// What the health check says of the movie root. The fixture's own series and
/// anime roots are local.
async fn root_findings(app: &AppUseCase) -> Vec<(String, Option<&'static str>)> {
    within_deadline("the health checks", app.run_health_checks())
        .await
        .into_iter()
        .filter(|result| {
            result.source == HealthCheckSource::RootFolder && !result.message.contains("/data/")
        })
        .map(|result| (result.message, result.reason.map(HealthCheckReason::as_str)))
        .collect()
}

#[tokio::test]
async fn the_health_check_tells_a_share_that_is_away_from_a_missing_root() {
    let share = TestShare::mount();
    share.put_folder(FEATURE_FOLDER);
    let (app, _user) = movie_app(&share).await;
    assert_eq!(root_findings(&app).await, Vec::new());

    share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
    let away = root_findings(&app).await;
    assert_eq!(away.len(), 1, "{away:?}");
    assert_eq!(away[0].1, Some(reasons::NETWORK_SHARE_UNREACHABLE));
    assert!(!away[0].0.contains("does not exist"), "{}", away[0].0);

    share.refuse_connections(None);
    assert_eq!(root_findings(&app).await, Vec::new());

    let empty = TestShare::mount();
    let (app, _user) = movie_app(&empty).await;
    let missing = root_findings(&app).await;
    assert_eq!(missing.len(), 1, "{missing:?}");
    assert_eq!(missing[0].1, None);
    assert!(missing[0].0.contains("does not exist"), "{}", missing[0].0);
}

/// The cleanup compares device numbers before it removes a folder. A share
/// gives none, so nothing on one is listed, removed or reported as failed.
#[tokio::test]
async fn the_leftover_folder_cleanup_leaves_a_network_share_alone() {
    let share = TestShare::mount();
    share.put_folder(FEATURE_FOLDER);
    share.put_folder("Movies/Synthetic Feature/Season 1");
    let (app, user) = movie_app(&share).await;
    create_movie_title_with_folder(
        &app,
        &user,
        "Synthetic Feature",
        &share.path(FEATURE_FOLDER),
    )
    .await;
    share.reset_calls();

    let report = within_deadline("the cleanup", app.remove_empty_duplicate_title_folders())
        .await
        .expect("the cleanup");

    assert_eq!(report.removed, Vec::<String>::new());
    assert_eq!(report.kept, Vec::<String>::new());
    assert_eq!(report.failed, Vec::<String>::new());
    assert_eq!(share.total_calls(), 0);
    assert_eq!(
        share.names("Movies/Synthetic Feature"),
        Some(vec!["Season 1".to_string()])
    );
}
