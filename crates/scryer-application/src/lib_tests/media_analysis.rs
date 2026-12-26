use super::*;
use std::assert_matches;

struct SelectionAnalyzer {
    seen: Arc<Mutex<Vec<scryer_media_types::DiscSelection>>>,
    started: Arc<tokio::sync::Notify>,
    resume: Option<Arc<tokio::sync::Notify>>,
}

#[async_trait]
impl MediaAnalyzer for SelectionAnalyzer {
    async fn analyze_file(&self, path: PathBuf) -> AppResult<MediaAnalysisOutcome> {
        self.analyze_file_with_selection(path, Default::default())
            .await
    }
    async fn analyze_file_with_selection(
        &self,
        _path: PathBuf,
        selection: scryer_media_types::DiscSelection,
    ) -> AppResult<MediaAnalysisOutcome> {
        self.seen.lock().await.push(selection.clone());
        self.started.notify_one();
        if let Some(resume) = &self.resume {
            resume.notified().await;
        }
        let selected = selection.title_id.clone().unwrap_or_else(|| "00001".into());
        let mut analysis = MediaFileAnalysis::default();
        analysis.details.revision = scryer_media_types::ANALYSIS_REVISION;
        analysis.details.disc = Some(scryer_media_types::DiscMetadata {
            disc_type: "bluray".into(),
            selected_title_id: Some(selected),
            titles: [("00001", 7200.0), ("00002", 1800.0)]
                .into_iter()
                .map(|(id, duration)| scryer_media_types::DiscTitle {
                    id: id.into(),
                    duration_seconds: Some(duration),
                    report: scryer_media_types::ProbeReport {
                        status: scryer_media_types::ProbeStatus::Complete,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .collect(),
            automatic_selection: selection.title_id.is_none(),
            selection,
            ..Default::default()
        });
        analysis.duration_seconds = Some(7200);
        Ok(MediaAnalysisOutcome::Valid(Box::new(analysis)))
    }
}

async fn selection_fixture(
    analyzer: Arc<dyn MediaAnalyzer>,
) -> (
    AppUseCase,
    User,
    Arc<MockMediaFileRepo>,
    String,
    tempfile::TempDir,
) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Movie.iso");
    std::fs::write(&path, b"disc fixture").unwrap();
    let files = Arc::new(MockMediaFileRepo::default());
    let (base, admin, _) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        files.clone(),
    );
    let app = base.with_test_overrides(|services| services.with_media_analyzer(analyzer));
    let title = app
        .add_title(
            &admin,
            NewTitle {
                name: "Disc Selection".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let id = files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id,
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: 12,
            ..Default::default()
        })
        .await
        .unwrap();
    (app, admin, files, id, dir)
}

#[tokio::test]
async fn deferred_analysis_failures_preserve_successful_metadata_and_reject_stale_attempts() {
    struct FailedAnalyzer {
        invalid: bool,
        started: Arc<tokio::sync::Notify>,
        resume: Arc<tokio::sync::Notify>,
    }
    #[async_trait]
    impl MediaAnalyzer for FailedAnalyzer {
        async fn analyze_file(&self, _path: PathBuf) -> AppResult<MediaAnalysisOutcome> {
            self.started.notify_one();
            within_deadline("resume failed analysis", self.resume.notified()).await;
            if self.invalid {
                Ok(MediaAnalysisOutcome::Invalid("malformed media".into()))
            } else {
                Err(AppError::Repository("probe read failed".into()))
            }
        }
    }
    for invalid in [false, true] {
        for changed in [false, true] {
            let started = Arc::new(tokio::sync::Notify::new());
            let resume = Arc::new(tokio::sync::Notify::new());
            let (app, _admin, files, id, _dir) = selection_fixture(Arc::new(FailedAnalyzer {
                invalid,
                started: started.clone(),
                resume: resume.clone(),
            }))
            .await;
            {
                let mut rows = files.store.lock().await;
                let file = rows.iter_mut().find(|row| row.id == id).unwrap();
                file.scan_status = crate::MediaFileScanStatus::Scanned;
                file.analysis_details.revision = scryer_media_types::ANALYSIS_REVISION - 1;
                file.duration_seconds = Some(7200);
                file.video_width = Some(1920);
            }
            *files.pending_analysis_ids.lock().await = vec![id.clone()];
            let task = tokio::spawn({
                let app = app.clone();
                async move {
                    app.refresh_stale_media_analysis("fixture-library")
                        .await
                        .unwrap();
                }
            });
            within_deadline("failed analysis started", started.notified()).await;
            if changed {
                let mut rows = files.store.lock().await;
                let file = rows.iter_mut().find(|row| row.id == id).unwrap();
                file.analysis_details.revision += 1;
                file.video_width = Some(3840);
            }
            let expected = files.get_media_file_by_id(&id).await.unwrap().unwrap();
            resume.notify_one();
            within_deadline("failed analysis completed", task)
                .await
                .unwrap();
            let saved = files.get_media_file_by_id(&id).await.unwrap().unwrap();
            assert_eq!(saved.analysis_details, expected.analysis_details);
            assert_eq!(saved.video_width, expected.video_width);
            assert_eq!(saved.duration_seconds, Some(7200));
            assert_eq!(saved.scan_status, crate::MediaFileScanStatus::Scanned);
            let attempts = files.analysis_attempts.lock().await;
            assert_eq!(attempts.len(), usize::from(!changed));
            if let Some((_, attempt)) = attempts.first() {
                assert_eq!(
                    attempt.details.report.status,
                    scryer_media_types::ProbeStatus::Incomplete
                );
                // A file that was read and refused, and a read that failed.
                assert_eq!(
                    attempt.details.report.warnings[0].code,
                    if invalid {
                        "refresh_rejected"
                    } else {
                        "refresh_not_read"
                    }
                );
            }
        }
    }
}

#[tokio::test]
async fn disc_review_is_the_grab_incumbent_and_landed_score_but_not_an_import_incumbent() {
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: Arc::new(Mutex::new(Vec::new())),
        started: Arc::new(tokio::sync::Notify::new()),
        resume: None,
    });
    let (app, _admin, files, id, _dir) = selection_fixture(analyzer).await;
    let file = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&file.title_id)
        .await
        .unwrap()
        .unwrap();
    let profile = app.resolve_quality_profile_for_title(&title).await.unwrap();
    let context = app
        .resolve_canonical_scoring_context(&title, &profile)
        .await;
    let mut scanned_bar = None;
    for (status, import_count) in [("scanned", 1), ("review_required", 0), ("scanned", 1)] {
        files
            .store
            .lock()
            .await
            .iter_mut()
            .find(|row| row.id == id)
            .unwrap()
            .scan_status = crate::MediaFileScanStatus::from_stored(status.to_string());
        let import = app
            .admission_subject_for_scope(
                &title,
                &crate::SubmissionScope::Title,
                &context,
                None,
                crate::quality::canonical_context::SubjectIntent::Import,
            )
            .await;
        assert_eq!(import.incumbents().len(), import_count, "{status}");
        let grab = app
            .admission_subject_for_scope(
                &title,
                &crate::SubmissionScope::Title,
                &context,
                None,
                crate::quality::canonical_context::SubjectIntent::Grab,
            )
            .await;
        assert_eq!(grab.incumbents().len(), 1, "{status}");
        let bars = app
            .landed_bars_for_scopes(&[crate::acquisition_workflow::LandedBarScope {
                title_id: title.id.clone(),
                episode_id: None,
                collection_id: None,
                series_movie_link_id: None,
                profile_slot: Default::default(),
            }])
            .await;
        assert!(bars[0].is_some(), "{status}");
        let bar = grab.best_incumbent();
        match scanned_bar {
            None => scanned_bar = bar,
            Some(scanned) => assert_eq!(bar, Some(scanned), "{status}"),
        }
    }
}

