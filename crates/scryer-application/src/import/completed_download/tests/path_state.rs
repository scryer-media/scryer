use super::*;

#[tokio::test]
async fn completed_download_rechecks_a_path_that_arrives_after_the_grace_window() {
    let directory = tempfile::tempdir().expect("temporary sync root");
    let late_path = directory.path().join("synced-download");
    let release = "Paper.Lantern.2012.1080p.WEB-DL";
    let completed = build_completed_download(release, &late_path.to_string_lossy(), Some("movie"));
    let app = build_app_with_download_client(
        vec![build_title("title-1", "Paper Lantern", MediaFacet::Movie)],
        vec![],
        vec![],
        vec![],
        test_download_client_with_completed(completed),
    );
    let mut tracked = build_tracked_download("title-1", "movie", release);
    tracked.path_missing_since =
        Some(Utc::now() - Duration::minutes(COMPLETED_PATH_GRACE_PERIOD_MINUTES + 1));

    check(&app, &mut tracked).await;
    assert_eq!(tracked.state, TrackedDownloadState::Downloading);
    assert!(tracked.import_retry_deferred(Utc::now()));
    std::fs::create_dir(&late_path).expect("sync directory arrives");
    std::fs::write(late_path.join(format!("{release}.mkv")), b"synthetic video")
        .expect("sync video arrives");

    check(&app, &mut tracked).await;
    assert_eq!(tracked.state, TrackedDownloadState::Downloading);
    tracked
        .import_execution_retry
        .as_mut()
        .expect("missing-path retry")
        .next_retry_at = Utc::now() - Duration::seconds(1);
    check(&app, &mut tracked).await;
    assert_eq!(tracked.state, TrackedDownloadState::ImportPending);
    assert!(tracked.path_missing_since.is_none());
}

#[test]
fn completed_download_path_keeps_retrying_after_the_grace_window() {
    let mut td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    let missing_dir = std::env::temp_dir().join(format!("scryer-missing-path-{}", Id::new().0));
    let completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        missing_dir.to_string_lossy().as_ref(),
        Some("movie"),
    );
    let now = Utc::now();

    assert_eq!(
        evaluate_completed_download_path(&mut td, &completed, now),
        CompletedDownloadPathState::Retry
    );
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec![PATH_WAITING_MESSAGE.to_string()]
    );
    assert_eq!(td.path_missing_since, Some(now));

    assert_eq!(
        evaluate_completed_download_path(
            &mut td,
            &completed,
            now + Duration::minutes(COMPLETED_PATH_GRACE_PERIOD_MINUTES + 1),
        ),
        CompletedDownloadPathState::RetryAfterGrace
    );
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec![PATH_BLOCKED_MESSAGE.to_string()]
    );
    assert!(
        td.import_retry_deferred(now + Duration::minutes(COMPLETED_PATH_GRACE_PERIOD_MINUTES + 1))
    );
}

#[tokio::test]
async fn completed_availability_retry_resumes_after_restart_without_reopening_manual_blocks() {
    let directory = tempfile::tempdir().expect("temporary sync root");
    let release = "Paper.Lantern.2012.1080p.WEB-DL";
    std::fs::write(
        directory.path().join(format!("{release}.mkv")),
        b"synthetic video",
    )
    .expect("synced video");
    let completed =
        build_completed_download(release, &directory.path().to_string_lossy(), Some("movie"));
    let submissions = Arc::new(TestDownloadSubmissionRepo::default());
    let app = build_app_with_download_client_configs_and_submissions(
        vec![build_title("title-1", "Paper Lantern", MediaFacet::Movie)],
        vec![],
        vec![],
        vec![],
        test_download_client_with_completed(completed),
        Arc::new(NullDownloadClientConfigRepository),
        submissions.clone(),
    );
    for persisted_state in ["downloading", "import_pending", "import_blocked"] {
        let original = build_tracked_download("title-1", "movie", release);
        submissions
            .record_identity_tracked_state_for_download(
                Some(&original.download_id),
                &DownloadSubmissionIdentity::default(),
                None,
                persisted_state,
                Some(crate::tracked_downloads::ImportBlockedReason::ManualMappingRequired.as_str()),
                None,
            )
            .await
            .expect("persist pre-restart state");
        let mut restored =
            crate::tracked_downloads::TrackedDownloadService::build_new_tracked_download(
                &app,
                original.download_id,
                original.id,
                original.client_item,
            )
            .await;
        check(&app, &mut restored).await;
        let expected = if persisted_state == "import_blocked" {
            TrackedDownloadState::ImportBlocked
        } else {
            TrackedDownloadState::ImportPending
        };
        assert_eq!(restored.state, expected, "{persisted_state}");
    }
}

