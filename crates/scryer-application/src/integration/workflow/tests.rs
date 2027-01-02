#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::{
        DownloadImportActions, DownloadQueueBucket, TrackedDownloadBackgroundWorkKind,
        TrackedDownloadWorkDrain, apply_import_record_to_queue_item,
        apply_submission_to_queue_item, apply_tracked_download_activity_projection,
        apply_tracked_download_queue_metadata, automatic_import_stopped_by_block,
        build_download_queue_status_detail,
        canonicalize_download_queue_item_clients, classify_download_queue_item,
        collect_download_client_filter_options, dedupe_download_queue_items,
        derive_download_queue_display_state, derive_download_queue_import_actions,
        download_queue_item_allows_manual_import, download_queue_item_allows_retry_import_now,
        derive_indexer_base_url_from_config_fields, download_queue_client_filter_key,
        import_record_result_overlay, normalize_indexer_config_json,
        prepare_next_tracked_download_background_work_dispatch,
        prepare_tracked_download_background_work_dispatch, source_provider_label,
        synthetic_tracked_snapshot_queue_item, tracked_download_queue_snapshot,
    };
    use crate::DownloadDisplayState;
    use crate::{DownloadSubmission, DownloadSubmissionPurpose};
    use chrono::{Duration, Utc};
    use scryer_domain::{
        ConfigFieldDef, ConfigFieldOption, ConfigFieldRole, ConfigFieldType,
        ConfigFieldValueSource, DownloadClientConfig, DownloadClientStatus, DownloadQueueItem,
        DownloadQueueState, ImportRecord, ImportStatus, ImportTransferPhase, ImportType,
        TitleMatchType, TrackedDownloadState, TrackedDownloadStatus,
    };
    use std::collections::BTreeMap;

    #[test]
    fn fixed_endpoint_indexer_without_config_fields_has_no_derived_base_url() {
        assert_eq!(
            derive_indexer_base_url_from_config_fields(&[], Some("{}"))
                .expect("configless indexer is valid"),
            ""
        );
    }

    #[test]
    fn selected_indexer_option_fills_only_missing_config_values() {
        let fields = vec![
            ConfigFieldDef {
                key: "profile_id".to_string(),
                label: "Known Provider".to_string(),
                field_type: ConfigFieldType::Select,
                required: true,
                default_value: Some("custom".to_string()),
                value_source: ConfigFieldValueSource::User,
                role: None,
                host_binding: None,
                options: vec![ConfigFieldOption {
                    value: "known".to_string(),
                    label: "Known".to_string(),
                    config_overrides: BTreeMap::from([
                        (
                            "base_url".to_string(),
                            "https://api.example.test".to_string(),
                        ),
                        ("api_path".to_string(), "/api".to_string()),
                        ("request_interval_ms".to_string(), "2000".to_string()),
                    ]),
                }],
                help_text: None,
                ..Default::default()
            },
            ConfigFieldDef {
                key: "base_url".to_string(),
                label: "Base URL".to_string(),
                field_type: ConfigFieldType::String,
                required: false,
                default_value: None,
                value_source: ConfigFieldValueSource::User,
                role: Some(ConfigFieldRole::ConnectionUrl),
                host_binding: None,
                options: vec![],
                help_text: None,
                ..Default::default()
            },
            ConfigFieldDef {
                key: "api_path".to_string(),
                label: "API Path".to_string(),
                field_type: ConfigFieldType::String,
                required: false,
                default_value: Some("/default".to_string()),
                value_source: ConfigFieldValueSource::User,
                role: None,
                host_binding: None,
                options: vec![],
                help_text: None,
                ..Default::default()
            },
            ConfigFieldDef {
                key: "request_interval_ms".to_string(),
                label: "Request Interval".to_string(),
                field_type: ConfigFieldType::Number,
                required: false,
                default_value: Some("1000".to_string()),
                value_source: ConfigFieldValueSource::User,
                role: None,
                host_binding: None,
                options: vec![],
                help_text: None,
                ..Default::default()
            },
        ];

        let normalized = normalize_indexer_config_json(
            &fields,
            Some(r#"{"profile_id":"known","request_interval_ms":"750"}"#),
            Some(r#"{"api_path":"/persisted"}"#),
        )
        .expect("selected option should normalize");
        let config: serde_json::Value = serde_json::from_str(&normalized).expect("normalized JSON");

        assert_eq!(config["base_url"], "https://api.example.test");
        assert_eq!(config["api_path"], "/persisted");
        assert_eq!(config["request_interval_ms"], "750");

        let error =
            normalize_indexer_config_json(&fields, Some(r#"{"profile_id":"custom"}"#), None)
                .expect_err("custom selection requires an explicit connection URL");
        assert!(error.to_string().contains("Base URL is required"));
    }

    #[test]
    fn info_fields_are_never_saved_defaulted_or_required() {
        let fields = vec![
            ConfigFieldDef {
                key: "base_url".to_string(),
                label: "Base URL".to_string(),
                field_type: ConfigFieldType::String,
                required: true,
                role: Some(ConfigFieldRole::ConnectionUrl),
                ..Default::default()
            },
            ConfigFieldDef {
                key: "info_activity".to_string(),
                label: "Account Inactivity".to_string(),
                field_type: ConfigFieldType::Info,
                // A malformed static declaration still cannot make guidance
                // take a value.
                required: true,
                default_value: Some("guidance".to_string()),
                help_text: Some("Accounts idle for a while are removed.".to_string()),
                ..Default::default()
            },
        ];

        let normalized = normalize_indexer_config_json(
            &fields,
            Some(r#"{"base_url":"https://tracker.example","info_activity":"typed"}"#),
            Some(r#"{"info_activity":"stored"}"#),
        )
        .expect("guidance never blocks a save");
        let config: serde_json::Value = serde_json::from_str(&normalized).expect("normalized JSON");

        assert_eq!(config["base_url"], "https://tracker.example");
        assert!(config.get("info_activity").is_none(), "{config}");
    }

    fn item(id: &str, state: DownloadQueueState) -> DownloadQueueItem {
        DownloadQueueItem { post_processing_stage: None, client_job_protocol: None, downloaded_bytes: None,
            supports_pause: true,
            supports_resume: true,
            id: id.to_string(),
            title_id: None,
            episode_id: None,
            title_name: "Example".to_string(),
            facet: None,
            category: None,
            client_id: "client-1".to_string(),
            client_name: "Weaver".to_string(),
            client_type: "weaver".to_string(),
            state,
            progress_percent: 100,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            size_bytes: Some(100),
            remaining_seconds: None,
            queued_at: Some(Utc::now().timestamp_millis().to_string()),
            last_updated_at: Some(Utc::now().timestamp_millis().to_string()),
            attention_required: false,
            attention_reason_code: None,
            attention_reason: None,
            download_client_item_id: id.to_string(),
            download_id: None,
            import_status: None,
            import_type: None,
            import_error_code: None,
            import_error_message: None,
            imported_at: None,
            delete_status: None,
            delete_error_message: None,
            source_provider: None,
            is_scryer_origin: true,
            tracked_state: None,
            tracked_status: None,
            tracked_status_messages: Vec::new(),
            tracked_match_type: None,
            tracked_import_retry_at: None,
            seeding: None,
            attention_declared_extent: None,
            attention_source_fault: None,
        }
    }

    /// A job the client still lists as downloading reads as post-processing
    /// by the stage the client reports, never by words in its reason.
    #[test]
    fn a_reported_stage_decides_post_processing_not_the_reason_text() {
        let mut staged = item("staged", DownloadQueueState::Downloading);
        staged.post_processing_stage =
            Some(scryer_domain::DownloadPostProcessingStage::Unpacking);
        assert_eq!(
            derive_download_queue_display_state(&staged),
            DownloadDisplayState::PostProcessing,
        );

        let mut worded = item("worded", DownloadQueueState::Downloading);
        worded.attention_reason = Some("UNPACKING".to_string());
        assert_eq!(
            derive_download_queue_display_state(&worded),
            DownloadDisplayState::Downloading,
        );

        let mut queued = item("queued", DownloadQueueState::Queued);
        queued.post_processing_stage =
            Some(scryer_domain::DownloadPostProcessingStage::Moving);
        assert_eq!(
            derive_download_queue_display_state(&queued),
            DownloadDisplayState::Queued,
        );
    }

    fn tracked_for_dispatch(id: &str) -> crate::tracked_downloads::TrackedDownload {
        let client_item = item("job-1", DownloadQueueState::Completed);
        crate::tracked_downloads::TrackedDownload {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            id: id.to_string(),
            client_id: client_item.client_id.clone(),
            client_type: client_item.client_type.clone(),
            client_item,
            completed_source: None,
            state: TrackedDownloadState::ImportPending,
            status: TrackedDownloadStatus::Warning,
            status_messages: vec!["retry later".to_string().into()],
            title_id: Some("title-1".to_string()),
            facet: crate::RecordedFacet::Known(scryer_domain::MediaFacet::Series),
            source_title: Some("Example.Release".to_string()),
            indexer: None,
            job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
            added_at: None,
            notified_manual_interaction: false,
            match_type: TitleMatchType::Submission,
            is_trackable: true,
            import_attempted: true,
            waiting_for_completed_history: false,
            path_missing_since: None,
            no_video_import_retry: None,
            import_execution_retry: None,
            stalled_import_passes: 0,
            import_hold: None,
            skip_reacquire_on_failure: false,
            manual_failure_cleanup: false,
            blocklist_confirmation_failed: false,
            burned_by_import_gate: false,
            snapshot_missing_since: None,
            retained_in_client_after_cleanup: false,
            failed_without_grab_recheck: None,
        }
    }

    fn no_video_retry_state(
        next_retry_at: chrono::DateTime<Utc>,
    ) -> crate::tracked_downloads::NoVideoImportRetryState {
        crate::tracked_downloads::NoVideoImportRetryState {
            signature: crate::tracked_downloads::NoVideoImportSourceSignature {
                source_path: "/tmp/download".to_string(),
                file_count: 1,
                total_bytes: 5,
                latest_mtime: None,
            },
            attempts: 1,
            next_retry_at,
        }
    }

    #[test]
    fn import_dispatch_respects_no_video_retry_gate() {
        let id = "nzbget:job-1";
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let mut tracked = tracked_for_dispatch(id);
        tracked.no_video_import_retry =
            Some(no_video_retry_state(Utc::now() + Duration::seconds(30)));
        let download_id = tracker.insert_for_tests(tracked);

        assert!(
            prepare_tracked_download_background_work_dispatch(&mut tracker, download_id).is_none()
        );
        assert_eq!(
            tracker.find(id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportPending)
        );

        tracker
            .find_mut(id)
            .expect("tracked download should remain cached")
            .no_video_import_retry = Some(no_video_retry_state(Utc::now() - Duration::seconds(1)));

        let dispatched =
            prepare_tracked_download_background_work_dispatch(&mut tracker, download_id);

        assert!(dispatched.is_some());
        assert_eq!(
            tracker.find(id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportPending)
        );
    }

    #[test]
    fn import_dispatch_respects_execution_retry_gate() {
        let id = "nzbget:job-2";
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let mut tracked = tracked_for_dispatch(id);
        tracked.import_execution_retry =
            Some(crate::tracked_downloads::ImportExecutionRetryState {
                attempts: 1,
                next_retry_at: Utc::now() + Duration::seconds(30), cause: crate::tracked_downloads::RetryCause::Failure,
            });
        let download_id = tracker.insert_for_tests(tracked);

        assert!(
            prepare_tracked_download_background_work_dispatch(&mut tracker, download_id).is_none()
        );
        assert_eq!(
            tracker.find(id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportPending)
        );

        tracker
            .find_mut(id)
            .expect("tracked download should remain cached")
            .import_execution_retry = Some(crate::tracked_downloads::ImportExecutionRetryState {
            attempts: 1,
            next_retry_at: Utc::now() - Duration::seconds(1), cause: crate::tracked_downloads::RetryCause::Failure,
        });

        let dispatched =
            prepare_tracked_download_background_work_dispatch(&mut tracker, download_id);

        assert!(dispatched.is_some());
        assert_eq!(
            tracker.find(id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportPending)
        );
    }

    #[test]
    fn tracked_work_drain_skips_retry_delayed_item_and_dispatches_next() {
        let delayed_id = "nzbget:delayed";
        let ready_id = "nzbget:ready";
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let mut delayed = tracked_for_dispatch(delayed_id);
        delayed.no_video_import_retry =
            Some(no_video_retry_state(Utc::now() + Duration::seconds(30)));
        let delayed_download_id = tracker.insert_for_tests(delayed);
        let ready_download_id = tracker.insert_for_tests(tracked_for_dispatch(ready_id));
        let mut drain = TrackedDownloadWorkDrain::new(
            vec![delayed_download_id, ready_download_id],
            crate::completed_download_handler::CompletedDownloadLookup::default(),
        );
        let in_flight = std::collections::HashSet::new();

        let (id, kind, _) = prepare_next_tracked_download_background_work_dispatch(
            &mut tracker,
            &in_flight,
            &mut drain,
        )
        .expect("ready item should dispatch");

        assert_eq!(id, ready_download_id);
        assert_eq!(kind, TrackedDownloadBackgroundWorkKind::Import);
        assert_eq!(
            tracker.find(delayed_id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportPending)
        );
        assert_eq!(
            tracker.find(ready_id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportPending)
        );
    }

    #[test]
    fn tracked_work_drain_dispatches_next_after_first_remains_pending() {
        let first_id = "nzbget:first";
        let second_id = "nzbget:second";
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let first_download_id = tracker.insert_for_tests(tracked_for_dispatch(first_id));
        let second_download_id = tracker.insert_for_tests(tracked_for_dispatch(second_id));
        let mut drain = TrackedDownloadWorkDrain::new(
            vec![first_download_id, second_download_id],
            crate::completed_download_handler::CompletedDownloadLookup::default(),
        );
        let in_flight = std::collections::HashSet::new();

        let (id, _, _) = prepare_next_tracked_download_background_work_dispatch(
            &mut tracker,
            &in_flight,
            &mut drain,
        )
        .expect("first item should dispatch");
        assert_eq!(id, first_download_id);
        tracker
            .find_mut(first_id)
            .expect("first tracked download")
            .state = TrackedDownloadState::ImportPending;

        let (id, kind, _) = prepare_next_tracked_download_background_work_dispatch(
            &mut tracker,
            &in_flight,
            &mut drain,
        )
        .expect("second item should dispatch in the same drain");

        assert_eq!(id, second_download_id);
        assert_eq!(kind, TrackedDownloadBackgroundWorkKind::Import);
        assert_eq!(
            tracker.find(second_id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportPending)
        );
    }

    #[test]
    fn tracked_download_drain_dispatches_multiple_imports_without_waiting_for_worker_result() {
        let first_id = "nzbget:first";
        let second_id = "nzbget:second";
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let first_download_id = tracker.insert_for_tests(tracked_for_dispatch(first_id));
        let second_download_id = tracker.insert_for_tests(tracked_for_dispatch(second_id));
        let mut drain = TrackedDownloadWorkDrain::new(
            vec![first_download_id, second_download_id],
            crate::completed_download_handler::CompletedDownloadLookup::default(),
        );
        let mut in_flight = std::collections::HashSet::new();

        let (id, _, tracked) = prepare_next_tracked_download_background_work_dispatch(
            &mut tracker,
            &in_flight,
            &mut drain,
        )
        .expect("first item should dispatch");
        assert_eq!(id, first_download_id);
        in_flight.insert(tracked.id);

        let (id, kind, _) = prepare_next_tracked_download_background_work_dispatch(
            &mut tracker,
            &in_flight,
            &mut drain,
        )
        .expect("second import should dispatch while the first remains in flight");

        assert_eq!(id, second_download_id);
        assert_eq!(kind, TrackedDownloadBackgroundWorkKind::Import);
        assert_eq!(
            tracker.find(second_id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportPending)
        );
    }

    #[test]
    fn failed_work_is_capped_at_four_without_blocking_import_dispatch() {
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let failed_ids = Vec::from_fn(5, |index| format!("nzbget:failed-{index}"));
        let failed_download_ids = failed_ids
            .iter()
            .map(|id| {
                let mut tracked = tracked_for_dispatch(id);
                tracked.state = TrackedDownloadState::FailedPending;
                tracker.insert_for_tests(tracked)
            })
            .collect::<Vec<_>>();
        let import_id = "nzbget:import";
        let import_download_id = tracker.insert_for_tests(tracked_for_dispatch(import_id));
        let in_flight = failed_ids[..4].iter().cloned().collect();
        let mut drain = TrackedDownloadWorkDrain::new(
            vec![failed_download_ids[4], import_download_id],
            crate::completed_download_handler::CompletedDownloadLookup::default(),
        );

        let (id, kind, _) = prepare_next_tracked_download_background_work_dispatch(
            &mut tracker,
            &in_flight,
            &mut drain,
        )
        .expect("import should pass the saturated failed-work lane");

        assert_eq!(id, import_download_id);
        assert_eq!(kind, TrackedDownloadBackgroundWorkKind::Import);
        assert!(
            drain.has_pending(),
            "fifth failed item should remain queued"
        );
    }

    #[test]
    fn tracked_work_drain_skips_blocked_item_and_dispatches_next() {
        let blocked_id = "nzbget:blocked";
        let ready_id = "nzbget:ready";
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let mut blocked = tracked_for_dispatch(blocked_id);
        blocked.state = TrackedDownloadState::ImportBlocked;
        let blocked_download_id = tracker.insert_for_tests(blocked);
        let ready_download_id = tracker.insert_for_tests(tracked_for_dispatch(ready_id));
        let mut drain = TrackedDownloadWorkDrain::new(
            vec![blocked_download_id, ready_download_id],
            crate::completed_download_handler::CompletedDownloadLookup::default(),
        );
        let in_flight = std::collections::HashSet::new();

        let (id, kind, _) = prepare_next_tracked_download_background_work_dispatch(
            &mut tracker,
            &in_flight,
            &mut drain,
        )
        .expect("ready item should dispatch after blocked item");

        assert_eq!(id, ready_download_id);
        assert_eq!(kind, TrackedDownloadBackgroundWorkKind::Import);
        assert_eq!(
            tracker.find(blocked_id).map(|tracked| tracked.state),
            Some(TrackedDownloadState::ImportBlocked)
        );
    }

    const SHARED_TORRENT_ID: &str = "download:client-a:qbittorrent:0123456789abcdef";

    fn reconcile_row(
        title_id: Option<&str>,
        state: TrackedDownloadState,
    ) -> crate::tracked_downloads::TrackedDownload {
        let mut tracked = tracked_for_dispatch(SHARED_TORRENT_ID);
        tracked.title_id = title_id.map(str::to_owned);
        tracked.state = state;
        tracked.status = TrackedDownloadStatus::Ok;
        tracked.status_messages.clear();
        tracked
    }

    fn reconciled_state(
        tracker: &crate::tracked_downloads::TrackedDownloadService,
        download_id: scryer_domain::download_identity::DownloadId,
    ) -> TrackedDownloadState {
        tracker
            .get_by_download_id(download_id)
            .expect("tracked download should remain cached")
            .state
    }

    #[test]
    fn regrab_dispatch_is_independent_of_a_terminal_attempt_with_the_same_source() {
        for state in [
            TrackedDownloadState::Imported,
            TrackedDownloadState::Failed,
            TrackedDownloadState::Ignored,
        ] {
            let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
            let mut previous = tracked_for_dispatch(SHARED_TORRENT_ID);
            previous.state = state;
            let previous_id = tracker.insert_for_tests(previous);
            let regrab_id = tracker.insert_for_tests(tracked_for_dispatch(SHARED_TORRENT_ID));
            let mut drain = TrackedDownloadWorkDrain::new(
                vec![previous_id, regrab_id],
                crate::completed_download_handler::CompletedDownloadLookup::default(),
            );
            let (id, kind, _) = prepare_next_tracked_download_background_work_dispatch(
                &mut tracker,
                &std::collections::HashSet::new(),
                &mut drain,
            )
            .expect("the independent regrab should reach import");
            assert_eq!(id, regrab_id);
            assert_eq!(kind, TrackedDownloadBackgroundWorkKind::Import);
            assert_eq!(
                tracker.get_by_download_id(previous_id).unwrap().state,
                state
            );

            // A repeated observation of the same attempt cannot dispatch while
            // its worker is in flight, or after its own import completes.
            let mut repeated = TrackedDownloadWorkDrain::new(
                vec![regrab_id],
                crate::completed_download_handler::CompletedDownloadLookup::default(),
            );
            assert!(
                prepare_next_tracked_download_background_work_dispatch(
                    &mut tracker,
                    &std::collections::HashSet::from([SHARED_TORRENT_ID.to_owned()]),
                    &mut repeated,
                )
                .is_none()
            );
            tracker.get_mut_by_download_id(regrab_id).unwrap().state =
                TrackedDownloadState::Imported;
            assert!(
                prepare_tracked_download_background_work_dispatch(&mut tracker, regrab_id)
                    .is_none()
            );
        }
    }

    #[test]
    fn tracked_work_drain_dispatches_the_queued_row_when_two_rows_share_an_id_string() {
        for _ in 0..64 {
            let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
            let mut sibling = tracked_for_dispatch(SHARED_TORRENT_ID);
            sibling.title_id = Some("title-2".to_string());
            sibling.state = TrackedDownloadState::FailedPending;
            tracker.insert_for_tests(sibling);
            let live = tracker.insert_for_tests(tracked_for_dispatch(SHARED_TORRENT_ID));
            let mut drain = TrackedDownloadWorkDrain::new(
                vec![live],
                crate::completed_download_handler::CompletedDownloadLookup::default(),
            );

            let (download_id, kind, tracked) =
                prepare_next_tracked_download_background_work_dispatch(
                    &mut tracker,
                    &std::collections::HashSet::new(),
                    &mut drain,
                )
                .expect("the queued row should dispatch");

            assert_eq!(download_id, live);
            assert_eq!(tracked.download_id, live);
            assert_eq!(kind, TrackedDownloadBackgroundWorkKind::Import);
        }
    }

    #[test]
    fn manual_import_record_overlay_includes_transfer_progress() {
        let mut queue_item = item("job-1", DownloadQueueState::Completed);
        let record = ImportRecord {
            id: "import-1".to_string(),
            source_client_id: Some("client-1".to_string()),
            source_system: "weaver".to_string(),
            source_ref: "job-1".to_string(),
            import_type: ImportType::ManualImport,
            status: ImportStatus::Processing,
            payload_json: "{}".to_string(),
            result_json: None,
            download_id: None,
            import_transfer_phase: Some(ImportTransferPhase::Copying),
            import_transfer_bytes: Some(524_288),
            import_transfer_total_bytes: Some(1_048_576),
            import_transfer_started_at: Some("2026-06-17T12:00:00Z".to_string()),
            import_transfer_updated_at: Some("2026-06-17T12:00:01Z".to_string()),
            started_at: None,
            finished_at: None,
            created_at: "2026-06-17T12:00:00Z".to_string(),
            updated_at: "2026-06-17T12:00:01Z".to_string(),
        };

        apply_import_record_to_queue_item(&mut queue_item, &record);

        assert_eq!(queue_item.import_status, Some(ImportStatus::Processing));
        assert_eq!(
            queue_item.import_transfer_phase,
            Some(ImportTransferPhase::Copying)
        );
        assert_eq!(queue_item.import_transfer_bytes, Some(524_288));
        assert_eq!(queue_item.import_transfer_total_bytes, Some(1_048_576));
        assert_eq!(
            queue_item.import_transfer_started_at.as_deref(),
            Some("2026-06-17T12:00:00Z")
        );
        assert_eq!(
            queue_item.import_transfer_updated_at.as_deref(),
            Some("2026-06-17T12:00:01Z")
        );
        assert_eq!(
            queue_item.imported_at.as_deref(),
            Some("2026-06-17T12:00:01Z")
        );
    }

    fn client_config(
        id: &str,
        name: &str,
        client_type: &str,
        priority: i64,
    ) -> DownloadClientConfig {
        DownloadClientConfig {
            id: id.to_string(),
            name: name.to_string(),
            client_type: client_type.to_string(),
            config_json: "{}".to_string(),
            is_enabled: true,
            status: DownloadClientStatus::Healthy,
            last_error: None,
            last_seen_at: None,
            client_priority: priority,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            proxy_config_id: None,
        }
    }

    fn submission_for_client(client_id: &str, client_type: &str) -> DownloadSubmission {
        DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: "title-1".to_string(),
            facet: "anime".to_string(),
            download_client_id: Some(client_id.to_string()),
            download_client_type: client_type.to_string(),
            download_client_item_id: "hash-1".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: None,
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            purpose: DownloadSubmissionPurpose::Standard,
            scope: crate::SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    /// A client-observed row often knows only its provider type — the plugin
    /// pollers report `client_id == client_type` — and with two configured
    /// clients of the same type the unique-type canonicalization cannot pick
    /// one, so the row rendered "rtorrent" where the operator expects the
    /// configured name. The submission remembers the routed config id;
    /// enrichment restores it and the follow-up canonicalize resolves the name.
    #[test]
    fn submission_enrichment_restores_the_configured_client_identity() {
        let configs = vec![
            client_config("cfg-identity", "E2E rTorrent Identity", "rtorrent", 1),
            client_config("cfg-cleanup", "E2E rTorrent Seed Cleanup", "rtorrent", 2),
        ];

        let mut degraded = item("hash-1", DownloadQueueState::Completed);
        degraded.client_id = "rtorrent".to_string();
        degraded.client_name = "rtorrent".to_string();
        degraded.client_type = "rtorrent".to_string();

        apply_submission_to_queue_item(
            &mut degraded,
            &submission_for_client("cfg-cleanup", "rtorrent"),
        );
        assert_eq!(degraded.client_id, "cfg-cleanup");
        assert!(
            degraded.client_name.is_empty(),
            "a type-derived stand-in name must not survive identity recovery"
        );

        let mut items = vec![degraded];
        canonicalize_download_queue_item_clients(&mut items, &configs);
        assert_eq!(items[0].client_name, "E2E rTorrent Seed Cleanup");
        assert_eq!(items[0].client_type, "rtorrent");

        // An item that already names a real config keeps it: the submission is
        // a fallback, never an override.
        let mut exact = item("hash-1", DownloadQueueState::Completed);
        exact.client_id = "cfg-identity".to_string();
        exact.client_name = "E2E rTorrent Identity".to_string();
        exact.client_type = "rtorrent".to_string();
        apply_submission_to_queue_item(
            &mut exact,
            &submission_for_client("cfg-cleanup", "rtorrent"),
        );
        assert_eq!(exact.client_id, "cfg-identity");
        assert_eq!(exact.client_name, "E2E rTorrent Identity");
    }

    #[test]
    fn dedupe_download_queue_items_merges_duplicate_client_job_ids() {
        let mut first = item("job-1", DownloadQueueState::Completed);
        first.import_error_message = Some("failed to import".to_string());
        let mut second = item("job-1", DownloadQueueState::Completed);
        second.title_id = Some("title-1".to_string());

        let deduped = dedupe_download_queue_items(vec![
            first,
            second,
            item("job-2", DownloadQueueState::Queued),
        ]);

        assert_eq!(deduped.len(), 2);
        assert_eq!(deduped[0].download_client_item_id, "job-1");
        assert_eq!(deduped[0].title_id.as_deref(), Some("title-1"));
        assert_eq!(
            deduped[0].import_error_message.as_deref(),
            Some("failed to import")
        );
    }

    #[test]
    fn dedupe_download_queue_items_keeps_same_native_id_from_different_clients() {
        let mut first = item("job-1", DownloadQueueState::Queued);
        first.client_id = "client-1".to_string();
        let mut second = item("job-1", DownloadQueueState::Queued);
        second.client_id = "client-2".to_string();

        let deduped = dedupe_download_queue_items(vec![first, second]);

        assert_eq!(deduped.len(), 2);
        assert_eq!(deduped[0].client_id, "client-1");
        assert_eq!(deduped[1].client_id, "client-2");
    }

    #[test]
    fn canonicalize_download_queue_items_maps_legacy_type_id_to_unique_config() {
        let configs = vec![client_config("Weaver", "Weaver", "weaver", 1)];
        let mut queue_item = item("job-1", DownloadQueueState::Downloading);
        queue_item.client_id = "weaver".to_string();
        queue_item.client_name = "weaver".to_string();
        queue_item.client_type = "weaver".to_string();
        let mut items = vec![queue_item];

        canonicalize_download_queue_item_clients(&mut items, &configs);

        assert_eq!(items[0].client_id, "Weaver");
        assert_eq!(items[0].client_name, "Weaver");
        assert_eq!(items[0].client_type, "weaver");
        assert_eq!(download_queue_client_filter_key(&items[0]), "Weaver");

        let options = collect_download_client_filter_options(&items);
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].client_id, "Weaver");
        assert_eq!(options[0].client_name, "Weaver");
    }

    #[test]
    fn canonicalize_download_queue_items_does_not_guess_for_multiple_same_type_clients() {
        let configs = vec![
            client_config("weaver-primary", "Weaver Primary", "weaver", 1),
            client_config("weaver-secondary", "Weaver Secondary", "weaver", 2),
        ];
        let mut queue_item = item("job-1", DownloadQueueState::Downloading);
        queue_item.client_id = "weaver".to_string();
        queue_item.client_name = "weaver".to_string();
        queue_item.client_type = "weaver".to_string();
        let mut items = vec![queue_item];

        canonicalize_download_queue_item_clients(&mut items, &configs);

        assert_eq!(items[0].client_id, "weaver");
        assert_eq!(items[0].client_name, "weaver");
        assert_eq!(download_queue_client_filter_key(&items[0]), "weaver");
    }

    #[test]
    fn synthetic_tracked_snapshot_queue_item_uses_tracked_client_identity_hint() {
        let config = client_config("Weaver", "Weaver", "weaver", 1);
        let mut client_item = item("job-1", DownloadQueueState::Completed);
        client_item.client_id.clear();
        client_item.client_name.clear();
        client_item.client_type.clear();
        let tracked = crate::tracked_downloads::TrackedDownload {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            id: "Weaver:job-1".to_string(),
            client_id: "Weaver".to_string(),
            client_type: "weaver".to_string(),
            client_item,
            completed_source: None,
            state: TrackedDownloadState::Imported,
            status: TrackedDownloadStatus::Ok,
            status_messages: Vec::new(),
            title_id: Some("title-1".to_string()),
            facet: crate::RecordedFacet::Known(scryer_domain::MediaFacet::Series),
            source_title: None,
            indexer: None,
            job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
            added_at: None,
            notified_manual_interaction: false,
            match_type: TitleMatchType::Submission,
            is_trackable: false,
            import_attempted: true,
            waiting_for_completed_history: false,
            path_missing_since: None,
            no_video_import_retry: None,
            import_execution_retry: None,
            stalled_import_passes: 0,
            import_hold: None,
            skip_reacquire_on_failure: false,
            manual_failure_cleanup: false,
            blocklist_confirmation_failed: false,
            burned_by_import_gate: false,
            snapshot_missing_since: None,
            retained_in_client_after_cleanup: false,
            failed_without_grab_recheck: None,
        };
        let metadata = tracked_download_queue_snapshot(&tracked);

        let mut items = vec![
            synthetic_tracked_snapshot_queue_item(&metadata, Some(&config))
                .expect("synthetic tracked snapshot item"),
        ];
        canonicalize_download_queue_item_clients(&mut items, &[config]);

        assert_eq!(items[0].client_id, "Weaver");
        assert_eq!(items[0].client_name, "Weaver");
        assert_eq!(items[0].client_type, "weaver");
        assert_eq!(download_queue_client_filter_key(&items[0]), "Weaver");
    }

    #[test]
    fn password_retry_hold_stays_visible_without_native_queue_item() {
        let client_item = item("retry-job", DownloadQueueState::Failed);
        let mut held = tracked_in_state(&client_item, TrackedDownloadState::ImportBlocked);
        held.client_id = client_item.client_id.clone();
        held.client_type = client_item.client_type.clone();
        held.status = TrackedDownloadStatus::Warning;
        held.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from("Password retry is awaiting confirmation from the download client; sources are preserved.")];
        let metadata = tracked_download_queue_snapshot(&held);
        let mut projected = synthetic_tracked_snapshot_queue_item(&metadata, None)
            .expect("held retry remains visible when no native queue row exists");
        apply_tracked_download_queue_metadata(&mut projected, &metadata);
        assert_eq!(
            projected.download_client_item_id,
            client_item.download_client_item_id
        );
        assert_eq!(projected.client_id, held.client_id);
        assert_eq!(projected.client_type, held.client_type);
        assert_eq!(
            projected.tracked_state,
            Some(TrackedDownloadState::ImportBlocked)
        );
        assert!(
            !projected.download_client_item_id.is_empty(),
            "queue removal retains the exact native locator"
        );
    }

    #[test]
    fn imported_seeding_tracked_rows_stay_visible_in_the_download_queue() {
        // Regression rail: a tracked state that the queue projection filters
        // out is a download that has silently vanished from the operator's
        // view. `ImportedSeeding` rows are held back from removal precisely so
        // they can be seen.
        let config = client_config("qBittorrent", "qBittorrent", "qbittorrent", 1);
        let client_item = item("torrent-1", DownloadQueueState::Completed);
        let tracked = crate::tracked_downloads::TrackedDownload {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            id: "qbittorrent:torrent-1".to_string(),
            client_id: "qBittorrent".to_string(),
            client_type: "qbittorrent".to_string(),
            client_item,
            completed_source: None,
            state: TrackedDownloadState::ImportedSeeding,
            status: TrackedDownloadStatus::Ok,
            status_messages: Vec::new(),
            title_id: Some("title-1".to_string()),
            facet: crate::RecordedFacet::Known(scryer_domain::MediaFacet::Movie),
            source_title: None,
            indexer: None,
            job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
            added_at: None,
            notified_manual_interaction: false,
            match_type: TitleMatchType::Submission,
            is_trackable: true,
            import_attempted: true,
            waiting_for_completed_history: false,
            path_missing_since: None,
            no_video_import_retry: None,
            import_execution_retry: None,
            stalled_import_passes: 0,
            import_hold: None,
            skip_reacquire_on_failure: false,
            manual_failure_cleanup: false,
            blocklist_confirmation_failed: false,
            burned_by_import_gate: false,
            snapshot_missing_since: None,
            retained_in_client_after_cleanup: false,
            failed_without_grab_recheck: None,
        };
        let metadata = tracked_download_queue_snapshot(&tracked);

        let projected = synthetic_tracked_snapshot_queue_item(&metadata, Some(&config))
            .expect("an imported-but-still-seeding row must be projected into the queue");

        assert_eq!(
            projected.tracked_state,
            Some(TrackedDownloadState::ImportedSeeding)
        );
        assert_eq!(projected.state, DownloadQueueState::Completed);
        assert_eq!(projected.import_status, Some(ImportStatus::Completed));
        assert_eq!(projected.progress_percent, 100);
        assert_eq!(
            derive_download_queue_display_state(&projected),
            DownloadDisplayState::ImportedSeeding
        );
    }

    #[test]
    fn apply_tracked_download_queue_metadata_backfills_missing_facet() {
        let mut queue_item = item("job-1", DownloadQueueState::Completed);
        let tracked = crate::tracked_downloads::TrackedDownload {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            id: "nzbget:job-1".to_string(),
            client_id: "client-1".to_string(),
            client_type: "nzbget".to_string(),
            client_item: queue_item.clone(),
            completed_source: None,
            state: TrackedDownloadState::ImportBlocked,
            status: TrackedDownloadStatus::Warning,
            status_messages: vec!["needs manual import".to_string().into()],
            title_id: Some("title-1".to_string()),
            facet: crate::RecordedFacet::Known(scryer_domain::MediaFacet::Series),
            source_title: None,
            indexer: None,
            job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
            added_at: None,
            notified_manual_interaction: false,
            match_type: TitleMatchType::TitleParse,
            is_trackable: true,
            import_attempted: false,
            waiting_for_completed_history: false,
            path_missing_since: None,
            no_video_import_retry: None,
            import_execution_retry: None,
            stalled_import_passes: 0,
            import_hold: None,
            skip_reacquire_on_failure: false,
            manual_failure_cleanup: false,
            blocklist_confirmation_failed: false,
            burned_by_import_gate: false,
            snapshot_missing_since: None,
            retained_in_client_after_cleanup: false,
            failed_without_grab_recheck: None,
        };
        let metadata = tracked_download_queue_snapshot(&tracked);

        apply_tracked_download_queue_metadata(&mut queue_item, &metadata);

        assert_eq!(queue_item.title_id.as_deref(), Some("title-1"));
        assert_eq!(queue_item.facet.as_deref(), Some("series"));
        assert_eq!(
            queue_item.tracked_state,
            Some(TrackedDownloadState::ImportBlocked)
        );
        assert_eq!(
            queue_item.tracked_status,
            Some(TrackedDownloadStatus::Warning)
        );
        assert_eq!(
            queue_item.tracked_match_type,
            Some(TitleMatchType::TitleParse)
        );
    }

    #[test]
    fn a_wait_for_another_import_is_named_by_its_code_until_it_ends() {
        let mut tracked = tracked_for_dispatch("nzbget:job-1");
        let mut queue_item = item("job-1", DownloadQueueState::Completed);
        tracked.wait_for_running_import(Utc::now());
        apply_tracked_download_queue_metadata(
            &mut queue_item,
            &tracked_download_queue_snapshot(&tracked),
        );
        assert_eq!(
            queue_item.attention_reason_code.as_deref(),
            Some("IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED")
        );
        assert_eq!(
            queue_item.attention_reason.as_ref(),
            queue_item.tracked_status_messages.first()
        );
        assert!(queue_item.attention_reason.is_some());

        tracked.clear_import_execution_retry();
        apply_tracked_download_queue_metadata(
            &mut queue_item,
            &tracked_download_queue_snapshot(&tracked),
        );
        assert_eq!(queue_item.attention_reason_code, None);
        assert_eq!(queue_item.attention_reason, None);

        // Another reason is left alone.
        queue_item.attention_reason_code = Some("IMPORT_FAILED".into());
        queue_item.attention_reason = Some("example".into());
        apply_tracked_download_queue_metadata(
            &mut queue_item,
            &tracked_download_queue_snapshot(&tracked),
        );
        assert_eq!(
            queue_item.attention_reason_code.as_deref(),
            Some("IMPORT_FAILED")
        );
        assert_eq!(queue_item.attention_reason.as_deref(), Some("example"));
    }

    #[test]
    fn import_blocked_projection_keeps_a_live_manual_import_and_drops_a_finished_one() {
        // A queued/running manual import on a blocked row is live state the
        // row must render (Pending/Importing, actions greyed); a finished record is
        // not — the block stays authoritative over stale Failed/Skipped/
        // Completed statuses.
        fn blocked_tracked(
            queue_item: &DownloadQueueItem,
        ) -> crate::tracked_downloads::TrackedDownload {
            crate::tracked_downloads::TrackedDownload {
                download_id: scryer_domain::download_identity::DownloadId::new(),
                id: "weaver:job-1".to_string(),
                client_id: "client-1".to_string(),
                client_type: "weaver".to_string(),
                client_item: queue_item.clone(),
                completed_source: None,
                state: TrackedDownloadState::ImportBlocked,
                status: TrackedDownloadStatus::Warning,
                status_messages: vec!["needs manual import".to_string().into()],
                title_id: Some("title-1".to_string()),
                facet: crate::RecordedFacet::Known(scryer_domain::MediaFacet::Series),
                source_title: None,
                indexer: None,
                job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
                added_at: None,
                notified_manual_interaction: false,
                match_type: TitleMatchType::TitleParse,
                is_trackable: true,
                import_attempted: false,
                waiting_for_completed_history: false,
                path_missing_since: None,
                no_video_import_retry: None,
                import_execution_retry: None,
                stalled_import_passes: 0,
                import_hold: None,
                skip_reacquire_on_failure: false,
                manual_failure_cleanup: false,
                blocklist_confirmation_failed: false,
                burned_by_import_gate: false,
                snapshot_missing_since: None,
                retained_in_client_after_cleanup: false,
                failed_without_grab_recheck: None,
            }
        }

        for live in [
            ImportStatus::Pending,
            ImportStatus::Running,
            ImportStatus::Processing,
        ] {
            let mut queue_item = item("job-1", DownloadQueueState::Completed);
            queue_item.import_status = Some(live);
            let metadata = tracked_download_queue_snapshot(&blocked_tracked(&queue_item));
            apply_tracked_download_activity_projection(&mut queue_item, &metadata);
            assert_eq!(
                queue_item.import_status,
                Some(live),
                "{live:?} must survive the block"
            );
            assert_eq!(
                derive_download_queue_display_state(&queue_item),
                if live == ImportStatus::Pending {
                    DownloadDisplayState::ImportPending
                } else {
                    DownloadDisplayState::Importing
                },
                "{live:?} renders with its active lifecycle state"
            );
            assert!(
                build_download_queue_status_detail(&queue_item).is_empty(),
                "{live:?} must not repeat the superseded manual-import warning"
            );
        }

        for finished in [
            ImportStatus::Failed,
            ImportStatus::Skipped,
            ImportStatus::Completed,
        ] {
            let mut queue_item = item("job-1", DownloadQueueState::Completed);
            queue_item.import_status = Some(finished);
            let metadata = tracked_download_queue_snapshot(&blocked_tracked(&queue_item));
            apply_tracked_download_activity_projection(&mut queue_item, &metadata);
            assert_eq!(
                queue_item.import_status, None,
                "{finished:?} is cleared by the block"
            );
            assert_eq!(
                derive_download_queue_display_state(&queue_item),
                DownloadDisplayState::ImportBlocked
            );
        }

        // An automatic import a block stopped is not pending: the row shows
        // the block and its reason. A manual import queued on the same row is
        // still live. The block holds as the import left it, in error, and as
        // a restart restores it, as a warning.
        for (import_type, stays, status) in [
            (ImportType::MovieDownload, false, TrackedDownloadStatus::Error),
            (ImportType::ManualImport, true, TrackedDownloadStatus::Error),
            (ImportType::MovieDownload, false, TrackedDownloadStatus::Warning),
            (ImportType::ManualImport, true, TrackedDownloadStatus::Warning),
        ] {
            let mut queue_item = item("job-1", DownloadQueueState::Completed);
            queue_item.import_status = Some(ImportStatus::Pending);
            queue_item.import_type = Some(import_type);
            let mut tracked = blocked_tracked(&queue_item);
            tracked.status = status;
            tracked.status_messages =
                vec!["the library file is the import source's own entry".to_string().into()];
            let metadata = tracked_download_queue_snapshot(&tracked);

            // The queue read lays the import record over the tracked row and
            // leaves a stopped automatic import off it the same way.
            let mut read_item = item("job-1", DownloadQueueState::Completed);
            apply_tracked_download_queue_metadata(&mut read_item, &metadata);
            let record = ImportRecord {
                id: "import-1".to_string(),
                source_client_id: Some("client-1".to_string()),
                source_system: "weaver".to_string(),
                source_ref: "job-1".to_string(),
                import_type,
                status: ImportStatus::Pending,
                payload_json: "{}".to_string(),
                result_json: None,
                download_id: None,
                import_transfer_phase: None,
                import_transfer_bytes: None,
                import_transfer_total_bytes: None,
                import_transfer_started_at: None,
                import_transfer_updated_at: None,
                started_at: None,
                finished_at: None,
                created_at: "2026-06-17T12:00:00Z".to_string(),
                updated_at: "2026-06-17T12:00:01Z".to_string(),
            };
            assert_eq!(
                automatic_import_stopped_by_block(&read_item, &record),
                !stays
            );

            apply_tracked_download_activity_projection(&mut queue_item, &metadata);
            if stays {
                assert_eq!(queue_item.import_status, Some(ImportStatus::Pending));
                assert_eq!(
                    derive_download_queue_display_state(&queue_item),
                    DownloadDisplayState::ImportPending
                );
            } else {
                assert_eq!(queue_item.import_status, None);
                assert_eq!(
                    derive_download_queue_display_state(&queue_item),
                    DownloadDisplayState::ImportBlocked
                );
                assert!(
                    build_download_queue_status_detail(&queue_item)
                        .contains("the library file is the import source's own entry"),
                    "the block's reason shows"
                );
            }
        }
    }

    #[test]
    fn failed_source_state_stays_out_of_import_bucket() {
        let mut queue_item = item("job-failed", DownloadQueueState::Failed);
        queue_item.import_status = Some(ImportStatus::Failed);
        queue_item.tracked_state = Some(TrackedDownloadState::ImportBlocked);
        queue_item.import_error_message = Some("manual import failed".to_string());

        let classified = classify_download_queue_item(&queue_item);

        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::Failed
        );
        assert_eq!(classified.bucket, DownloadQueueBucket::HistoryFailed);
    }

    #[test]
    fn warning_state_stays_in_the_activity_bucket_with_its_message() {
        let mut queue_item = item("job-warning", DownloadQueueState::Warning);
        queue_item.attention_required = true;
        queue_item.attention_reason = Some("files are missing from the save path".to_string());

        let classified = classify_download_queue_item(&queue_item);

        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::Warning
        );
        assert_eq!(classified.bucket, DownloadQueueBucket::Activity);
        assert_eq!(
            queue_item.attention_reason.as_deref(),
            Some("files are missing from the save path"),
            "the client's message is what makes the warning actionable"
        );

        // The queue page asks for an explicit list of activity filters, so the
        // row is only reachable if it answers to one of them.
        assert!(crate::matches_download_activity_filter(
            &queue_item,
            crate::DownloadActivityFilter::Warning
        ));
        assert!(crate::matches_download_activity_filter(
            &queue_item,
            crate::DownloadActivityFilter::All
        ));
        assert!(!crate::matches_download_activity_filter(
            &queue_item,
            crate::DownloadActivityFilter::Downloading
        ));
    }

    fn warned_client_row(id: &str) -> DownloadQueueItem {
        let mut queue_item = item(id, DownloadQueueState::Warning);
        queue_item.attention_required = true;
        queue_item.attention_reason = Some("files are missing from the save path".to_string());
        queue_item
    }

    fn tracked_in_state(
        queue_item: &DownloadQueueItem,
        state: TrackedDownloadState,
    ) -> crate::tracked_downloads::TrackedDownload {
        crate::tracked_downloads::TrackedDownload {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            id: format!("qbittorrent:{}", queue_item.id),
            client_id: "client-1".to_string(),
            client_type: "qbittorrent".to_string(),
            client_item: queue_item.clone(),
            completed_source: None,
            state,
            status: TrackedDownloadStatus::Ok,
            status_messages: Vec::new(),
            title_id: Some("title-1".to_string()),
            facet: crate::RecordedFacet::Known(scryer_domain::MediaFacet::Movie),
            source_title: None,
            indexer: None,
            job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
            added_at: None,
            notified_manual_interaction: false,
            match_type: TitleMatchType::Submission,
            is_trackable: true,
            import_attempted: true,
            waiting_for_completed_history: false,
            path_missing_since: None,
            no_video_import_retry: None,
            import_execution_retry: None,
            stalled_import_passes: 0,
            import_hold: None,
            skip_reacquire_on_failure: false,
            manual_failure_cleanup: false,
            blocklist_confirmation_failed: false,
            burned_by_import_gate: false,
            snapshot_missing_since: None,
            retained_in_client_after_cleanup: false,
            failed_without_grab_recheck: None,
        }
    }

    #[test]
    fn warning_state_never_preempts_a_live_import_overlay() {
        // Run the overlay itself, not a hand-built row: an import that is
        // actually moving files is the more specific answer and has to keep the
        // row, exactly as it did before `Warning` existed.
        for (tracked_state, expected) in [
            (
                TrackedDownloadState::ImportPending,
                DownloadDisplayState::ImportPending,
            ),
            (
                TrackedDownloadState::Importing,
                DownloadDisplayState::Importing,
            ),
            (
                TrackedDownloadState::ImportBlocked,
                DownloadDisplayState::ImportBlocked,
            ),
        ] {
            let mut queue_item = warned_client_row("job-warning-importing");
            let metadata =
                tracked_download_queue_snapshot(&tracked_in_state(&queue_item, tracked_state));
            apply_tracked_download_activity_projection(&mut queue_item, &metadata);

            assert_eq!(
                derive_download_queue_display_state(&queue_item),
                expected,
                "{tracked_state:?} overlays the client warning"
            );
        }
    }

    #[test]
    fn a_settled_import_still_surfaces_a_live_client_warning() {
        // The scenario this workstream exists for: a torrent that hits
        // `error` / `missingFiles` while it is seeding out its goal after the
        // import finished. The overlay used to repaint it `Completed`, so it
        // read as perfectly healthy while the client was stuck.
        for tracked_state in [
            TrackedDownloadState::Imported,
            TrackedDownloadState::ImportedSeeding,
        ] {
            let mut queue_item = warned_client_row("job-warning-seeding");
            let metadata =
                tracked_download_queue_snapshot(&tracked_in_state(&queue_item, tracked_state));
            apply_tracked_download_activity_projection(&mut queue_item, &metadata);

            assert_eq!(
                queue_item.state,
                DownloadQueueState::Warning,
                "{tracked_state:?} must not repaint a live client warning"
            );
            assert_eq!(
                derive_download_queue_display_state(&queue_item),
                DownloadDisplayState::Warning,
                "{tracked_state:?}"
            );
            assert_eq!(
                queue_item.attention_reason.as_deref(),
                Some("files are missing from the save path"),
                "{tracked_state:?}"
            );
            // The import is still settled: nothing may re-import it, and the
            // seeding gate keeps whatever hold it has.
            assert_eq!(
                queue_item.import_status,
                Some(ImportStatus::Completed),
                "{tracked_state:?}"
            );
            assert_eq!(queue_item.progress_percent, 100, "{tracked_state:?}");
            assert!(queue_item.imported_at.is_some(), "{tracked_state:?}");
        }
    }

    #[test]
    fn a_settled_import_without_a_warning_still_reads_as_completed() {
        let mut queue_item = item("job-imported", DownloadQueueState::Downloading);
        let metadata = tracked_download_queue_snapshot(&tracked_in_state(
            &queue_item,
            TrackedDownloadState::Imported,
        ));
        apply_tracked_download_activity_projection(&mut queue_item, &metadata);

        assert_eq!(queue_item.state, DownloadQueueState::Completed);
        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::Completed
        );
    }

    #[test]
    fn an_imported_seeding_row_remains_visible_in_activity() {
        let mut queue_item = item("job-imported-seeding", DownloadQueueState::Downloading);
        let metadata = tracked_download_queue_snapshot(&tracked_in_state(
            &queue_item,
            TrackedDownloadState::ImportedSeeding,
        ));
        apply_tracked_download_activity_projection(&mut queue_item, &metadata);

        assert_eq!(queue_item.state, DownloadQueueState::Completed);
        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::ImportedSeeding
        );
        assert!(crate::matches_download_activity_filter(
            &queue_item,
            crate::DownloadActivityFilter::Seeding
        ));
        assert!(crate::matches_download_activity_filter(
            &queue_item,
            crate::DownloadActivityFilter::All
        ));
    }

    fn manual_import_record(id: &str, status: ImportStatus, result_json: &str) -> ImportRecord {
        let now = Utc::now().to_rfc3339();
        ImportRecord {
            id: id.to_string(),
            source_client_id: Some("client-1".to_string()),
            source_system: "weaver".to_string(),
            source_ref: id.to_string(),
            import_type: ImportType::ManualImport,
            status,
            payload_json: "{}".to_string(),
            result_json: Some(result_json.to_string()),
            download_id: None,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            started_at: Some(now.clone()),
            finished_at: Some(now.clone()),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    /// The user-reported failure: a download blocked with `no_video_files`, an
    /// operator-queued manual import that failed against it, and a row that
    /// went straight back to the original block with `importStatus: null`.
    /// The block is still the tracker's state, but the manual failure happened
    /// after it and is the only record of what went wrong.
    #[test]
    fn a_failed_manual_import_survives_the_import_blocked_projection() {
        let mut queue_item = item("job-manual-failed", DownloadQueueState::Completed);
        queue_item.title_id = Some("title-1".to_string());
        queue_item.facet = Some("series".to_string());
        let record = manual_import_record(
            "job-manual-failed",
            ImportStatus::Failed,
            r#"{"import_id":"import-1","client_type":"weaver","download_client_item_id":"job-manual-failed","title_id":"title-1","status":"failed","error_code":"permission_denied","error_message":"permission denied writing to the library root","file_results":[],"completed_at":"2026-09-17T00:00:00Z"}"#,
        );
        apply_import_record_to_queue_item(&mut queue_item, &record);
        assert_eq!(queue_item.import_type, Some(ImportType::ManualImport));

        let mut tracked = tracked_in_state(&queue_item, TrackedDownloadState::ImportBlocked);
        tracked.status = TrackedDownloadStatus::Warning;
        tracked.status_messages =
            vec![crate::tracked_downloads::TrackedStatusMessage::from("no_video_files: no importable video found after 3 unchanged checks".to_string())];
        let metadata = tracked_download_queue_snapshot(&tracked);
        apply_tracked_download_activity_projection(&mut queue_item, &metadata);

        assert_eq!(queue_item.import_status, Some(ImportStatus::Failed));
        assert_eq!(
            queue_item.import_error_message.as_deref(),
            Some("permission denied writing to the library root")
        );
        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::ImportFailed
        );
        assert_eq!(
            classify_download_queue_item(&queue_item).import_filter,
            Some(crate::DownloadImportFilter::Failed)
        );
    }

    /// The reason the projection clears a finished import at all: an automatic
    /// import that skipped is *why* the tracker blocked the download, so
    /// letting it through would delete the Import Blocked state entirely.
    #[test]
    fn a_stale_automatic_import_result_still_loses_to_the_block() {
        let mut queue_item = item("job-auto-skipped", DownloadQueueState::Completed);
        queue_item.import_status = Some(ImportStatus::Skipped);
        queue_item.import_type = Some(ImportType::SeriesDownload);

        let metadata = tracked_download_queue_snapshot(&tracked_in_state(
            &queue_item,
            TrackedDownloadState::ImportBlocked,
        ));
        apply_tracked_download_activity_projection(&mut queue_item, &metadata);

        assert_eq!(queue_item.import_status, None);
        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::ImportBlocked
        );
    }

    fn automatic_import_record(id: &str, reason_code: Option<&str>) -> ImportRecord {
        let reason = reason_code
            .map_or_default(|code| format!(r#","reason_code":"{code}""#));
        let mut record = manual_import_record(
            id,
            ImportStatus::Failed,
            &format!(
                r#"{{"import_id":"import-auto","decision":"failed","source_path":"/downloads/Synthetic.Title.S01E01.mkv","episode_ids":[],"error_message":"the existing destination is the source file itself"{reason},"needs_reconciliation":true,"started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
            ),
        );
        record.import_type = ImportType::SeriesDownload;
        record
    }

    /// A queue rebuilt from a stored automatic import keeps the refusal's code
    /// as its attention code, not only its sentence.
    #[test]
    fn a_rebuilt_queue_row_keeps_the_stored_import_refusal_code() {
        let record = automatic_import_record(
            "job-auto-refused",
            Some(crate::ImportReason::DestinationIsSource.code()),
        );
        let overlay = import_record_result_overlay(&record);
        assert_eq!(
            overlay.reason_code.as_deref(),
            Some(crate::ImportReason::DestinationIsSource.code())
        );
        let mut queue_item = item("job-auto-refused", DownloadQueueState::Completed);
        apply_import_record_to_queue_item(&mut queue_item, &record);
        assert_eq!(
            queue_item.attention_reason_code.as_deref(),
            Some("IMPORT_DESTINATION_IS_SOURCE")
        );
        assert_eq!(
            queue_item.attention_reason.as_deref(),
            Some("the existing destination is the source file itself")
        );
    }

    /// A skip because the library already holds the file is a finished
    /// import: the row reports no import problem for it, while the stored
    /// note stays readable from the record. Any other skip still reports.
    #[test]
    fn an_already_imported_skip_is_not_a_queue_row_problem() {
        let skipped = |id: &str, skip_reason: &str| {
            let mut record = manual_import_record(
                id,
                ImportStatus::Skipped,
                &format!(
                    r#"{{"import_id":"import-auto","decision":"skipped","skip_reason":"{skip_reason}","source_path":"/downloads/Synthetic.Title.2001.mkv","episode_ids":[],"error_message":"destination exists with identical contents (1024 bytes)","started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
                ),
            );
            record.import_type = ImportType::MovieDownload;
            record
        };

        let record = skipped("job-already-imported", "already_imported");
        let overlay = import_record_result_overlay(&record);
        assert!(overlay.is_already_imported());
        assert_eq!(
            overlay.error_message.as_deref(),
            Some("destination exists with identical contents (1024 bytes)")
        );
        assert_eq!(overlay.queue_error_message(), None);
        let mut queue_item = item("job-already-imported", DownloadQueueState::Completed);
        apply_import_record_to_queue_item(&mut queue_item, &record);
        assert_eq!(queue_item.import_error_message, None);
        assert_eq!(queue_item.import_error_code, None);
        assert_eq!(queue_item.attention_reason, None);
        assert_eq!(queue_item.attention_reason_code, None);

        let record = skipped("job-duplicate", "duplicate_file");
        assert!(!import_record_result_overlay(&record).is_already_imported());
        let mut queue_item = item("job-duplicate", DownloadQueueState::Completed);
        apply_import_record_to_queue_item(&mut queue_item, &record);
        assert_eq!(
            queue_item.import_error_message.as_deref(),
            Some("destination exists with identical contents (1024 bytes)")
        );
        assert_eq!(
            queue_item.attention_reason.as_deref(),
            Some("destination exists with identical contents (1024 bytes)")
        );
    }

    /// A stored code this release does not know, or none, leaves the row as
    /// it was before codes were carried.
    #[test]
    fn a_rebuilt_queue_row_without_a_known_code_behaves_as_before() {
        for reason_code in [Some("IMPORT_SYNTHETIC_UNKNOWN_REASON"), None] {
            let record = automatic_import_record("job-auto-uncoded", reason_code);
            assert_eq!(import_record_result_overlay(&record).reason_code, None);
            let mut queue_item = item("job-auto-uncoded", DownloadQueueState::Completed);
            apply_import_record_to_queue_item(&mut queue_item, &record);
            assert_eq!(queue_item.attention_reason_code, None, "{reason_code:?}");
            assert_eq!(
                queue_item.attention_reason.as_deref(),
                Some("the existing destination is the source file itself")
            );
        }
    }

    /// A manual import result carries its reason on the failed mapping when the
    /// run itself recorded no summary; history and the queue row both read it
    /// through the same overlay.
    #[test]
    fn a_manual_import_overlay_falls_back_to_the_failed_file_result() {
        let record = manual_import_record(
            "job-file-failure",
            ImportStatus::Failed,
            r#"{"import_id":"import-2","client_type":"weaver","download_client_item_id":"job-file-failure","title_id":"title-1","status":"failed","error_code":null,"error_message":null,"file_results":[{"file_path":"/downloads/Harbor.Pals.S01E02.mkv","success":false,"skipped":false,"dest_path":null,"error_code":"io_failed","error_message":"failed to move the file into the library"}],"completed_at":"2026-09-17T00:00:00Z"}"#,
        );

        let overlay = import_record_result_overlay(&record);

        assert_eq!(
            overlay.error_message.as_deref(),
            Some("failed to move the file into the library")
        );
        assert_eq!(
            overlay.error_code,
            Some(scryer_domain::ImportErrorCode::IoFailed)
        );
        assert_eq!(
            overlay.source_path.as_deref(),
            Some("/downloads/Harbor.Pals.S01E02.mkv")
        );
        assert_eq!(overlay.title_id.as_deref(), Some("title-1"));
    }

    /// A download held because a file is shorter than its container declares
    /// shows that hold's code and the declared extent on its queue row, from
    /// an automatic or a manual import record alike.
    #[test]
    fn a_truncated_container_hold_reaches_the_queue_row_with_its_extent() {
        let code = crate::MediaReason::ProbeContainerTruncated.code();
        let extent = r#"{"structure":"matroska_segment","declared_end":5000,"file_length":4992}"#;
        let mut automatic = manual_import_record(
            "job-truncated-auto",
            ImportStatus::Skipped,
            &format!(
                r#"{{"import_id":"import-auto","decision":"skipped","source_path":"/downloads/Short.Container.2024.mkv","episode_ids":[],"error_message":"held: the file is shorter than its container declares","reason_code":"{code}","declared_extent":{extent},"started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
            ),
        );
        automatic.import_type = ImportType::MovieDownload;
        // A pack whose other members imported still names the held one.
        let mut mixed_pack = manual_import_record(
            "job-truncated-pack",
            ImportStatus::Completed,
            &format!(
                r#"{{"import_id":"import-pack","decision":"imported","source_path":"/downloads/Harbor.Pals.S01","episode_ids":["episode-1","episode-2"],"error_message":"1 imported, 1 skipped: held: the file is shorter than its container declares","reason_code":"{code}","declared_extent":{extent},"started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
            ),
        );
        mixed_pack.import_type = ImportType::SeriesDownload;
        let manual = manual_import_record(
            "job-truncated-manual",
            ImportStatus::Failed,
            &format!(
                r#"{{"import_id":"import-2","client_type":"weaver","download_client_item_id":"job-truncated-manual","title_id":"title-1","status":"failed","error_code":null,"error_message":null,"file_results":[{{"file_path":"/downloads/Short.Container.2024.mkv","success":false,"skipped":false,"dest_path":null,"error_code":"policy_mismatch","error_message":"held: the file is shorter than its container declares","reason_code":"{code}","declared_extent":{extent}}}],"completed_at":"2026-09-17T00:00:00Z"}}"#
            ),
        );
        let expected = scryer_media_types::DeclaredExtent {
            structure: scryer_media_types::ExtentStructure::MatroskaSegment,
            declared_end: 5000,
            file_length: 4992,
        };
        for record in [automatic, mixed_pack, manual] {
            let overlay = import_record_result_overlay(&record);
            assert_eq!(overlay.reason_code.as_deref(), Some(code), "{}", record.id);
            assert_eq!(overlay.declared_extent, Some(expected), "{}", record.id);
            let mut queue_item = item(&record.source_ref, DownloadQueueState::Completed);
            apply_import_record_to_queue_item(&mut queue_item, &record);
            assert_eq!(queue_item.attention_reason_code.as_deref(), Some(code));
            assert_eq!(queue_item.attention_declared_extent, Some(expected));
        }
    }

    /// Why a source could not be read reaches the queue row from an automatic
    /// or a manual import record. A record stored without it, or with a code
    /// this build does not know, still reads.
    #[test]
    fn a_source_fault_reaches_the_queue_row_and_an_older_record_still_reads() {
        let automatic = |extra: &str| {
            let mut record = manual_import_record(
                "job-source-auto",
                ImportStatus::Failed,
                &format!(
                    r#"{{"import_id":"import-auto","decision":"failed","source_path":"/downloads/synthetic.mkv","episode_ids":[],"error_message":"unreadable"{extra},"started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
                ),
            );
            record.import_type = ImportType::MovieDownload;
            record
        };
        let manual = |extra: &str| {
            manual_import_record(
                "job-source-manual",
                ImportStatus::Failed,
                &format!(
                    r#"{{"import_id":"import-2","client_type":"weaver","download_client_item_id":"job-source-manual","title_id":"title-1","status":"failed","error_code":null,"error_message":null,"file_results":[{{"file_path":"/downloads/synthetic.mkv","success":false,"skipped":false,"dest_path":null,"error_code":"io_failed","error_message":"unreadable"{extra}}}],"completed_at":"2026-09-17T00:00:00Z"}}"#
                ),
            )
        };
        let shown = |record: &ImportRecord| {
            let mut queue_item = item(&record.source_ref, DownloadQueueState::Completed);
            apply_import_record_to_queue_item(&mut queue_item, record);
            queue_item.attention_source_fault
        };
        for fault in scryer_domain::ImportSourceFault::ALL {
            let stored = format!(r#","source_fault":"{}""#, fault.code());
            for record in [automatic(&stored), manual(&stored)] {
                assert_eq!(
                    import_record_result_overlay(&record).source_fault,
                    Some(fault)
                );
                assert_eq!(shown(&record), Some(fault), "{}", record.id);
            }
        }
        for extra in ["", r#","source_fault":"IMPORT_SOURCE_FROM_LATER""#] {
            for record in [automatic(extra), manual(extra)] {
                let overlay = import_record_result_overlay(&record);
                assert_eq!(overlay.source_fault, None, "{extra}");
                assert_eq!(
                    overlay.error_message.as_deref(),
                    Some("unreadable"),
                    "{extra}"
                );
                assert_eq!(shown(&record), None, "{extra}");
            }
        }
    }

    #[test]
    fn manual_import_is_offered_the_way_the_facet_takes_files() {
        for (facet, interactive, direct) in [
            (Some("movie"), false, true),
            (Some(" Movie "), false, true),
            (Some("series"), true, false),
            (Some(" ANIME "), true, false),
            (Some("tv"), false, false),
            (Some(""), false, false),
            (None, false, false),
        ] {
            let mut blocked = item("job-facet", DownloadQueueState::Completed);
            blocked.title_id = Some("title-1".to_string());
            blocked.facet = facet.map(str::to_string);
            blocked.tracked_state = Some(TrackedDownloadState::ImportBlocked);
            let actions = derive_download_queue_import_actions(&blocked);
            assert_eq!(actions.manual_import_interactive, interactive, "{facet:?}");
            assert_eq!(actions.manual_import_direct, direct, "{facet:?}");
        }
    }

    #[test]
    fn import_actions_follow_the_state_the_download_is_actually_in() {
        // A blocked series download offers the mapping dialog, plus the
        // tracked-state actions the activity row has always shown.
        let mut blocked = item("job-actions-blocked", DownloadQueueState::Completed);
        blocked.title_id = Some("title-1".to_string());
        blocked.facet = Some("series".to_string());
        blocked.tracked_state = Some(TrackedDownloadState::ImportBlocked);
        let actions = derive_download_queue_import_actions(&blocked);
        assert!(actions.manual_import_interactive);
        assert!(!actions.manual_import_direct);
        assert!(actions.assign_title);
        assert!(actions.ignore);
        assert!(actions.mark_failed);

        // A download Scryer did not grab keeps its other actions, but failure
        // cleanup is not offered: the mutation would refuse it.
        let mut not_grabbed = blocked.clone();
        not_grabbed.is_scryer_origin = false;
        let actions = derive_download_queue_import_actions(&not_grabbed);
        assert!(!actions.mark_failed);
        assert!(actions.manual_import_interactive);
        assert!(actions.assign_title);
        assert!(actions.ignore);

        // A movie imports without the dialog.
        let mut movie = blocked.clone();
        movie.facet = Some("MOVIE".to_string());
        let actions = derive_download_queue_import_actions(&movie);
        assert!(actions.manual_import_direct);
        assert!(!actions.manual_import_interactive);

        // Without a title there is nothing to import into; assigning one is
        // still offered.
        let mut unassigned = blocked.clone();
        unassigned.title_id = None;
        let actions = derive_download_queue_import_actions(&unassigned);
        assert!(!actions.manual_import_interactive);
        assert!(!actions.manual_import_direct);
        assert!(actions.assign_title);

        // A manual import that is already running owns the row.
        let mut importing = blocked.clone();
        importing.import_status = Some(ImportStatus::Running);
        importing.tracked_state = Some(TrackedDownloadState::Importing);
        let actions = derive_download_queue_import_actions(&importing);
        assert_eq!(actions, DownloadImportActions::default());

        // A pending import is not something to start another import against.
        let mut pending = blocked.clone();
        pending.import_status = Some(ImportStatus::Pending);
        let actions = derive_download_queue_import_actions(&pending);
        assert!(!actions.manual_import_interactive);
        assert!(!actions.manual_import_direct);

        // A finished download nothing ever imported is what a title overview
        // offers its Manual Import button for.
        let mut never_imported = item("job-actions-completed", DownloadQueueState::Completed);
        never_imported.title_id = Some("title-1".to_string());
        never_imported.facet = Some("movie".to_string());
        assert!(derive_download_queue_import_actions(&never_imported).manual_import_direct);

        // One that imported successfully is not.
        let mut imported = never_imported.clone();
        imported.import_status = Some(ImportStatus::Completed);
        assert!(!derive_download_queue_import_actions(&imported).manual_import_direct);

        // A download still running offers nothing.
        let mut downloading = never_imported.clone();
        downloading.state = DownloadQueueState::Downloading;
        assert_eq!(
            derive_download_queue_import_actions(&downloading),
            DownloadImportActions::default()
        );
    }

    #[test]
    fn an_import_waiting_out_its_retry_backoff_can_be_imported_by_hand() {
        // The automatic import could not finish; its record went back to
        // pending and the tracker scheduled the next attempt.
        let mut waiting = item("job-actions-backoff", DownloadQueueState::Completed);
        waiting.title_id = Some("title-1".to_string());
        waiting.facet = Some("series".to_string());
        waiting.is_scryer_origin = true;
        waiting.tracked_state = Some(TrackedDownloadState::ImportPending);
        waiting.tracked_status = Some(TrackedDownloadStatus::Warning);
        waiting.import_status = Some(ImportStatus::Pending);
        waiting.import_type = Some(ImportType::SeriesDownload);
        waiting.tracked_import_retry_at = Some("2026-12-09T20:00:00+00:00".to_string());
        assert_eq!(
            derive_download_queue_display_state(&waiting),
            DownloadDisplayState::ImportPending
        );
        assert!(download_queue_item_allows_manual_import(&waiting));
        let actions = derive_download_queue_import_actions(&waiting);
        assert!(actions.manual_import_interactive);
        assert!(actions.mark_failed);
        assert!(!actions.assign_title);
        assert!(!actions.ignore);
        // The waiting attempt can also run now; the same rule decides both.
        assert!(actions.retry_import_now);
        assert!(download_queue_item_allows_retry_import_now(&waiting));

        // A movie imports without the dialog.
        let mut movie = waiting.clone();
        movie.facet = Some("movie".to_string());
        assert!(derive_download_queue_import_actions(&movie).manual_import_direct);

        // A pending import with no backoff is about to run on its own.
        let mut about_to_run = waiting.clone();
        about_to_run.tracked_import_retry_at = None;
        about_to_run.tracked_status = Some(TrackedDownloadStatus::Ok);
        assert!(!download_queue_item_allows_manual_import(&about_to_run));
        assert!(!download_queue_item_allows_retry_import_now(&about_to_run));

        // Once the attempt runs, nothing new may start against it.
        let mut running = waiting.clone();
        running.tracked_state = Some(TrackedDownloadState::Importing);
        running.import_status = Some(ImportStatus::Running);
        assert!(!download_queue_item_allows_manual_import(&running));
        assert!(!download_queue_item_allows_retry_import_now(&running));

        // A manual import the operator already queued owns the row.
        let mut manual_queued = waiting.clone();
        manual_queued.import_type = Some(ImportType::ManualImport);
        assert!(!download_queue_item_allows_manual_import(&manual_queued));
        assert!(!download_queue_item_allows_retry_import_now(&manual_queued));
        manual_queued.import_status = Some(ImportStatus::Processing);
        assert!(!download_queue_item_allows_manual_import(&manual_queued));
        assert!(!download_queue_item_allows_retry_import_now(&manual_queued));

        // A row on its way out of the client is left alone.
        let mut removing = waiting.clone();
        removing.delete_status = Some(scryer_domain::DownloadQueueDeleteStatus::Queued);
        assert_eq!(
            derive_download_queue_display_state(&removing),
            DownloadDisplayState::Removing
        );
        assert!(!download_queue_item_allows_manual_import(&removing));
        assert!(!download_queue_item_allows_retry_import_now(&removing));

        // A download blocked for the operator is not waiting on a backoff.
        let mut blocked = waiting.clone();
        blocked.tracked_state = Some(TrackedDownloadState::ImportBlocked);
        assert!(!derive_download_queue_import_actions(&blocked).retry_import_now);
    }

    #[test]
    fn an_import_failure_outranks_the_imported_seeding_projection() {
        let mut queue_item = item("job-seeding-import-failed", DownloadQueueState::Completed);
        queue_item.tracked_state = Some(TrackedDownloadState::ImportedSeeding);
        queue_item.import_status = Some(ImportStatus::Failed);

        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::ImportFailed
        );
    }

    #[test]
    fn a_terminal_failure_outranks_a_warning_when_observations_disagree() {
        let warned = item("job-1", DownloadQueueState::Warning);
        let mut failed = item("job-1", DownloadQueueState::Failed);
        failed.progress_percent = 0;

        let merged = dedupe_download_queue_items(vec![warned, failed]);

        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].state, DownloadQueueState::Failed);
    }

    /// Skipped because the library already holds an equal or better file, and
    /// Scryer settled the download as imported: nothing is left to decide, so
    /// the row is history rather than a failed import waiting in Import.
    #[test]
    fn a_skip_on_an_imported_download_is_history_not_an_import_failure() {
        let mut queue_item = item("job-already-imported", DownloadQueueState::Completed);
        queue_item.import_status = Some(ImportStatus::Skipped);
        queue_item.tracked_state = Some(TrackedDownloadState::Imported);

        let classified = classify_download_queue_item(&queue_item);

        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::Completed
        );
        assert_eq!(classified.bucket, DownloadQueueBucket::HistorySuccess);
        assert!(
            !crate::app_usecase_integration::matches_download_import_filter(
                &queue_item,
                crate::DownloadImportFilter::Attention
            )
        );
    }

    /// A rejected import whose download Scryer already failed (blocklisted and
    /// replaced) is failed history, not an Import row.
    #[test]
    fn a_rejected_import_on_a_failed_download_is_failed_history() {
        for import_status in [ImportStatus::Failed, ImportStatus::Skipped] {
            let mut queue_item = item("job-rejected", DownloadQueueState::Completed);
            queue_item.import_status = Some(import_status);
            queue_item.tracked_state = Some(TrackedDownloadState::Failed);

            assert_eq!(
                derive_download_queue_display_state(&queue_item),
                DownloadDisplayState::Failed
            );
            assert_eq!(
                classify_download_queue_item(&queue_item).bucket,
                DownloadQueueBucket::HistoryFailed
            );
        }
    }

    /// Only a settled outcome moves the row: a failure on an imported download
    /// came after the outcome and still shows, and an undecided download still
    /// waits in Import.
    #[test]
    fn unsettled_or_later_import_failures_stay_in_import() {
        let mut later_failure = item("job-later-failure", DownloadQueueState::Completed);
        later_failure.import_status = Some(ImportStatus::Failed);
        later_failure.tracked_state = Some(TrackedDownloadState::Imported);
        assert_eq!(
            derive_download_queue_display_state(&later_failure),
            DownloadDisplayState::ImportFailed
        );

        let mut undecided = item("job-undecided", DownloadQueueState::Completed);
        undecided.import_status = Some(ImportStatus::Skipped);
        assert_eq!(
            derive_download_queue_display_state(&undecided),
            DownloadDisplayState::ImportFailed
        );
        assert!(
            crate::app_usecase_integration::matches_download_import_filter(
                &undecided,
                crate::DownloadImportFilter::Attention
            )
        );
    }

    #[test]
    fn ignored_state_overrides_a_stale_failed_import_overlay() {
        let mut queue_item = item("job-ignored", DownloadQueueState::Failed);
        queue_item.import_status = Some(ImportStatus::Failed);
        queue_item.tracked_state = Some(TrackedDownloadState::Ignored);

        let classified = classify_download_queue_item(&queue_item);

        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::Ignored
        );
        assert_eq!(classified.bucket, DownloadQueueBucket::HistorySuccess);
    }

    #[test]
    fn source_provider_label_prefers_a_name_and_never_returns_a_url() {
        assert_eq!(
            source_provider_label(
                Some("Fixture Indexer"),
                Some("https://indexer.example/api?t=get&apikey=secret"),
            )
            .as_deref(),
            Some("Fixture Indexer")
        );
        assert_eq!(
            source_provider_label(
                None,
                Some("https://indexer.example/api?t=get&apikey=secret"),
            )
            .as_deref(),
            Some("indexer.example")
        );
        assert_eq!(
            source_provider_label(None, Some("Historic RSS Indexer")).as_deref(),
            Some("Historic RSS Indexer")
        );
    }

    #[test]
    fn apply_tracked_download_queue_metadata_prefers_source_release_title() {
        let mut queue_item = item("job-1", DownloadQueueState::Downloading);
        queue_item.title_name = "Ironclad".to_string();
        let tracked = crate::tracked_downloads::TrackedDownload {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            id: "nzbget:job-1".to_string(),
            client_id: "client-1".to_string(),
            client_type: "nzbget".to_string(),
            client_item: queue_item.clone(),
            completed_source: None,
            state: TrackedDownloadState::Downloading,
            status: TrackedDownloadStatus::Ok,
            status_messages: Vec::new(),
            title_id: Some("title-1".to_string()),
            facet: crate::RecordedFacet::Known(scryer_domain::MediaFacet::Movie),
            source_title: Some("Ironclad.1997.2160p.UHD.BluRay.x265-GRP".to_string()),
            indexer: None,
            job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
            added_at: None,
            notified_manual_interaction: false,
            match_type: TitleMatchType::Submission,
            is_trackable: true,
            import_attempted: false,
            waiting_for_completed_history: false,
            path_missing_since: None,
            no_video_import_retry: None,
            import_execution_retry: None,
            stalled_import_passes: 0,
            import_hold: None,
            skip_reacquire_on_failure: false,
            manual_failure_cleanup: false,
            blocklist_confirmation_failed: false,
            burned_by_import_gate: false,
            snapshot_missing_since: None,
            retained_in_client_after_cleanup: false,
            failed_without_grab_recheck: None,
        };
        let metadata = tracked_download_queue_snapshot(&tracked);

        apply_tracked_download_queue_metadata(&mut queue_item, &metadata);

        assert_eq!(
            queue_item.title_name,
            "Ironclad.1997.2160p.UHD.BluRay.x265-GRP"
        );
    }

    // ── queue seeding progress ─────────────────────────────────────────────

    fn seeding_item(snapshot: scryer_domain::DownloadSeedingSnapshot) -> DownloadQueueItem {
        let mut item = item("torrent-1", DownloadQueueState::Completed);
        item.client_type = "qbittorrent".to_string();
        item.seeding = Some(snapshot);
        item
    }

    #[test]
    fn a_usenet_row_has_no_seeding_state() {
        // `can_remove` is reported by usenet clients too, so it alone must not
        // make a row look like a torrent.
        let item = seeding_item(scryer_domain::DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            ..Default::default()
        });
        assert_eq!(crate::derive_download_seeding_state(&item), None);

        let mut bare = item.clone();
        bare.seeding = None;
        assert_eq!(crate::derive_download_seeding_state(&bare), None);
    }

    #[test]
    fn a_torrent_still_downloading_is_not_reported_as_seeding() {
        let mut item = seeding_item(scryer_domain::DownloadSeedingSnapshot {
            // Every audited plugin reports `Some(false)` for an incomplete
            // payload; that means "not finished", not "still seeding".
            can_remove: Some(false),
            can_move_files: Some(false),
            seed_ratio: Some(0.0),
            ..Default::default()
        });
        item.state = DownloadQueueState::Downloading;
        item.progress_percent = 42;
        assert_eq!(
            crate::derive_download_seeding_state(&item),
            Some(crate::DownloadSeedingState::None)
        );
    }

    #[test]
    fn seeding_progress_reads_the_goal_beside_the_observation() {
        let unmet = seeding_item(scryer_domain::DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(0.8),
            seed_goal_ratio: Some(2.0),
            ..Default::default()
        });
        assert_eq!(
            crate::derive_download_seeding_state(&unmet),
            Some(crate::DownloadSeedingState::Seeding)
        );

        let met = seeding_item(scryer_domain::DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.1),
            seed_goal_ratio: Some(2.0),
            ..Default::default()
        });
        assert_eq!(
            crate::derive_download_seeding_state(&met),
            Some(crate::DownloadSeedingState::GoalMet)
        );
    }

    #[test]
    fn a_client_verdict_alone_still_drives_the_badge_when_no_profile_applied() {
        let done = seeding_item(scryer_domain::DownloadSeedingSnapshot {
            can_remove: Some(true),
            seed_ratio: Some(1.1),
            ..Default::default()
        });
        assert_eq!(
            crate::derive_download_seeding_state(&done),
            Some(crate::DownloadSeedingState::GoalMet)
        );

        let unknown = seeding_item(scryer_domain::DownloadSeedingSnapshot {
            can_remove: None,
            seed_ratio: Some(1.1),
            ..Default::default()
        });
        assert_eq!(
            crate::derive_download_seeding_state(&unknown),
            Some(crate::DownloadSeedingState::Seeding)
        );
    }

    #[test]
    fn the_private_rail_and_seed_forever_are_visible_in_the_queue() {
        let private = seeding_item(scryer_domain::DownloadSeedingSnapshot {
            can_remove: Some(true),
            is_private: Some(true),
            seed_ratio: Some(4.0),
            ..Default::default()
        });
        assert_eq!(
            crate::derive_download_seeding_state(&private),
            Some(crate::DownloadSeedingState::HeldPrivate)
        );

        let forever = seeding_item(scryer_domain::DownloadSeedingSnapshot {
            can_remove: Some(true),
            seed_ratio: Some(4.0),
            seed_goal_ratio: Some(1.0),
            never_remove: true,
            ..Default::default()
        });
        assert_eq!(
            crate::derive_download_seeding_state(&forever),
            Some(crate::DownloadSeedingState::NeverRemove)
        );
    }

    #[test]
    fn a_live_row_without_an_observation_inherits_the_tracked_one() {
        let mut queue_item = item("job-1", DownloadQueueState::Completed);
        assert!(queue_item.seeding.is_none());
        let mut tracked = tracked_for_dispatch("qbittorrent:job-1");
        tracked.client_item.seeding = Some(scryer_domain::DownloadSeedingSnapshot {
            can_remove: Some(false),
            seed_ratio: Some(1.1),
            seed_goal_ratio: Some(2.0),
            ..Default::default()
        });
        let metadata = tracked_download_queue_snapshot(&tracked);

        apply_tracked_download_queue_metadata(&mut queue_item, &metadata);

        assert_eq!(
            queue_item
                .seeding
                .as_ref()
                .and_then(|seeding| seeding.seed_ratio),
            Some(1.1)
        );

        // A live observation is never replaced by the tracked copy.
        let mut fresher = item("job-1", DownloadQueueState::Completed);
        fresher.seeding = Some(scryer_domain::DownloadSeedingSnapshot {
            seed_ratio: Some(2.6),
            ..Default::default()
        });
        apply_tracked_download_queue_metadata(&mut fresher, &metadata);
        assert_eq!(
            fresher
                .seeding
                .as_ref()
                .and_then(|seeding| seeding.seed_ratio),
            Some(2.6)
        );
    }

    #[test]
    fn a_row_parked_by_the_gate_reports_seeding_even_with_a_silent_client() {
        // `ImportedSeeding` only exists because the gate held this torrent, so
        // the row is a torrent regardless of what the client will admit to.
        let mut item = seeding_item(scryer_domain::DownloadSeedingSnapshot::default());
        item.tracked_state = Some(TrackedDownloadState::ImportedSeeding);
        assert_eq!(
            crate::derive_download_seeding_state(&item),
            Some(crate::DownloadSeedingState::Seeding)
        );
    }

    /// A deleted title's settled row and the live row of a re-grab of the same
    /// torrent, sharing one id string. Returns the tracker and both cache keys.
    fn settled_and_live_siblings() -> (
        crate::tracked_downloads::TrackedDownloadService,
        scryer_domain::download_identity::DownloadId,
        scryer_domain::download_identity::DownloadId,
    ) {
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let settled = tracker.insert_for_tests(reconcile_row(
            Some("title-1"),
            TrackedDownloadState::Imported,
        ));
        let live = tracker.insert_for_tests(reconcile_row(
            Some("title-2"),
            TrackedDownloadState::Downloading,
        ));
        (tracker, settled, live)
    }

    fn row_debug(
        tracker: &crate::tracked_downloads::TrackedDownloadService,
        download_id: scryer_domain::download_identity::DownloadId,
    ) -> String {
        format!(
            "{:?}",
            tracker
                .get_by_download_id(download_id)
                .expect("tracked download should remain cached")
        )
    }

    async fn run_tracked_command(
        app: &crate::AppUseCase,
        actor: &scryer_domain::User,
        tracker: &mut crate::tracked_downloads::TrackedDownloadService,
        command: crate::tracked_downloads::TrackedDownloadCommand,
    ) {
        let mut in_flight = std::collections::HashSet::new();
        let (work_tx, _work_rx) = tokio::sync::mpsc::unbounded_channel();
        super::handle_tracked_download_command(
            app,
            actor,
            tracker,
            &mut in_flight,
            &work_tx,
            command,
        )
        .await;
    }

    #[tokio::test]
    async fn title_delete_reconciliation_is_idle_without_changes_and_retries_read_errors() {
        crate::test_wait::within_deadline("binding reconciliation", async {
            use crate::DownloadRegistryRepository;
            use std::sync::atomic::Ordering;
            let (base, _) = crate::lib_tests::bootstrap();
            let registry =
                std::sync::Arc::new(crate::lib_tests::RecordingDownloadRegistry::default());
            let app = base
                .with_test_overrides(|services| services.with_download_registry(registry.clone()));
            let (tracker, old, live) = settled_and_live_siblings();
            let mut runtime = super::TrackedDownloadRuntimeState::new();
            runtime.tracker = tracker;
            // Validation in progress must not evict rows or completed work.
            app.runtime
                .acquisition
                .titles_in_deletion
                .write()
                .unwrap()
                .insert("title-1".into());
            super::reconcile_retired_tracked_downloads(&app, &mut runtime).await;
            assert!(runtime.tracker.get_by_download_id(old).is_some());
            super::reconcile_retired_tracked_downloads(&app, &mut runtime).await;
            assert_eq!(registry.ended_binding_reads.load(Ordering::SeqCst), 1);
            registry.end_binding(&old).await.unwrap();
            app.runtime
                .acquisition
                .invalidate_download_registry_observations();
            registry
                .fail_ended_binding_reads
                .store(true, Ordering::SeqCst);
            super::reconcile_retired_tracked_downloads(&app, &mut runtime).await;
            assert!(runtime.tracker.get_by_download_id(old).is_some());
            assert!(runtime.tracker.get_by_download_id(live).is_some());
            registry
                .fail_ended_binding_reads
                .store(false, Ordering::SeqCst);
            super::reconcile_retired_tracked_downloads(&app, &mut runtime).await;
            assert!(runtime.tracker.get_by_download_id(old).is_none());
            assert!(runtime.tracker.get_by_download_id(live).is_some());
            assert_eq!(registry.ended_binding_reads.load(Ordering::SeqCst), 3);
            // An arriving row is checked even after this generation settled.
            let late = runtime.tracker.insert_for_tests(reconcile_row(
                Some("title-3"),
                TrackedDownloadState::ImportPending,
            ));
            registry.end_binding(&late).await.unwrap();
            super::reconcile_retired_tracked_downloads(&app, &mut runtime).await;
            assert!(runtime.tracker.get_by_download_id(late).is_none());
            assert!(runtime.tracker.get_by_download_id(live).is_some());
            assert_eq!(registry.ended_binding_reads.load(Ordering::SeqCst), 4);
        })
        .await;
    }

    #[tokio::test]
    async fn title_delete_forget_is_serviced_during_snapshot_collection() {
        let (app, actor) = crate::lib_tests::bootstrap();
        let (tracker, settled, live) = settled_and_live_siblings();
        let (commands, mut command_rx) = tokio::sync::mpsc::channel(4);
        let (started_tx, started_rx) = tokio::sync::oneshot::channel();
        let (finish_tx, finish_rx) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(async move {
            let mut runtime = super::TrackedDownloadRuntimeState::new();
            runtime.tracker = tracker;
            let (result_tx, _result_rx) = tokio::sync::mpsc::unbounded_channel();
            let generation = app.runtime.acquisition.download_registry_generation();
            let collection = async move {
                started_tx.send(()).unwrap();
                finish_rx.await.unwrap()
            };
            let result = super::await_snapshot_servicing_commands(
                &app,
                &actor,
                &mut runtime,
                &result_tx,
                &mut command_rx,
                &mut true,
                &tokio_util::sync::CancellationToken::new(),
                collection,
            )
            .await;
            assert_eq!(result, Some(()));
            assert_ne!(
                generation,
                app.runtime.acquisition.download_registry_generation()
            );
            assert!(runtime.tracker.get_by_download_id(settled).is_none());
            assert!(runtime.tracker.get_by_download_id(live).is_some());
        });
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            started_rx.await.unwrap();
            commands
                .send(
                    crate::tracked_downloads::TrackedDownloadCommand::ForgetMany {
                        title_ids: vec!["title-1".into()],
                        download_ids: vec![settled],
                    },
                )
                .await
                .unwrap();
            // The ordered reply proves ForgetMany ran while collection was blocked.
            let (reply, response) = tokio::sync::oneshot::channel();
            commands
                .send(
                    crate::tracked_downloads::TrackedDownloadCommand::ForgetForTitle {
                        title_id: "title-1".into(),
                        download_ids: vec![settled],
                        reply,
                    },
                )
                .await
                .unwrap();
            assert!(response.await.unwrap().unwrap().is_empty());
            finish_tx.send(()).unwrap();
            task.await.unwrap();
        })
        .await
        .expect("poller must service commands without completing the client read");
    }

    #[tokio::test]
    async fn title_delete_forget_many_preserves_regrab_with_shared_client_id() {
        let (app, actor) = crate::lib_tests::bootstrap();
        let (mut tracker, settled, live) = settled_and_live_siblings();
        let live_before = row_debug(&tracker, live);
        run_tracked_command(
            &app,
            &actor,
            &mut tracker,
            crate::tracked_downloads::TrackedDownloadCommand::ForgetMany {
                title_ids: vec!["title-1".into()],
                download_ids: vec![settled],
            },
        )
        .await;
        assert!(tracker.get_by_download_id(settled).is_none());
        assert_eq!(row_debug(&tracker, live), live_before);
    }

    #[tokio::test]
    async fn forget_for_title_command_drops_the_deleted_titles_row_and_keeps_the_regrab() {
        use crate::tracked_downloads::TrackedDownloadCommand;
        let (app, actor) = crate::lib_tests::bootstrap();
        for _ in 0..16 {
            let (mut tracker, settled, live) = settled_and_live_siblings();
            let live_before = row_debug(&tracker, live);
            let (reply, response) = tokio::sync::oneshot::channel();
            run_tracked_command(
                &app,
                &actor,
                &mut tracker,
                TrackedDownloadCommand::ForgetForTitle {
                    title_id: "title-1".to_string(),
                    download_ids: Vec::new(),
                    reply,
                },
            )
            .await;
            let removed = response.await.expect("reply").expect("forget for title");
            assert_eq!(removed, vec![settled]);
            assert!(tracker.get_by_download_id(settled).is_none());
            assert_eq!(row_debug(&tracker, live), live_before);
        }
    }

    #[test]
    fn resolve_tracked_command_target_never_falls_back_past_a_canonical_id() {
        for _ in 0..16 {
            let (tracker, settled, live) = settled_and_live_siblings();

            // A cached canonical id names its own row, whichever shares the string.
            assert_eq!(
                super::resolve_tracked_command_target_for_download(
                    &tracker,
                    Some(&settled),
                    SHARED_TORRENT_ID,
                ),
                (SHARED_TORRENT_ID.to_string(), Some(settled))
            );
            assert_eq!(
                super::resolve_tracked_command_target_for_download(
                    &tracker,
                    Some(&live),
                    SHARED_TORRENT_ID,
                ),
                (SHARED_TORRENT_ID.to_string(), Some(live))
            );

            // An uncached canonical id has no target, even though the id string
            // it came with matches two cached rows.
            assert_eq!(
                super::resolve_tracked_command_target_for_download(
                    &tracker,
                    Some(&scryer_domain::download_identity::DownloadId::new()),
                    SHARED_TORRENT_ID,
                ),
                (SHARED_TORRENT_ID.to_string(), None)
            );

            // Without a canonical id the string path runs, and prefers the row
            // that is not import-settled.
            assert_eq!(
                super::resolve_tracked_command_target_for_download(
                    &tracker,
                    None,
                    SHARED_TORRENT_ID,
                ),
                (SHARED_TORRENT_ID.to_string(), Some(live))
            );
            assert_eq!(
                super::resolve_tracked_command_target_for_download(
                    &tracker,
                    None,
                    "download:client-a:qbittorrent:unknown",
                ),
                ("download:client-a:qbittorrent:unknown".to_string(), None)
            );
        }
    }

    #[test]
    fn resolve_cached_download_id_prefers_the_row_that_is_not_import_settled() {
        for settled_state in [
            TrackedDownloadState::Imported,
            TrackedDownloadState::ImportedSeeding,
            TrackedDownloadState::Failed,
            TrackedDownloadState::Ignored,
        ] {
            for _ in 0..16 {
                let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
                tracker.insert_for_tests(reconcile_row(Some("title-1"), settled_state));
                let live = tracker.insert_for_tests(reconcile_row(
                    Some("title-2"),
                    TrackedDownloadState::Downloading,
                ));
                assert_eq!(
                    tracker.resolve_cached_download_id(SHARED_TORRENT_ID),
                    Some(live)
                );
                assert_eq!(
                    tracker.resolve_cached_id(SHARED_TORRENT_ID).as_deref(),
                    Some(SHARED_TORRENT_ID)
                );
            }
        }
    }

    #[tokio::test]
    async fn title_delete_late_worker_result_cannot_revive_a_removed_title() {
        let (app, _) = crate::lib_tests::bootstrap();
        let (mut tracker, settled, live) = settled_and_live_siblings();
        let settled_before = row_debug(&tracker, settled);
        let mut finished = tracker.get_by_download_id(live).unwrap().clone();
        finished.state = TrackedDownloadState::Imported;
        let mut in_flight = std::collections::HashSet::from([SHARED_TORRENT_ID.to_string()]);
        let deferred = super::handle_tracked_download_background_work_result(
            &app,
            &mut tracker,
            &mut in_flight,
            super::TrackedDownloadBackgroundWorkResult {
                download_id: live,
                id: SHARED_TORRENT_ID.to_string(),
                kind: TrackedDownloadBackgroundWorkKind::Import,
                outcome: Ok(finished),
                elapsed: std::time::Duration::ZERO,
            },
        )
        .await;
        assert!(deferred.is_none());
        assert!(in_flight.is_empty());
        assert!(tracker.get_by_download_id(live).is_none());
        assert_eq!(row_debug(&tracker, settled), settled_before);
    }

    #[tokio::test]
    async fn title_delete_worker_result_waits_for_ownership_read_recovery() {
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            let (mut app, actor) = crate::lib_tests::bootstrap();
            let titles = std::sync::Arc::new(crate::lib_tests::MockTitleRepo::default());
            let title = app
                .add_title(
                    &actor,
                    crate::NewTitle {
                        name: "Synthetic completed download".into(),
                        facet: scryer_domain::MediaFacet::Movie,
                        monitored: false,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            crate::TitleRepository::create(titles.as_ref(), title.clone())
                .await
                .unwrap();
            app.services.catalog.titles = titles.clone();
            assert!(
                app.services
                    .catalog
                    .titles
                    .get_by_id(&title.id)
                    .await
                    .unwrap()
                    .is_some()
            );
            let mut runtime = super::TrackedDownloadRuntimeState::new();
            let mut tracked = reconcile_row(Some(&title.id), TrackedDownloadState::Importing);
            tracked.job_protocol = crate::tracked_downloads::DownloadJobProtocol::Usenet;
            tracked.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from("worker in progress")];
            let download_id = runtime.tracker.insert_for_tests(tracked);
            let mut finished = runtime
                .tracker
                .get_by_download_id(download_id)
                .unwrap()
                .clone();
            finished.state = TrackedDownloadState::Imported;
            finished.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from("finished once")];
            let client_item_id = finished.client_item.download_client_item_id.clone();
            runtime
                .tracked_work_in_flight
                .insert(SHARED_TORRENT_ID.into());
            titles
                .fail_get_by_id
                .store(true, std::sync::atomic::Ordering::SeqCst);
            let deferred = super::handle_tracked_download_background_work_result(
                &app,
                &mut runtime.tracker,
                &mut runtime.tracked_work_in_flight,
                super::TrackedDownloadBackgroundWorkResult {
                    download_id,
                    id: SHARED_TORRENT_ID.into(),
                    kind: TrackedDownloadBackgroundWorkKind::Import,
                    outcome: Ok(finished),
                    elapsed: std::time::Duration::ZERO,
                },
            )
            .await
            .expect("failed ownership read retains the finished result");
            runtime.deferred_work_results.push(deferred);
            super::retry_deferred_tracked_download_work_results(&app, &mut runtime).await;
            assert_eq!(runtime.deferred_work_results.len(), 1);
            assert!(runtime.tracked_work_in_flight.contains(SHARED_TORRENT_ID));
            assert_eq!(
                runtime
                    .tracker
                    .get_by_download_id(download_id)
                    .unwrap()
                    .state,
                TrackedDownloadState::Importing
            );

            titles
                .fail_get_by_id
                .store(false, std::sync::atomic::Ordering::SeqCst);
            super::retry_deferred_tracked_download_work_results(&app, &mut runtime).await;
            assert!(runtime.deferred_work_results.is_empty());
            assert!(runtime.tracked_work_in_flight.is_empty());
            // Successful terminal cleanup removes the tracker row, but the
            // completed result must still publish its Imported projection.
            assert!(runtime.tracker.get_by_download_id(download_id).is_none());
            let settled =
                crate::test_wait::wait_for("recovered result publishes completed item", || async {
                    app.runtime
                        .acquisition
                        .download_queue_snapshot
                        .snapshot()
                        .await
                        .items
                        .iter()
                        .find(|item| {
                            item.download_client_item_id == client_item_id
                                && item.tracked_state == Some(TrackedDownloadState::Imported)
                        })
                        .cloned()
                })
                .await;
            assert_eq!(settled.tracked_state, Some(TrackedDownloadState::Imported));
        })
        .await
        .expect("ownership recovery should settle the existing result");
    }

    #[tokio::test]
    async fn manual_blocklist_worker_failure_does_not_authorize_terminal_cleanup() {
        let (app, actor) = crate::lib_tests::bootstrap();
        let title = app
            .add_title(
                &actor,
                crate::NewTitle {
                    name: "Synthetic live download".into(),
                    facet: scryer_domain::MediaFacet::Movie,
                    monitored: false,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let (mut tracker, settled, live) = settled_and_live_siblings();
        tracker.get_mut_by_download_id(live).unwrap().title_id = Some(title.id.clone());
        let settled_before = row_debug(&tracker, settled);
        let tracked = tracker.get_mut_by_download_id(live).unwrap();
        tracked.manual_failure_cleanup = true;
        tracked.state = TrackedDownloadState::FailedPending;
        let mut in_flight = std::collections::HashSet::from([SHARED_TORRENT_ID.to_string()]);
        let deferred = super::handle_tracked_download_background_work_result(
            &app,
            &mut tracker,
            &mut in_flight,
            super::TrackedDownloadBackgroundWorkResult {
                download_id: live,
                id: SHARED_TORRENT_ID.to_string(),
                kind: TrackedDownloadBackgroundWorkKind::Failed,
                outcome: Err("worker failed before confirming blocklist".into()),
                elapsed: std::time::Duration::ZERO,
            },
        )
        .await;
        assert!(deferred.is_none());
        assert!(in_flight.is_empty());
        assert_eq!(
            tracker.get_by_download_id(live).unwrap().state,
            TrackedDownloadState::FailedPending
        );
        assert_eq!(row_debug(&tracker, settled), settled_before);
    }

    #[tokio::test]
    async fn background_work_result_merges_into_its_own_row_and_leaves_the_sibling_untouched() {
        let (app, actor) = crate::lib_tests::bootstrap();
        let title = app
            .add_title(
                &actor,
                crate::NewTitle {
                    name: "Synthetic live download".into(),
                    facet: scryer_domain::MediaFacet::Movie,
                    monitored: false,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        for _ in 0..16 {
            let (mut tracker, settled, live) = settled_and_live_siblings();
            tracker.get_mut_by_download_id(live).unwrap().title_id = Some(title.id.clone());
            let settled_before = row_debug(&tracker, settled);

            let mut finished = tracker.get_by_download_id(live).expect("live row").clone();
            finished.state = TrackedDownloadState::ImportPending;
            finished.status = TrackedDownloadStatus::Warning;
            finished.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from("worker finished".to_string())];

            let mut in_flight = std::collections::HashSet::from([SHARED_TORRENT_ID.to_string()]);
            let deferred = super::handle_tracked_download_background_work_result(
                &app,
                &mut tracker,
                &mut in_flight,
                super::TrackedDownloadBackgroundWorkResult {
                    download_id: live,
                    id: SHARED_TORRENT_ID.to_string(),
                    kind: TrackedDownloadBackgroundWorkKind::Import,
                    outcome: Ok(finished),
                    elapsed: std::time::Duration::ZERO,
                },
            )
            .await;
            assert!(deferred.is_none());
            assert!(in_flight.is_empty());
            let merged = tracker.get_by_download_id(live).expect("live row");
            assert_eq!(merged.state, TrackedDownloadState::ImportPending);
            assert_eq!(crate::tracked_downloads::status_texts(&merged.status_messages), vec!["worker finished".to_string()]);
            assert_eq!(merged.title_id.as_deref(), Some(title.id.as_str()));
            assert_eq!(row_debug(&tracker, settled), settled_before);
        }
    }

    /// A download waiting out an execution backoff after `passes` stalled
    /// passes, with its next attempt well in the future.
    fn waiting_in_backoff(passes: u32) -> crate::tracked_downloads::TrackedDownload {
        let mut td = tracked_for_dispatch(SHARED_TORRENT_ID);
        td.stalled_import_passes = passes;
        td.import_execution_retry = Some(crate::tracked_downloads::ImportExecutionRetryState {
            attempts: 3,
            next_retry_at: Utc::now() + Duration::hours(1), cause: crate::tracked_downloads::RetryCause::Failure,
        });
        td
    }

    async fn send_retry_import(
        app: &crate::AppUseCase,
        actor: &scryer_domain::User,
        tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    ) -> crate::AppResult<()> {
        let (reply, response) = tokio::sync::oneshot::channel();
        run_tracked_command(
            app,
            actor,
            tracker,
            crate::tracked_downloads::TrackedDownloadCommand::RetryImport {
                id: SHARED_TORRENT_ID.to_string(),
                reply,
            },
        )
        .await;
        response.await.expect("reply")
    }

    #[tokio::test]
    async fn retry_now_ends_the_backoff_so_the_next_pass_dispatches_the_import() {
        let (app, actor) = crate::lib_tests::bootstrap();
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let download_id = tracker.insert_for_tests(waiting_in_backoff(3));
        assert!(
            prepare_tracked_download_background_work_dispatch(&mut tracker, download_id).is_none(),
            "the backoff holds the import back"
        );

        send_retry_import(&app, &actor, &mut tracker)
            .await
            .expect("an import waiting out its backoff can run now");

        // Like the operator's retry of a blocked import: the backoff and the
        // stalled-pass count start again, and nothing is dispatched here.
        let td = tracker.get_by_download_id(download_id).expect("row");
        assert_eq!(td.state, TrackedDownloadState::ImportPending);
        assert_eq!(td.import_retry_at(), None);
        assert_eq!(td.stalled_import_passes, 0);
        let (kind, _) = prepare_tracked_download_background_work_dispatch(&mut tracker, download_id)
            .expect("the next pass dispatches the import");
        assert_eq!(kind, TrackedDownloadBackgroundWorkKind::Import);
    }

    /// A download blocked before any import ran, because its source refused
    /// the read, goes back to the source check when the operator retries it.
    #[tokio::test]
    async fn retrying_a_source_fault_block_reads_the_source_again() {
        let (app, actor) = crate::lib_tests::bootstrap();
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let mut td = tracked_for_dispatch(SHARED_TORRENT_ID);
        td.block_import_for_source_fault(
            scryer_domain::ImportSourceFault::SignInRefused,
            "the server refused the sign-in",
        );
        let download_id = tracker.insert_for_tests(td);

        send_retry_import(&app, &actor, &mut tracker)
            .await
            .expect("the operator can retry");

        let td = tracker.get_by_download_id(download_id).expect("row");
        assert_eq!(td.state, TrackedDownloadState::Downloading);
        assert_eq!(td.source_fault(), None);
        assert_eq!(td.import_retry_at(), None);
    }

    #[tokio::test]
    async fn retry_now_refuses_while_another_import_holds_the_source() {
        let (app, actor) = crate::lib_tests::bootstrap();
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        let td = waiting_in_backoff(2);
        let (client_id, client_type, item_id) = (
            td.client_id.clone(),
            td.client_type.clone(),
            td.client_item.download_client_item_id.clone(),
        );
        let download_id = tracker.insert_for_tests(td);
        let held = app
            .runtime
            .imports
            .execution_coordinator
            .acquire_source_then_preparation(&client_id, &client_type, &item_id)
            .await;

        let error = send_retry_import(&app, &actor, &mut tracker)
            .await
            .expect_err("a manual import holds the source");
        assert_eq!(
            error.validation_reason().and_then(crate::ImportReason::parse),
            Some(crate::ImportReason::DownloadAlreadyBeingImported),
            "{error:?}"
        );
        // Nothing changed: the import keeps waiting, so no second run starts.
        let td = tracker.get_by_download_id(download_id).expect("row");
        assert!(td.import_retry_at().is_some());
        assert_eq!(td.stalled_import_passes, 2);
        assert!(prepare_tracked_download_background_work_dispatch(&mut tracker, download_id).is_none());

        drop(held);
        send_retry_import(&app, &actor, &mut tracker)
            .await
            .expect("once the source is free the retry runs");
        assert!(prepare_tracked_download_background_work_dispatch(&mut tracker, download_id).is_some());
    }

    #[tokio::test]
    async fn history_retry_addresses_the_row_of_the_claimed_download_id() {
        use crate::tracked_downloads::TrackedDownloadCommand;
        let (app, actor) = crate::lib_tests::bootstrap();
        for _ in 0..8 {
            // The retry claimed the settled row's download, while the id
            // string alone would prefer its unsettled sibling.
            let (mut tracker, settled, live) = settled_and_live_siblings();
            let live_before = row_debug(&tracker, live);
            let mut in_flight = std::collections::HashSet::new();
            let (work_tx, _work_rx) = tokio::sync::mpsc::unbounded_channel();

            let (reply, response) = tokio::sync::oneshot::channel();
            super::handle_tracked_download_command(
                &app,
                &actor,
                &mut tracker,
                &mut in_flight,
                &work_tx,
                TrackedDownloadCommand::BeginHistoryRetry {
                    id: SHARED_TORRENT_ID.to_string(),
                    download_id: settled,
                    reply,
                },
            )
            .await;
            let snapshot = response
                .await
                .expect("reply")
                .expect("begin")
                .expect("snapshot of the claimed row");
            assert_eq!(snapshot.download_id, settled);
            assert!(in_flight.contains(SHARED_TORRENT_ID));

            let (reply, response) = tokio::sync::oneshot::channel();
            super::handle_tracked_download_command(
                &app,
                &actor,
                &mut tracker,
                &mut in_flight,
                &work_tx,
                TrackedDownloadCommand::PublishHistoryRetry {
                    id: SHARED_TORRENT_ID.to_string(),
                    download_id: settled,
                    reply,
                },
            )
            .await;
            response.await.expect("reply").expect("publish");
            assert_eq!(
                reconciled_state(&tracker, settled),
                TrackedDownloadState::Importing
            );
            assert_eq!(row_debug(&tracker, live), live_before);

            let mut finished = snapshot;
            finished.state = TrackedDownloadState::Imported;
            finished.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from("retry finished".to_string())];
            let (reply, response) = tokio::sync::oneshot::channel();
            super::handle_tracked_download_command(
                &app,
                &actor,
                &mut tracker,
                &mut in_flight,
                &work_tx,
                TrackedDownloadCommand::FinishHistoryRetry {
                    id: SHARED_TORRENT_ID.to_string(),
                    download_id: settled,
                    finished: Some(Box::new(finished)),
                    reply,
                },
            )
            .await;
            response.await.expect("reply").expect("finish");
            assert!(in_flight.is_empty());
            assert_eq!(crate::tracked_downloads::status_texts(&tracker
                    .get_by_download_id(settled)
                    .expect("claimed row")
                    .status_messages),
                vec!["retry finished".to_string()]
            );
            assert_eq!(row_debug(&tracker, live), live_before);
        }
    }

    #[tokio::test]
    async fn dismiss_import_warning_retains_client_payload_and_requires_explicit_resume() {
        crate::test_wait::within_deadline("dismiss and resume import tracking", async {
            use crate::tracked_downloads::TrackedDownloadCommand;
            let (app, actor, spy) = crate::lib_tests::bootstrap_import_tracking_spy();
            let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
            let mut row = reconcile_row(Some("title-1"), TrackedDownloadState::ImportBlocked);
            row.client_item.is_scryer_origin = true;
            // A torrent's queue item reports its info hash, not the grab's id.
            let info_hash = "0123456789abcdef0123456789abcdef01234567";
            row.client_item.download_id = Some(info_hash.to_string());
            // A post-import block must still need an explicit retry after resume.
            row.import_attempted = true;
            row.warn_kind(crate::tracked_downloads::TrackedStatusMessageKind::IdOnlyConflict,
                "Synthetic conflict must survive dismissal and resume");
            let files = tempfile::tempdir().unwrap();
            let sentinel = files.path().join("payload.mkv");
            std::fs::write(&sentinel, b"synthetic fixture payload").unwrap();
            row.completed_source = Some(scryer_domain::CompletedDownload { client_job_protocol: None,
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_type: row.client_type.clone(), client_id: row.client_id.clone(),
                download_client_item_id: row.client_item.download_client_item_id.clone(),
                download_id: Some(row.download_id.to_string()), name: "synthetic payload".into(),
                release_name: None, dest_dir: files.path().to_string_lossy().into_owned(),
                category: None, size_bytes: None, completed_at: None, parameters: vec![],
                posted_file_names: vec![], subtitle_paths: vec![],
            });
            let download_id = tracker.insert_for_tests(row);
            // The web sends whatever the queue item carries: the grab's wire
            // token, the bare id from a history row, or the client's own token.
            for (dismissed, expected_download_id) in [
                (true, download_id.to_wire()),
                (true, download_id.to_string()),
                (false, info_hash.to_string()),
            ] {
                let (reply, response) = tokio::sync::oneshot::channel();
                run_tracked_command(&app, &actor, &mut tracker,
                    TrackedDownloadCommand::SetImportTrackingDismissed {
                        id: SHARED_TORRENT_ID.to_string(), expected_download_id, dismissed, reply,
                    }).await;
                response.await.unwrap().unwrap();
                let state = if dismissed { TrackedDownloadState::ImportDismissed } else { TrackedDownloadState::ImportBlocked };
                assert_eq!(tracker.get_by_download_id(download_id).unwrap().state, state);
                assert!(tracker.get_by_download_id(download_id).unwrap().import_attempted,
                    "dismissal and resume must not clear a post-import block");
                assert!(crate::completed_download_handler::has_id_only_conflict(
                    tracker.get_by_download_id(download_id).unwrap()));
                if dismissed {
                    assert!(super::prepare_tracked_download_background_work_dispatch(&mut tracker, download_id).is_none());
                    super::finalize_tracked_terminal_state_for_download_with(&app, &mut tracker,
                        download_id, state, super::TerminalSettleTrigger::Reconcile, None).await;
                    let queue = super::tracked_download_activity_queue_item(tracker.get_by_download_id(download_id).unwrap()).queue_item();
                    assert!(!super::matches_download_import_filter(&queue, crate::DownloadImportFilter::Attention));
                    assert!(!super::matches_download_import_filter(&queue, crate::DownloadImportFilter::All));
                    assert!(super::matches_download_import_filter(&queue, crate::DownloadImportFilter::Dismissed));
                }
                spy.assert_untouched().await;
                assert_eq!(std::fs::read(&sentinel).unwrap(), b"synthetic fixture payload");
            }
            // Resume restores the block, so the blocked-row checks keep it out of
            // automatic import until the operator retries it.
            assert!(super::prepare_tracked_download_background_work_dispatch(&mut tracker, download_id).is_none());
            let td = tracker.get_mut_by_download_id(download_id).unwrap();
            let lookup = crate::completed_download_handler::CompletedDownloadLookup::from_recent_downloads(
                vec![td.completed_source.clone().unwrap()]);
            crate::completed_download_handler::check_with_lookup(&app, td, Some(&lookup)).await;
            assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
            assert!(super::prepare_tracked_download_background_work_dispatch(&mut tracker, download_id).is_none());
            spy.assert_untouched().await;
            assert_eq!(std::fs::read(&sentinel).unwrap(), b"synthetic fixture payload");
        }).await;
    }

    #[tokio::test]
    async fn dismiss_import_warning_refuses_a_stale_grab_and_import_in_flight() {
        crate::test_wait::within_deadline("dismiss import warning refusals", async {
            use crate::tracked_downloads::TrackedDownloadCommand;
            let (app, actor) = crate::lib_tests::bootstrap();
            let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
            let download_id = tracker.insert_for_tests(reconcile_row(Some("title-1"), TrackedDownloadState::ImportBlocked));
            let before = row_debug(&tracker, download_id);
            let (work_tx, _work_rx) = tokio::sync::mpsc::unbounded_channel();
            for busy in [false, true] {
                let mut in_flight = if busy { std::collections::HashSet::from([SHARED_TORRENT_ID.to_string()]) } else { Default::default() };
                let (reply, response) = tokio::sync::oneshot::channel();
                super::handle_tracked_download_command(&app, &actor, &mut tracker, &mut in_flight, &work_tx,
                    TrackedDownloadCommand::SetImportTrackingDismissed {
                        id: SHARED_TORRENT_ID.to_string(), expected_download_id: if busy { download_id.to_string() } else { scryer_domain::download_identity::DownloadId::new().to_string() },
                        dismissed: true, reply,
                    }).await;
                let error = response.await.unwrap().unwrap_err();
                assert_eq!(error.validation_reason().and_then(crate::IntegrationReason::parse), Some(if busy {
                    crate::IntegrationReason::TrackedDownloadBusyProcessing
                } else { crate::IntegrationReason::ImportTrackingDownloadChanged }));
                assert_eq!(row_debug(&tracker, download_id), before);
            }
        }).await;
    }

    #[tokio::test]
    async fn manual_blocklist_refuses_downloads_without_grab_history() {
        use crate::tracked_downloads::TrackedDownloadCommand;
        let (app, actor) = crate::lib_tests::bootstrap();
        for is_scryer_origin in [false, true] {
            for skip_reacquire in [false, true] {
                let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
                let mut row = reconcile_row(None, TrackedDownloadState::ImportBlocked);
                row.client_item.is_scryer_origin = is_scryer_origin;
                let download_id = tracker.insert_for_tests(row);
                let before = row_debug(&tracker, download_id);
                let (work_tx, mut work_rx) = tokio::sync::mpsc::unbounded_channel();
                let mut in_flight = Default::default();
                let (reply, response) = tokio::sync::oneshot::channel();
                super::handle_tracked_download_command(
                    &app,
                    &actor,
                    &mut tracker,
                    &mut in_flight,
                    &work_tx,
                    TrackedDownloadCommand::MarkFailed {
                        id: SHARED_TORRENT_ID.to_string(),
                        skip_reacquire,
                        reply,
                    },
                )
                .await;
                let error = response
                    .await
                    .unwrap()
                    .expect_err("unowned download must not report success");
                assert_eq!(
                    error.validation_reason(),
                    Some("INTEGRATION_DOWNLOAD_NOT_GRABBED")
                );
                assert_eq!(row_debug(&tracker, download_id), before);
                assert!(in_flight.is_empty());
                assert!(work_rx.try_recv().is_err());
            }
        }
    }

    #[tokio::test]
    async fn operator_commands_act_on_the_live_row_when_a_settled_sibling_shares_its_id_string() {
        use crate::tracked_downloads::TrackedDownloadCommand;
        let (app, actor) = crate::lib_tests::bootstrap();
        for _ in 0..8 {
            // No grab history: refuse without changing either sibling.
            let (mut tracker, settled, live) = settled_and_live_siblings();
            let settled_before = row_debug(&tracker, settled);
            let live_before = row_debug(&tracker, live);
            let (reply, response) = tokio::sync::oneshot::channel();
            run_tracked_command(
                &app,
                &actor,
                &mut tracker,
                TrackedDownloadCommand::MarkFailed {
                    id: SHARED_TORRENT_ID.to_string(),
                    skip_reacquire: false,
                    reply,
                },
            )
            .await;
            let error = response
                .await
                .expect("reply")
                .expect_err("unowned download");
            assert_eq!(
                error.validation_reason().and_then(crate::IntegrationReason::parse),
                Some(crate::IntegrationReason::DownloadNotGrabbed),
            );
            assert_eq!(row_debug(&tracker, live), live_before);
            assert_eq!(row_debug(&tracker, settled), settled_before);

            // Ignore.
            let (mut tracker, settled, live) = settled_and_live_siblings();
            tracker.get_mut_by_download_id(live).unwrap().job_protocol =
                crate::tracked_downloads::DownloadJobProtocol::Usenet;
            let settled_before = row_debug(&tracker, settled);
            let (reply, response) = tokio::sync::oneshot::channel();
            run_tracked_command(
                &app,
                &actor,
                &mut tracker,
                TrackedDownloadCommand::Ignore {
                    id: SHARED_TORRENT_ID.to_string(),
                    reply,
                },
            )
            .await;
            response.await.expect("reply").expect("ignore");
            // Finalize either keeps an ignored row cached as Ignored or stops
            // tracking it; with this fixture it stops tracking it.
            assert!(
                tracker.get_by_download_id(live).is_none(),
                "the live row must be the one ignored"
            );
            assert_eq!(row_debug(&tracker, settled), settled_before);

            // Forget.
            let (mut tracker, settled, live) = settled_and_live_siblings();
            let settled_before = row_debug(&tracker, settled);
            let (reply, response) = tokio::sync::oneshot::channel();
            run_tracked_command(
                &app,
                &actor,
                &mut tracker,
                TrackedDownloadCommand::Forget {
                    id: SHARED_TORRENT_ID.to_string(),
                    reply,
                },
            )
            .await;
            response.await.expect("reply").expect("forget");
            assert!(tracker.get_by_download_id(live).is_none());
            assert_eq!(row_debug(&tracker, settled), settled_before);

            // Snapshot reports the live row.
            let (mut tracker, _, _) = settled_and_live_siblings();
            let (reply, response) = tokio::sync::oneshot::channel();
            run_tracked_command(
                &app,
                &actor,
                &mut tracker,
                TrackedDownloadCommand::Snapshot {
                    ids: vec![SHARED_TORRENT_ID.to_string()],
                    reply,
                },
            )
            .await;
            let snapshot = response.await.expect("reply");
            let reported = snapshot.get(SHARED_TORRENT_ID).expect("snapshot row");
            assert_eq!(reported.state, TrackedDownloadState::Downloading);
            assert_eq!(reported.title_id.as_deref(), Some("title-2"));
        }
    }

    /// A disc whose film a disc job is copying reads as an import in
    /// progress, with its code; the same stored skip without the code does
    /// not.
    #[test]
    fn a_queued_disc_copy_reads_as_importing() {
        let queued = |id: &str, code: Option<&str>| {
            let reason = code.map_or_default(|code| format!(r#","reason_code":"{code}""#));
            let mut record = manual_import_record(
                id,
                ImportStatus::Skipped,
                &format!(
                    r#"{{"import_id":"import-auto","decision":"skipped","source_path":"/downloads/Synthetic.Disc/BDMV/STREAM/00010.m2ts","episode_ids":[],"error_message":"This download is a disc folder. Its film is being copied into one movie file, which this import places when the copy ends."{reason},"started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
                ),
            );
            record.import_type = ImportType::MovieDownload;
            record
        };
        let mut queue_item = item("job-disc", DownloadQueueState::Completed);
        apply_import_record_to_queue_item(
            &mut queue_item,
            &queued("job-disc", Some(crate::error_reasons::disc::DiscImportReason::RemuxQueued.code())),
        );
        assert_eq!(
            queue_item.attention_reason_code.as_deref(),
            Some(crate::error_reasons::disc::DiscImportReason::RemuxQueued.code())
        );
        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::Importing
        );
        // A queued or running copy asks nothing of the operator.
        let annotated = super::annotate_download_queue_item(queue_item, None);
        assert!(!annotated.attention_required);
        assert_eq!(annotated.attention_reason_code.as_deref(), Some(crate::error_reasons::disc::DiscImportReason::RemuxQueued.code()));

        let mut queue_item = item("job-plain", DownloadQueueState::Completed);
        apply_import_record_to_queue_item(&mut queue_item, &queued("job-plain", None));
        assert_ne!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::Importing
        );
        assert!(super::annotate_download_queue_item(queue_item, None).attention_required);
    }

    /// The tracker still holds the disc's download as blocked while its
    /// title is copied, and its overlay comes after the import record: the
    /// row stays an import in progress, for an automatic import and for a
    /// pick alike, until the copy ends without its file.
    #[test]
    fn a_blocked_download_reads_as_importing_while_its_disc_title_is_copied() {
        for import_type in [ImportType::MovieDownload, ImportType::ManualImport] {
            for (code, display, attention) in [
                (crate::error_reasons::disc::DiscImportReason::RemuxQueued.code(), DownloadDisplayState::Importing, false),
                (
                    crate::error_reasons::disc::DiscImportReason::RemuxEnded.code(),
                    if import_type == ImportType::ManualImport {
                        DownloadDisplayState::ImportFailed
                    } else {
                        DownloadDisplayState::ImportBlocked
                    },
                    true,
                ),
            ] {
                let result = if import_type == ImportType::ManualImport {
                    format!(
                        r#"{{"import_id":"import-disc","client_type":"weaver","download_client_item_id":"job-disc","title_id":"title-1","status":"skipped","error_code":null,"error_message":"held","requires_reconciliation":false,"retry_attempts":0,"next_retry_at":null,"file_results":[{{"file_path":"/downloads/Synthetic.Disc/BDMV/STREAM/00010.m2ts","episode_id":null,"episode_ids":[],"series_movie_link_id":null,"success":false,"skipped":false,"dest_path":null,"error_code":null,"error_message":"held","reason_code":"{code}"}}],"completed_at":"2026-09-17T00:00:00Z"}}"#
                    )
                } else {
                    format!(
                        r#"{{"import_id":"import-auto","decision":"skipped","source_path":"/downloads/Synthetic.Disc/BDMV/STREAM/00010.m2ts","episode_ids":[],"error_message":"held","reason_code":"{code}","started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
                    )
                };
                let mut record = manual_import_record("job-disc", ImportStatus::Skipped, &result);
                record.import_type = import_type;
                let mut queue_item = item("job-disc", DownloadQueueState::Completed);
                let metadata = tracked_download_queue_snapshot(&tracked_in_state(
                    &queue_item,
                    TrackedDownloadState::ImportBlocked,
                ));
                apply_import_record_to_queue_item(&mut queue_item, &record);
                let mut queue_item = super::annotate_download_queue_item(queue_item, None);
                apply_tracked_download_activity_projection(&mut queue_item, &metadata);
                assert_eq!(
                    derive_download_queue_display_state(&queue_item),
                    display,
                    "{import_type:?} {code}"
                );
                assert_eq!(
                    queue_item.attention_required, attention,
                    "{import_type:?} {code}"
                );
            }
        }
    }

    /// The row the queue publishes first after a disc copy starts is right,
    /// without waiting for the next poll: the import's stored result reaches
    /// it when it is written, for a pick and for an automatic import alike,
    /// and the tracker's next state is laid over it rather than over the
    /// client's bare item. The copy's end asks for the operator at once.
    #[tokio::test]
    async fn the_first_row_published_after_a_disc_copy_starts_is_right() {
        let stored = |import_type: ImportType, code: &str| {
            let result = if import_type == ImportType::ManualImport {
                format!(
                    r#"{{"import_id":"job-disc","client_type":"weaver","download_client_item_id":"job-disc","title_id":"title-1","status":"skipped","error_code":null,"error_message":"held","requires_reconciliation":false,"retry_attempts":0,"next_retry_at":null,"file_results":[{{"file_path":"/downloads/Synthetic.Disc/BDMV/STREAM/00010.m2ts","episode_id":null,"episode_ids":[],"series_movie_link_id":null,"success":false,"skipped":false,"dest_path":null,"error_code":null,"error_message":"held","reason_code":"{code}"}}],"completed_at":"2026-09-17T00:00:00Z"}}"#
                )
            } else {
                format!(
                    r#"{{"import_id":"job-disc","decision":"skipped","source_path":"/downloads/Synthetic.Disc/BDMV/STREAM/00010.m2ts","episode_ids":[],"error_message":"held","reason_code":"{code}","started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
                )
            };
            let mut record = manual_import_record("job-disc", ImportStatus::Skipped, &result);
            record.import_type = import_type;
            record
        };
        for import_type in [ImportType::ManualImport, ImportType::MovieDownload] {
            let (app, _) = crate::lib_tests::bootstrap();
            let cache = app.runtime.acquisition.download_queue_snapshot.clone();
            let published = || async {
                cache.commit_pending_for_test().await;
                cache
                    .snapshot()
                    .await
                    .items
                    .iter()
                    .find(|row| row.download_client_item_id == "job-disc")
                    .cloned()
                    .expect("the row")
            };
            // The poll's row before the copy: an automatic import runs; a
            // pick is made on a blocked download, which asks for the operator.
            let before = if import_type == ImportType::ManualImport {
                TrackedDownloadState::ImportBlocked
            } else {
                TrackedDownloadState::Importing
            };
            let client_item = item("job-disc", DownloadQueueState::Completed);
            let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
            let download_id =
                tracker.insert_for_tests(tracked_in_state(&client_item, before));
            let metadata = tracked_download_queue_snapshot(
                tracker.get_by_download_id(download_id).expect("tracked"),
            );
            let mut row = super::annotate_download_queue_item(client_item, None);
            apply_tracked_download_activity_projection(&mut row, &metadata);
            assert_eq!(
                row.attention_required,
                before == TrackedDownloadState::ImportBlocked,
                "{import_type:?}"
            );
            cache.stage_success(vec![row]).await;
            cache.commit_pending_for_test().await;

            // The import writes that its title is being copied.
            let record = stored(import_type, crate::error_reasons::disc::DiscImportReason::RemuxQueued.code());
            cache
                .stage_import_record(&record, import_record_result_overlay(&record))
                .await;
            let row = published().await;
            assert!(!row.attention_required, "{import_type:?}: {row:?}");
            assert_eq!(derive_download_queue_display_state(&row), DownloadDisplayState::Importing);

            // The tracker then holds the download until the copy ends.
            tracker
                .get_mut_by_download_id(download_id)
                .expect("tracked")
                .state = TrackedDownloadState::ImportBlocked;
            super::publish_runtime_tracked_download_and_activity_item(
                &app,
                &tracker,
                tracker
                    .get_by_download_id(download_id)
                    .map(super::tracked_download_activity_queue_item),
            )
            .await;
            let row = published().await;
            assert_eq!(row.tracked_state, Some(TrackedDownloadState::ImportBlocked));
            assert_eq!(row.import_status, Some(ImportStatus::Skipped), "{import_type:?}");
            assert_eq!(row.attention_reason_code.as_deref(), Some(crate::error_reasons::disc::DiscImportReason::RemuxQueued.code()), "{import_type:?}");
            assert!(!row.attention_required, "{import_type:?}: {row:?}");
            assert_eq!(derive_download_queue_display_state(&row), DownloadDisplayState::Importing, "{import_type:?}");

            // The copy ends without its file: the row asks for the operator.
            let ended = stored(import_type, crate::error_reasons::disc::DiscImportReason::RemuxEnded.code());
            cache
                .stage_import_record(&ended, import_record_result_overlay(&ended))
                .await;
            let row = published().await;
            assert_eq!(row.attention_reason_code.as_deref(), Some(crate::error_reasons::disc::DiscImportReason::RemuxEnded.code()), "{import_type:?}");
            assert!(row.attention_required, "{import_type:?}: {row:?}");
        }
    }

    /// A disc title this download's own copy already placed: the row keeps
    /// the refusal's code and sentence while it reads as a finished import.
    /// The same skip on an ordinary download stays silent.
    #[test]
    fn a_disc_title_this_download_already_placed_keeps_its_code_on_a_finished_row() {
        let placed = |id: &str, kept: bool| {
            let mut record = manual_import_record(
                id,
                ImportStatus::Completed,
                &format!(
                    r#"{{"import_id":"import-auto","decision":"skipped","skip_reason":"already_imported","source_path":"/scratch/job/title.mkv","episode_ids":[],"error_message":"The library already holds this title, copied from this download.","reason_code":"{}","started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#,
                    crate::ImportReason::IncumbentPlacedByThisDownload.code()
                ),
            );
            record.import_type = ImportType::MovieDownload;
            if kept {
                record.payload_json =
                    serde_json::json!({ crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY: true }).to_string();
            }
            record
        };
        let mut queue_item = item("job-disc", DownloadQueueState::Completed);
        apply_import_record_to_queue_item(&mut queue_item, &placed("job-disc", true));
        assert_eq!(
            queue_item.attention_reason_code.as_deref(),
            Some(crate::ImportReason::IncumbentPlacedByThisDownload.code())
        );
        assert!(queue_item.attention_reason.is_some());
        assert_eq!(
            derive_download_queue_display_state(&queue_item),
            DownloadDisplayState::Completed
        );
        assert_eq!(
            classify_download_queue_item(&queue_item).bucket,
            DownloadQueueBucket::HistorySuccess
        );

        let mut queue_item = item("job-plain", DownloadQueueState::Completed);
        apply_import_record_to_queue_item(&mut queue_item, &placed("job-plain", false));
        assert_eq!(queue_item.attention_reason_code, None);
        assert_eq!(queue_item.attention_reason, None);
    }
}