#[tokio::test]
async fn grab_compares_an_incoming_release_against_a_file_awaiting_review() {
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: Arc::new(Mutex::new(Vec::new())),
        started: Arc::new(tokio::sync::Notify::new()),
        resume: None,
    });
    let (app, _admin, files, id, _dir) = selection_fixture(analyzer).await;
    files
        .store
        .lock()
        .await
        .iter_mut()
        .find(|row| row.id == id)
        .unwrap()
        .scan_status = crate::MediaFileScanStatus::ReviewRequired;
    let file = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&file.title_id)
        .await
        .unwrap()
        .unwrap();
    let profile = app.resolve_quality_profile_for_title(&title).await.unwrap();
    let context = app
        .resolve_canonical_scoring_context(&title, &profile)
        .await;
    let subject = app
        .admission_subject_for_scope(
            &title,
            &crate::SubmissionScope::Title,
            &context,
            None,
            crate::quality::canonical_context::SubjectIntent::Grab,
        )
        .await;
    let (tier, score) = subject.best_incumbent().expect("the file awaiting review");
    let policy = crate::admission::AdmissionPolicy {
        allow_upgrades: true,
        min_delta: 1,
        cutoff_score: None,
        manual_override: false,
        applies_to_queue: false,
        archival_tier_index: None,
    };

    let better = crate::admission::evaluate_admission(
        &subject,
        crate::admission::CandidateFacts::new(tier, 0, score + 500),
        &policy,
    );
    assert!(better.is_admitted());
    assert_eq!(better.superseded(), std::slice::from_ref(&id));

    let worse = crate::admission::evaluate_admission(
        &subject,
        crate::admission::CandidateFacts::new(tier, 0, score - 500),
        &policy,
    );
    assert!(!worse.is_admitted());
    assert!(worse.rejection().is_some());
}