async fn import_rejected_reasons(app: &AppUseCase) -> Vec<Option<String>> {
    app.services
        .events
        .domain_events
        .list(&scryer_domain::DomainEventFilter {
            event_types: Some(vec![scryer_domain::DomainEventType::ImportRejected]),
            title_id: None,
            facet: None,
            stream_id: None,
            media_request_ids: None,
            after_sequence: Some(0),
            before_sequence: None,
            limit: 100,
        })
        .await
        .expect("list domain events")
        .into_iter()
        .map(|event| match event.payload {
            scryer_domain::DomainEventPayload::ImportRejected(data) => data.reason,
            other => panic!("unexpected payload {other:?}"),
        })
        .collect()
}

#[tokio::test]
async fn completed_path_outliving_its_grace_window_notifies_the_operator_once() {
    let directory = tempfile::tempdir().expect("temporary sync root");
    let late_path = directory.path().join("synced-download");
    let release = "Paper.Lantern.2012.1080p.WEB-DL";
    let completed = build_completed_download(release, &late_path.to_string_lossy(), Some("movie"));
    let app = build_app_with_download_client(
        vec![build_title("title-1", "Paper Lantern", MediaFacet::Movie)],
        vec![],
        vec![],
        vec![],
        test_download_client_with_completed(completed),
    );
    let mut tracked = build_tracked_download("title-1", "movie", release);
    tracked.path_missing_since =
        Some(Utc::now() - Duration::minutes(COMPLETED_PATH_GRACE_PERIOD_MINUTES + 1));

    check(&app, &mut tracked).await;
    assert_eq!(tracked.state, TrackedDownloadState::Downloading);
    assert!(tracked.import_retry_deferred(Utc::now()));
    assert!(tracked.notified_manual_interaction);
    assert_eq!(
        import_rejected_reasons(&app).await,
        vec![Some(PATH_BLOCKED_MESSAGE.to_string())]
    );

    // Later automatic re-checks that still find no path stay quiet.
    for _ in 0..2 {
        tracked
            .import_execution_retry
            .as_mut()
            .expect("missing-path retry")
            .next_retry_at = Utc::now() - Duration::seconds(1);
        check(&app, &mut tracked).await;
        assert_eq!(tracked.state, TrackedDownloadState::Downloading);
        assert!(tracked.import_retry_deferred(Utc::now()));
    }
    assert_eq!(import_rejected_reasons(&app).await.len(), 1);

    std::fs::create_dir(&late_path).expect("sync directory arrives");
    std::fs::write(late_path.join(format!("{release}.mkv")), b"synthetic video")
        .expect("sync video arrives");
    tracked
        .import_execution_retry
        .as_mut()
        .expect("missing-path retry")
        .next_retry_at = Utc::now() - Duration::seconds(1);
    check(&app, &mut tracked).await;
    assert_eq!(tracked.state, TrackedDownloadState::ImportPending);
    assert!(tracked.path_missing_since.is_none());
    assert_eq!(import_rejected_reasons(&app).await.len(), 1);
}