#[tokio::test]
async fn disc_episode_mapping_validates_each_authored_runtime_and_episode_owner() {
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: Arc::new(Mutex::new(Vec::new())),
        started: Arc::new(tokio::sync::Notify::new()),
        resume: None,
    });
    let (app, admin, files, id, _dir) = selection_fixture(analyzer).await;
    let series = app
        .add_title(
            &admin,
            NewTitle {
                name: "Disc Episodes".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    files
        .store
        .lock()
        .await
        .iter_mut()
        .find(|row| row.id == id)
        .unwrap()
        .title_id = series.id.clone();
    app.services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: "mapped-episode".into(),
            title_id: series.id.clone(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".into()),
            season_number: Some("1".into()),
            episode_label: None,
            title: None,
            air_date: None,
            duration_seconds: Some(1800),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .unwrap();
    let mapping = |disc_id: &str, episode_id: &str| scryer_media_types::DiscEpisodeMapping {
        disc_title_id: disc_id.into(),
        episode_ids: vec![episode_id.into()],
    };
    assert!(
        app.map_media_file_disc_episodes(&admin, &id, vec![mapping("00001", "mapped-episode")])
            .await
            .is_err(),
        "longest title cannot satisfy a short episode"
    );
    assert!(
        app.map_media_file_disc_episodes(&admin, &id, vec![mapping("00002", "unknown-episode")])
            .await
            .is_err()
    );
    assert!(
        files
            .get_media_file_by_id(&id)
            .await
            .unwrap()
            .unwrap()
            .analysis_details
            .disc
            .is_none()
    );
    let saved = app
        .map_media_file_disc_episodes(&admin, &id, vec![mapping("00002", "mapped-episode")])
        .await
        .unwrap();
    assert_eq!(
        saved
            .analysis_details
            .disc
            .as_ref()
            .unwrap()
            .selection
            .episode_mappings,
        vec![mapping("00002", "mapped-episode")]
    );
    assert_eq!(saved.size_bytes, 12);
    let reprobe = app
        .analyze_catalogued_media_file(Some(&id), PathBuf::from(saved.file_path))
        .await
        .unwrap();
    let MediaAnalysisOutcome::Valid(reprobed) = reprobe.outcome else {
        panic!("expected saved mapping to survive refresh")
    };
    assert_eq!(
        reprobed.details.disc.unwrap().selection.episode_mappings,
        vec![mapping("00002", "mapped-episode")]
    );
    let mut alias_disc = saved.analysis_details.disc.clone().unwrap();
    alias_disc
        .titles
        .iter_mut()
        .find(|item| item.id == "00002")
        .unwrap()
        .aliases
        .push("00099".into());
    alias_disc.selection.episode_mappings = vec![
        mapping("00099", "mapped-episode"),
        mapping("00003", "missing-episode"),
    ];
    let pending_selection = alias_disc.selection.clone();
    assert!(
        app.validate_disc_episode_mappings(&series, &mut alias_disc)
            .await
            .is_err()
    );
    assert_eq!(
        alias_disc.selection, pending_selection,
        "failed validation must not partially canonicalize the saved choice"
    );
    app.services
        .catalog
        .shows
        .update_episode(
            "mapped-episode",
            EpisodeUpdate {
                duration_seconds: Some(7200),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let before = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    let error = app
        .select_media_file_disc_title(&admin, &id, Some("00001".into()))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("implausible"), "{error}");
    let attempts = files.analysis_attempts.lock().await;
    let (_, attempt) = attempts
        .last()
        .expect("failed mapping validation is recorded");
    assert_eq!(
        attempt.details.report.status,
        scryer_media_types::ProbeStatus::Incomplete
    );
    assert!(
        attempt
            .details
            .report
            .warnings
            .iter()
            .any(|warning| warning.code == "disc_episode_mapping_review")
    );
    assert_eq!(
        attempt
            .details
            .disc
            .as_ref()
            .unwrap()
            .selection
            .episode_mappings,
        before
            .analysis_details
            .disc
            .as_ref()
            .unwrap()
            .selection
            .episode_mappings
    );
    drop(attempts);
    files
        .store
        .lock()
        .await
        .iter_mut()
        .find(|row| row.id == id)
        .unwrap()
        .analysis_details
        .revision = scryer_media_types::ANALYSIS_REVISION - 1;
    *files.pending_analysis_ids.lock().await = vec![id.clone()];
    let before = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    let prior_attempts = files.analysis_attempts.lock().await.len();
    app.refresh_stale_media_analysis("fixture-library")
        .await
        .unwrap();
    assert_eq!(
        files.analysis_attempts.lock().await.len(),
        prior_attempts + 1,
        "catalog refresh must also validate saved episode runtimes"
    );
    let after = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    assert_eq!(
        after.analysis_details, before.analysis_details,
        "changing the selected title must not publish stale episode runtime facts"
    );
}

#[tokio::test]
async fn stale_analysis_respects_batch_bounds_and_duplicate_candidates() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: seen.clone(),
        started: Arc::new(tokio::sync::Notify::new()),
        resume: None,
    });
    let (app, _admin, files, id, dir) = selection_fixture(analyzer).await;
    let original = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    let mut ids = vec![id.clone(), id];
    for index in 1..25 {
        let path = dir.path().join(format!("disc-{index}.iso"));
        std::fs::write(&path, b"disc fixture").unwrap();
        let mut row = original.clone();
        row.id = format!("stale-{index}");
        row.file_path = path.to_string_lossy().into_owned();
        ids.push(row.id.clone());
        files.store.lock().await.push(row);
    }
    *files.pending_analysis_ids.lock().await = ids;
    app.refresh_stale_media_analysis("fixture-library")
        .await
        .unwrap();
    assert_eq!(
        seen.lock().await.len(),
        19,
        "20 candidates include one duplicate"
    );
    assert_eq!(
        files
            .store
            .lock()
            .await
            .iter()
            .filter(|row| row.analysis_details.revision > 0)
            .count(),
        19
    );
    app.refresh_stale_media_analysis("fixture-library")
        .await
        .unwrap();
    assert_eq!(seen.lock().await.len(), 25);
}

#[tokio::test]
async fn stream_pointers_leave_the_stale_queue_after_one_pass() {
    /// `.strm` files are read as the product reads them; any other file is
    /// answered with a current analysis.
    struct CountingAnalyzer {
        read: Arc<Mutex<Vec<PathBuf>>>,
    }
    #[async_trait]
    impl MediaAnalyzer for CountingAnalyzer {
        async fn analyze_file(&self, path: PathBuf) -> AppResult<MediaAnalysisOutcome> {
            self.read.lock().await.push(path.clone());
            if path
                .extension()
                .is_some_and(|extension| extension == "strm")
            {
                return crate::NativeMediaAnalyzer.analyze_file(path).await;
            }
            let mut analysis = MediaFileAnalysis::default();
            analysis.details.revision = scryer_media_types::ANALYSIS_REVISION;
            Ok(MediaAnalysisOutcome::Valid(Box::new(analysis)))
        }
    }

    let read = Arc::new(Mutex::new(Vec::new()));
    let (app, _admin, files, id, dir) =
        selection_fixture(Arc::new(CountingAnalyzer { read: read.clone() })).await;
    let original = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    let mut ids = Vec::new();
    // Listed as the store lists them: the pointers, stored without a
    // revision, before the real files of an older one.
    for index in 0..30 {
        let pointer = index < 25;
        let path = dir.path().join(if pointer {
            format!("pointer-{index}.strm")
        } else {
            format!("movie-{index}.mkv")
        });
        std::fs::write(&path, b"media fixture").unwrap();
        let mut row = original.clone();
        row.id = format!("row-{index}");
        row.file_path = path.to_string_lossy().into_owned();
        row.analysis_details.revision = if pointer {
            0
        } else {
            scryer_media_types::ANALYSIS_REVISION - 1
        };
        ids.push(row.id.clone());
        files.store.lock().await.push(row);
    }
    *files.pending_analysis_ids.lock().await = ids;
    let refresh = async || {
        app.refresh_stale_media_analysis("fixture-library")
            .await
            .unwrap()
    };

    assert_eq!(refresh().await, 20);
    assert_eq!(refresh().await, 10);
    let read_real = read
        .lock()
        .await
        .iter()
        .filter(|path| path.extension().is_some_and(|extension| extension == "mkv"))
        .count();
    assert_eq!(read_real, 5, "the second pass reaches the real files");
    assert!(
        files
            .store
            .lock()
            .await
            .iter()
            .filter(|row| row.id != id)
            .all(|row| row.analysis_details.revision == scryer_media_types::ANALYSIS_REVISION)
    );

    // Nothing is stale any more: nothing is read and nothing is written.
    assert_eq!(refresh().await, 0);
    assert_eq!(read.lock().await.len(), 30);
    assert!(files.analysis_attempts.lock().await.is_empty());
}