#[tokio::test]
async fn rebuilt_download_with_a_missing_completed_path_restarts_its_grace_window() {
    let directory = tempfile::tempdir().expect("temporary sync root");
    let missing_path = directory.path().join("not-synced-yet");
    let release = "Paper.Lantern.2012.1080p.WEB-DL";
    let completed =
        build_completed_download(release, &missing_path.to_string_lossy(), Some("movie"));
    let submissions = Arc::new(TestDownloadSubmissionRepo::default());
    let app = build_app_with_download_client_configs_and_submissions(
        vec![build_title("title-1", "Paper Lantern", MediaFacet::Movie)],
        vec![],
        vec![],
        vec![],
        test_download_client_with_completed(completed),
        Arc::new(NullDownloadClientConfigRepository),
        submissions.clone(),
    );
    let original = build_tracked_download("title-1", "movie", release);
    submissions
        .record_identity_tracked_state_for_download(
            Some(&original.download_id),
            &DownloadSubmissionIdentity::default(),
            None,
            "downloading",
            None,
            None,
        )
        .await
        .expect("persist pre-restart state");
    let mut restored =
        crate::tracked_downloads::TrackedDownloadService::build_new_tracked_download(
            &app,
            original.download_id,
            original.id,
            original.client_item,
        )
        .await;
    assert!(restored.path_missing_since.is_none());

    // The missing-path clock is in memory only, so the rebuilt row starts a
    // fresh grace window rather than resuming the pre-restart wait.
    check(&app, &mut restored).await;
    assert_eq!(restored.state, TrackedDownloadState::Downloading);
    assert!(restored.path_missing_since.is_some());
    assert!(restored.import_execution_retry.is_none());
    assert_eq!(
        crate::tracked_downloads::status_texts(&restored.status_messages),
        vec![PATH_WAITING_MESSAGE.to_string()]
    );
    assert!(import_rejected_reasons(&app).await.is_empty());

    restored.path_missing_since =
        Some(Utc::now() - Duration::minutes(COMPLETED_PATH_GRACE_PERIOD_MINUTES + 1));
    check(&app, &mut restored).await;
    assert_eq!(restored.state, TrackedDownloadState::Downloading);
    assert!(restored.import_retry_deferred(Utc::now()));
    assert_eq!(
        import_rejected_reasons(&app).await,
        vec![Some(PATH_BLOCKED_MESSAGE.to_string())]
    );

    restored
        .import_execution_retry
        .as_mut()
        .expect("missing-path retry")
        .next_retry_at = Utc::now() - Duration::seconds(1);
    check(&app, &mut restored).await;
    assert!(restored.import_retry_deferred(Utc::now()));
    assert_eq!(import_rejected_reasons(&app).await.len(), 1);
}

#[test]
fn completed_download_path_ready_clears_waiting_state_when_path_appears() {
    let mut td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    td.path_missing_since = Some(Utc::now() - Duration::minutes(5));
    td.status = TrackedDownloadStatus::Warning;
    td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
        crate::tracked_downloads::TrackedStatusMessageKind::PathWaiting(Some(
            scryer_domain::ImportSourceFault::Missing,
        )),
        "rewritten waiting explanation",
    )];

    let existing_dir = std::env::temp_dir().join(format!("scryer-path-ready-{}", Id::new().0));
    std::fs::create_dir_all(&existing_dir).expect("create temp dir");
    let completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        existing_dir.to_string_lossy().as_ref(),
        Some("movie"),
    );

    assert_eq!(
        evaluate_completed_download_path(&mut td, &completed, Utc::now()),
        CompletedDownloadPathState::Ready
    );
    assert!(td.path_missing_since.is_none());
    assert!(td.status_messages.is_empty());
    assert_eq!(td.status, TrackedDownloadStatus::Ok);

    std::fs::remove_dir_all(&existing_dir).expect("remove temp dir");
}

#[test]
fn completed_download_path_blocks_immediately_for_url_sources() {
    let mut td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    let completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        "https://nzbdav.example/remote/completed-symlinks/Paper.Lantern.2012.1080p",
        Some("movie"),
    );

    assert_eq!(
        evaluate_completed_download_path(&mut td, &completed, Utc::now()),
        CompletedDownloadPathState::Blocked
    );
    assert!(td.path_missing_since.is_none());
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec![PATH_URL_UNSUPPORTED_MESSAGE.to_string()]
    );
}

/// A finished download on a network share that cannot be read.
mod on_a_share {
    use super::*;
    use crate::disk::test_support::{
        CallRefusal, ConnectRefusal, LostAnswer, ShareCall, TestShare,
    };
    use crate::tracked_downloads::{ImportBlockedReason, TrackedStatusMessageKind};
    use scryer_domain::ImportSourceFault as Fault;