#[tokio::test]
async fn stale_analysis_skips_busy_destinations_and_yields_to_foreground_imports() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: seen.clone(),
        started: Arc::new(tokio::sync::Notify::new()),
        resume: None,
    });
    let (app, _admin, files, id, dir) = selection_fixture(analyzer).await;
    files.pending_analysis_ids.lock().await.push(id);
    let destination = app
        .runtime
        .imports
        .execution_coordinator
        .acquire_destination(&dir.path().join("Movie.iso"))
        .await;
    timeout(
        TEST_WAIT_DEADLINE,
        app.refresh_stale_media_analysis("fixture-library"),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(seen.lock().await.is_empty());
    drop(destination);
    let foreground = app
        .runtime
        .imports
        .execution_coordinator
        .acquire_preparation()
        .await;
    app.refresh_stale_media_analysis("fixture-library")
        .await
        .unwrap();
    assert!(seen.lock().await.is_empty());
    drop(foreground);
    app.refresh_stale_media_analysis("fixture-library")
        .await
        .unwrap();
    assert_eq!(seen.lock().await.len(), 1);
}

#[tokio::test]
async fn stale_analysis_keeps_single_flight_after_caller_cancellation() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let started = Arc::new(tokio::sync::Notify::new());
    let resume = Arc::new(tokio::sync::Notify::new());
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: seen.clone(),
        started: started.clone(),
        resume: Some(resume.clone()),
    });
    let (app, _admin, files, id, _dir) = selection_fixture(analyzer).await;
    files.pending_analysis_ids.lock().await.push(id.clone());
    let caller = tokio::spawn({
        let app = app.clone();
        async move { app.refresh_stale_media_analysis("fixture-library").await }
    });
    timeout(TEST_WAIT_DEADLINE, started.notified())
        .await
        .unwrap();
    caller.abort();
    let _ = caller.await;
    timeout(
        TEST_WAIT_DEADLINE,
        app.refresh_stale_media_analysis("fixture-library"),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(seen.lock().await.len(), 1);
    resume.notify_one();
    let _finished = timeout(
        TEST_WAIT_DEADLINE,
        app.runtime
            .library
            .media_analysis_refresh_lock
            .clone()
            .lock_owned(),
    )
    .await
    .unwrap();
    assert_eq!(
        files
            .get_media_file_by_id(&id)
            .await
            .unwrap()
            .unwrap()
            .analysis_details
            .revision,
        scryer_media_types::ANALYSIS_REVISION
    );
}

#[tokio::test]
async fn stale_analysis_does_not_record_results_for_replaced_sources() {
    let started = Arc::new(tokio::sync::Notify::new());
    let resume = Arc::new(tokio::sync::Notify::new());
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: Arc::new(Mutex::new(Vec::new())),
        started: started.clone(),
        resume: Some(resume.clone()),
    });
    let (app, _admin, files, id, dir) = selection_fixture(analyzer).await;
    files.pending_analysis_ids.lock().await.push(id.clone());
    let caller = tokio::spawn({
        let app = app.clone();
        async move { app.refresh_stale_media_analysis("fixture-library").await }
    });
    timeout(TEST_WAIT_DEADLINE, started.notified())
        .await
        .unwrap();
    std::fs::write(
        dir.path().join("Movie.iso"),
        b"replacement image of different length",
    )
    .unwrap();
    resume.notify_one();
    caller.await.unwrap().unwrap();
    assert_eq!(
        files
            .get_media_file_by_id(&id)
            .await
            .unwrap()
            .unwrap()
            .analysis_details
            .revision,
        0
    );
    assert!(
        files.analysis_attempts.lock().await.is_empty(),
        "a rejected source change must not suppress a fresh probe"
    );
}

#[tokio::test]
async fn catalogued_analysis_rejects_moved_or_deleted_records_before_probing() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: seen.clone(),
        started: Arc::new(tokio::sync::Notify::new()),
        resume: None,
    });
    let (app, _admin, files, id, dir) = selection_fixture(analyzer).await;
    let other = dir.path().join("other.iso");
    std::fs::write(&other, b"a different disc").unwrap();
    let mismatch = app
        .analyze_catalogued_media_file(Some(&id), other.clone())
        .await
        .err()
        .unwrap();
    assert!(
        mismatch
            .to_string()
            .contains("registered media path changed")
    );
    let saved = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    let missing = app
        .analyze_catalogued_media_file(Some("missing"), PathBuf::from(&saved.file_path))
        .await
        .err()
        .unwrap();
    assert_matches!(
        missing,
        AppError::NotFound(_) | AppError::NotFoundReason { .. }
    );
    assert!(seen.lock().await.is_empty());
    assert!(
        app.analyze_catalogued_media_file(None, other).await.is_ok(),
        "new-file discovery remains supported"
    );
}