    const RELEASE: &str = "Paper.Lantern.2012.1080p.WEB-DL";

    struct ShareJob {
        share: TestShare,
        app: AppUseCase,
        tracked: TrackedDownload,
    }

    impl ShareJob {
        fn new() -> Self {
            Self::reported_at(RELEASE)
        }

        /// The share holds the release; the client reports it at `folder`.
        fn reported_at(folder: &str) -> Self {
            let share = TestShare::mount();
            share.put_file(
                &format!("downloads/{RELEASE}/{RELEASE}.mkv"),
                b"synthetic video",
            );
            let completed = build_completed_download(
                RELEASE,
                &share.path(&format!("downloads/{folder}")).to_string_lossy(),
                Some("movie"),
            );
            let app = build_app_with_download_client(
                vec![build_title("title-1", "Paper Lantern", MediaFacet::Movie)],
                vec![],
                vec![],
                vec![],
                test_download_client_with_completed(completed),
            );
            Self {
                share,
                app,
                tracked: build_tracked_download("title-1", "movie", RELEASE),
            }
        }

        async fn check(&mut self) {
            tokio::time::timeout(
                std::time::Duration::from_secs(120),
                check(&self.app, &mut self.tracked),
            )
            .await
            .expect("the check answers");
        }
    }

    /// Asserts the download stopped for `fault`: blocked, the reason ready to
    /// be stored, one attention event, and later passes that read nothing.
    async fn assert_stopped(job: &mut ShareJob, fault: Fault) {
        job.check().await;
        assert_eq!(
            job.tracked.state,
            TrackedDownloadState::ImportBlocked,
            "{fault:?}"
        );
        assert_eq!(job.tracked.import_retry_at(), None, "{fault:?}");
        assert!(job.tracked.path_missing_since.is_none(), "{fault:?}");
        assert_eq!(job.tracked.source_fault(), Some(fault));
        assert_eq!(
            ImportBlockedReason::after_import(&job.tracked).as_str(),
            fault.code()
        );
        let sentence = crate::import_source_fault_sentence(fault).to_string();
        assert_eq!(
            import_rejected_reasons(&job.app).await,
            [Some(sentence.clone())]
        );
        let calls = job.share.total_calls();
        for _ in 0..3 {
            job.check().await;
        }
        assert_eq!(job.share.total_calls(), calls, "{fault:?} read again");
        assert_eq!(import_rejected_reasons(&job.app).await, [Some(sentence)]);
    }

    /// Asserts the download follows the usual path retries, carrying `fault`:
    /// waiting inside the grace window, then re-checked every five minutes.
    async fn assert_keeps_retrying(job: &mut ShareJob, fault: Option<Fault>) {
        job.check().await;
        assert_eq!(
            job.tracked.state,
            TrackedDownloadState::Downloading,
            "{fault:?}"
        );
        assert_eq!(
            job.tracked.status_messages[0].kind,
            TrackedStatusMessageKind::PathWaiting(fault)
        );
        assert_eq!(
            crate::tracked_downloads::status_texts(&job.tracked.status_messages),
            [PATH_WAITING_MESSAGE.to_string()]
        );

        job.tracked.path_missing_since =
            Some(Utc::now() - Duration::minutes(COMPLETED_PATH_GRACE_PERIOD_MINUTES + 1));
        job.check().await;
        assert_eq!(
            job.tracked.state,
            TrackedDownloadState::Downloading,
            "{fault:?}"
        );
        assert_eq!(
            job.tracked.status_messages[0].kind,
            TrackedStatusMessageKind::PathUnavailable(fault)
        );
        assert!(job.tracked.import_retry_at().is_some(), "{fault:?}");
    }

    #[tokio::test]
    async fn a_cause_only_the_operator_can_change_stops_the_import_at_once() {
        for (refusal, fault) in [
            (ConnectRefusal::SignInRefused, Fault::SignInRefused),
            (ConnectRefusal::ShareNotFound, Fault::ShareNotFound),
        ] {
            let mut job = ShareJob::new();
            job.share.refuse_connections(Some(refusal));
            assert_stopped(&mut job, fault).await;
        }
        let mut job = ShareJob::new();
        job.share
            .refuse(ShareCall::Stat, Some(CallRefusal::AccessDenied));
        assert_stopped(&mut job, Fault::AccessDenied).await;
    }