#[tokio::test]
async fn disc_title_override_survives_catalogued_reprobe() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: seen.clone(),
        started: Arc::new(tokio::sync::Notify::new()),
        resume: None,
    });
    let (app, admin, files, id, _dir) = selection_fixture(analyzer).await;
    let chosen = app
        .select_media_file_disc_title(&admin, &id, Some("00002".into()))
        .await
        .unwrap();
    assert_eq!(
        chosen
            .analysis_details
            .disc
            .unwrap()
            .selection
            .title_id
            .as_deref(),
        Some("00002")
    );
    let row = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    app.analyze_catalogued_media_file(Some(&id), PathBuf::from(&row.file_path))
        .await
        .unwrap();
    files
        .store
        .lock()
        .await
        .iter_mut()
        .find(|row| row.id == id)
        .unwrap()
        .analysis_details
        .revision = scryer_media_types::ANALYSIS_REVISION - 1;
    *files.pending_analysis_ids.lock().await = vec![id.clone()];
    app.refresh_stale_media_analysis("fixture-library")
        .await
        .unwrap();
    let persisted = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    assert_eq!(
        persisted
            .analysis_details
            .disc
            .as_ref()
            .unwrap()
            .selection
            .title_id
            .as_deref(),
        Some("00002")
    );
    assert_eq!(
        seen.lock()
            .await
            .iter()
            .map(|selection| selection.title_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("00002"), Some("00002"), Some("00002")]
    );
    let automatic = app
        .select_media_file_disc_title(&admin, &id, None)
        .await
        .unwrap();
    assert!(automatic.analysis_details.disc.unwrap().automatic_selection);
}

#[tokio::test]
async fn disc_title_selection_rejects_concurrent_selection_and_source_changes() {
    let started = Arc::new(tokio::sync::Notify::new());
    let resume = Arc::new(tokio::sync::Notify::new());
    let analyzer = Arc::new(SelectionAnalyzer {
        seen: Arc::new(Mutex::new(Vec::new())),
        started: started.clone(),
        resume: Some(resume.clone()),
    });
    let (app, admin, files, id, dir) = selection_fixture(analyzer).await;
    for change_source in [false, true] {
        let task = tokio::spawn({
            let (app, admin, id) = (app.clone(), admin.clone(), id.clone());
            async move {
                app.select_media_file_disc_title(&admin, &id, Some("00002".into()))
                    .await
            }
        });
        timeout(TEST_WAIT_DEADLINE, started.notified())
            .await
            .expect("inspection started");
        if change_source {
            std::fs::write(
                dir.path().join("Movie.iso"),
                b"different length of disc bytes",
            )
            .unwrap();
        } else {
            let mut rows = files.store.lock().await;
            rows.iter_mut()
                .find(|row| row.id == id)
                .unwrap()
                .analysis_details
                .revision = 7;
        }
        resume.notify_one();
        assert_matches!(
            task.await.unwrap(),
            Err(AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. })
        );
        assert!(
            files
                .get_media_file_by_id(&id)
                .await
                .unwrap()
                .unwrap()
                .analysis_details
                .disc
                .is_none()
        );
    }
}

async fn handed_off_file() -> (Arc<MockMediaFileRepo>, Arc<dyn MediaFileRepository>, String) {
    let files = Arc::new(MockMediaFileRepo::default());
    let id = files
        .insert_media_file(&InsertMediaFileInput {
            title_id: "synthetic-title".into(),
            file_path: "/synthetic/library/Synthetic Feature (2024)/feature.mkv".into(),
            size_bytes: 4_000,
            ..Default::default()
        })
        .await
        .unwrap();
    let repo: Arc<dyn MediaFileRepository> = files.clone();
    (files, repo, id)
}

fn import_acceptance(
    analysis: Option<MediaFileAnalysis>,
    scan_error: Option<&str>,
) -> crate::post_download_gate::ImportedFileAcceptance {
    crate::post_download_gate::ImportedFileAcceptance {
        analysis,
        scan_error: scan_error.map(str::to_string),
        rule_file_doc: None,
        audio_language_warning: None,
        container_truncation: None,
    }
}

fn disc_analysis(selected_title: &str) -> MediaFileAnalysis {
    let mut analysis = MediaFileAnalysis::default();
    analysis.details.revision = scryer_media_types::ANALYSIS_REVISION;
    analysis.details.disc = Some(scryer_media_types::DiscMetadata {
        disc_type: "bluray".into(),
        selected_title_id: Some(selected_title.into()),
        selection: scryer_media_types::DiscSelection {
            title_id: Some(selected_title.into()),
            episode_mappings: Vec::new(),
        },
        ..Default::default()
    });
    analysis.duration_seconds = Some(5_400);
    analysis
}

#[tokio::test]
async fn import_probe_results_are_written_onto_the_file_record() {
    let (files, repo, id) = handed_off_file().await;
    let mut analysis = MediaFileAnalysis::default();
    analysis.details.revision = scryer_media_types::ANALYSIS_REVISION;
    analysis.duration_seconds = Some(1_440);
    analysis.video_width = Some(1_920);
    analysis.video_height = Some(1_080);
    analysis.audio_languages = vec!["jpn".into()];
    analysis.container_format = Some("matroska".into());

    crate::post_download_gate::persist_media_analysis_result(
        &repo,
        &id,
        &import_acceptance(Some(analysis), None),
    )
    .await
    .expect("hand-off succeeds");

    let stored = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    assert_eq!(stored.scan_status, crate::MediaFileScanStatus::Scanned);
    assert_eq!(
        stored.analysis_details.revision,
        scryer_media_types::ANALYSIS_REVISION
    );
    assert_eq!(stored.duration_seconds, Some(1_440));
    assert_eq!(
        (stored.video_width, stored.video_height),
        (Some(1_920), Some(1_080))
    );
    assert_eq!(stored.audio_languages, vec!["jpn".to_string()]);
    assert_eq!(stored.container_format.as_deref(), Some("matroska"));
}

#[tokio::test]
async fn a_failed_import_probe_marks_the_file_record_failed() {
    let (files, repo, id) = handed_off_file().await;

    crate::post_download_gate::persist_media_analysis_result(
        &repo,
        &id,
        &import_acceptance(None, Some("synthetic probe failure")),
    )
    .await
    .expect("a probe failure is recorded, not raised");

    let stored = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    assert_eq!(stored.scan_status, crate::MediaFileScanStatus::ScanFailed);
    assert_eq!(stored.analysis_details.revision, 0);
}

#[tokio::test]
async fn a_disc_probe_publishes_only_onto_the_selection_it_was_made_for() {
    let (files, repo, id) = handed_off_file().await;

    // A first import of the disc publishes its analysis.
    crate::post_download_gate::persist_media_analysis_result(
        &repo,
        &id,
        &import_acceptance(Some(disc_analysis("00001")), None),
    )
    .await
    .expect("first disc hand-off succeeds");
    let stored = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    assert_eq!(stored.scan_status, crate::MediaFileScanStatus::Scanned);
    assert_eq!(stored.duration_seconds, Some(5_400));

    // The operator picked another title in the meantime: the stale probe must
    // not overwrite it, and the import is stopped for review.
    let error = crate::post_download_gate::persist_media_analysis_result(
        &repo,
        &id,
        &import_acceptance(Some(disc_analysis("00002")), None),
    )
    .await
    .expect_err("a changed disc selection stops the import");
    assert_matches!(error, AppError::ManualReconciliationRequired(_));
    let stored = files.get_media_file_by_id(&id).await.unwrap().unwrap();
    assert_eq!(stored.scan_status, crate::MediaFileScanStatus::ScanFailed);
    assert_eq!(
        stored
            .analysis_details
            .disc
            .as_ref()
            .and_then(|disc| disc.selection.title_id.as_deref()),
        Some("00001")
    );
}