    #[tokio::test]
    async fn a_cause_that_can_clear_keeps_the_usual_retries() {
        for (refusal, fault) in [
            (ConnectRefusal::ConnectionRefused, Fault::ConnectionRefused),
            (ConnectRefusal::HostUnreachable, Fault::HostUnreachable),
            (ConnectRefusal::TimedOut, Fault::TimedOut),
        ] {
            let mut job = ShareJob::new();
            job.share.refuse_connections(Some(refusal));
            assert_keeps_retrying(&mut job, Some(fault)).await;

            job.share.refuse_connections(None);
            job.tracked
                .import_execution_retry
                .as_mut()
                .expect("a scheduled re-check")
                .next_retry_at = Utc::now() - Duration::seconds(1);
            job.check().await;
            assert_eq!(
                job.tracked.state,
                TrackedDownloadState::ImportPending,
                "{fault:?}"
            );
            assert_eq!(job.tracked.source_fault(), None);
        }
    }

    #[tokio::test]
    async fn a_lost_connection_keeps_the_usual_retries() {
        let mut job = ShareJob::new();
        job.share.reset_calls();
        for call in 1..=4 {
            job.share.lose_connection_at(call, LostAnswer::BeforeItRan);
        }
        assert_keeps_retrying(&mut job, Some(Fault::ConnectionLost)).await;
    }

    #[tokio::test]
    async fn a_missing_download_and_a_share_that_is_not_connected_keep_the_usual_retries() {
        let mut job = ShareJob::reported_at("absent");
        assert_keeps_retrying(&mut job, Some(Fault::Missing)).await;

        let ShareJob {
            share,
            app,
            mut tracked,
        } = ShareJob::new();
        drop(share);
        tokio::time::timeout(
            std::time::Duration::from_secs(120),
            check(&app, &mut tracked),
        )
        .await
        .expect("the check answers");
        assert_eq!(tracked.state, TrackedDownloadState::Downloading);
        assert_eq!(tracked.source_fault(), Some(Fault::ShareNotConnected));
        assert!(!tracked.source_fault().expect("a fault").needs_operator());
    }
}

#[test]
fn a_folder_other_downloads_share_blocks_the_import_with_its_cause() {
    let folder = tempfile::tempdir().expect("category folder");
    std::fs::write(folder.path().join("neighbour.mkv"), b"synthetic").expect("neighbour");
    let mut td = build_tracked_download("title-1", "series", "Synthetic.Show.S01E01-GRP");
    let mut completed = build_completed_download(
        "Synthetic.Show.S01E01-GRP",
        folder.path().to_string_lossy().as_ref(),
        Some("series"),
    );
    completed.content = scryer_domain::DownloadContent::Shared;

    assert_eq!(
        evaluate_completed_download_path(&mut td, &completed, Utc::now()),
        CompletedDownloadPathState::Refused(scryer_domain::ImportSourceFault::FolderShared)
    );
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
}

#[test]
fn a_download_whose_files_are_not_named_yet_is_tried_again() {
    let folder = tempfile::tempdir().expect("category folder");
    let mut td = build_tracked_download("title-1", "series", "Synthetic.Show.S01E01-GRP");
    let mut completed = build_completed_download(
        "Synthetic.Show.S01E01-GRP",
        folder.path().to_string_lossy().as_ref(),
        Some("series"),
    );
    completed.content = scryer_domain::DownloadContent::Unsettled;
    let now = Utc::now();

    assert_eq!(
        evaluate_completed_download_path(&mut td, &completed, now),
        CompletedDownloadPathState::Retry
    );
    completed.content = scryer_domain::DownloadContent::Files {
        paths: vec!["one.mkv".to_string()],
    };
    assert_eq!(
        evaluate_completed_download_path(&mut td, &completed, now),
        CompletedDownloadPathState::Ready
    );
    assert!(td.status_messages.is_empty());
}
