use super::*;
use crate::media_requests::normalize_media_request_external_ids;
use std::assert_matches;

#[derive(Default)]
struct MediaRequestMetadataGateway {
    movies: HashMap<i64, MovieMetadata>,
    series: HashMap<i64, SeriesMetadata>,
    fail_detail: bool,
    /// Counts every read that would have crossed the wire to SMG, so the enrichment cache can be
    /// shown to collapse a preview and a submit into one call (FR-021).
    detail_calls: Arc<std::sync::atomic::AtomicUsize>,
    /// Every `resolveTitles` call as `(kind, create_missing)`.
    resolve_calls: Arc<std::sync::Mutex<Vec<(String, bool)>>>,
}

impl MediaRequestMetadataGateway {
    fn record_detail_call(&self) {
        self.detail_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

#[async_trait]
impl MetadataGateway for MediaRequestMetadataGateway {
    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn get_movie(&self, tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        self.record_detail_call();
        if self.fail_detail {
            return Err(AppError::Repository("movie metadata unavailable".into()));
        }
        self.movies
            .get(&tvdb_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("movie {tvdb_id}")))
    }

    async fn get_metadata_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        let movies = movie_tvdb_ids
            .iter()
            .filter_map(|tvdb_id| {
                self.movies
                    .get(tvdb_id)
                    .cloned()
                    .map(|movie| (*tvdb_id, movie))
            })
            .collect();
        let series = series_tvdb_ids
            .iter()
            .filter_map(|tvdb_id| {
                self.series
                    .get(tvdb_id)
                    .cloned()
                    .map(|series| (*tvdb_id, series))
            })
            .collect();
        Ok(BulkMetadataResult { movies, series })
    }

    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        _language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        self.record_detail_call();
        if self.fail_detail {
            return Err(AppError::Repository("movie metadata unavailable".into()));
        }
        let mut result = MovieTitleBulkResult::default();
        for (ref_index, movie_ref) in refs.iter().enumerate() {
            let movie = self.movies.values().find(|movie| {
                movie_ref
                    .smg_id
                    .is_some_and(|smg_id| movie.smg_id == Some(smg_id))
                    || movie_ref
                        .tvdb_id
                        .is_some_and(|tvdb_id| movie.tvdb_id == Some(tvdb_id))
                    || movie_ref
                        .tmdb_id
                        .is_some_and(|tmdb_id| movie.tmdb_id == Some(tmdb_id))
                    || movie_ref
                        .imdb_id
                        .as_deref()
                        .is_some_and(|imdb_id| movie.imdb_id == imdb_id)
            });
            if let Some(movie) = movie {
                result.by_ref_index.insert(ref_index, movie.clone());
            } else {
                result.missing_ref_indexes.push(ref_index);
            }
        }
        Ok(result)
    }

    async fn resolve_titles(
        &self,
        refs: &[TitleExternalRef],
        kind: &str,
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        self.resolve_calls
            .lock()
            .expect("resolve calls lock")
            .push((kind.to_string(), create_missing));
        Ok(refs
            .iter()
            .enumerate()
            .map(|(ref_index, reference)| {
                let smg_id = self
                    .series
                    .values()
                    .find(|series| {
                        reference.external_ids.iter().any(|external_id| {
                            external_id.source == "tmdb"
                                && series.tmdb_id.map(|id| id.to_string()).as_deref()
                                    == Some(external_id.value.as_str())
                        })
                    })
                    .and_then(|series| series.smg_id);
                TitleResolution {
                    ref_index,
                    resolved: smg_id.is_some(),
                    smg_id,
                    kind: kind.to_string(),
                    primary_source: "tmdb".to_string(),
                    redirected_from: None,
                    created: create_missing && smg_id.is_some(),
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

    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        _language: &str,
        _include_episodes: bool,
        _include_episode_orders: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        self.record_detail_call();
        if self.fail_detail {
            return Err(AppError::Repository("series metadata unavailable".into()));
        }
        let mut result = SeriesTitleBulkResult::default();
        for (ref_index, series_ref) in refs.iter().enumerate() {
            let series = self.series.values().find(|series| {
                series_ref
                    .smg_id
                    .is_some_and(|smg_id| series.smg_id == Some(smg_id))
                    || series_ref
                        .tvdb_id
                        .is_some_and(|tvdb_id| series.tvdb_id == tvdb_id)
                    || series_ref
                        .tmdb_id
                        .is_some_and(|tmdb_id| series.tmdb_id == Some(tmdb_id))
            });
            if let Some(series) = series {
                result.by_ref_index.insert(ref_index, series.clone());
            } else {
                result.missing_ref_indexes.push(ref_index);
            }
        }
        Ok(result)
    }
}

fn external_id(source: &str, value: impl ToString) -> ExternalId {
    ExternalId::new(source, value.to_string())
}

fn assert_external_ids(external_ids: &[ExternalId], expected: &[(&str, &str)]) {
    let actual = external_ids
        .iter()
        .map(|external_id| (external_id.source.as_str(), external_id.value.as_str()))
        .collect::<HashSet<_>>();
    let expected = expected.iter().copied().collect::<HashSet<_>>();
    assert_eq!(actual, expected);
}

fn make_series_metadata(tvdb_id: i64, name: &str) -> SeriesMetadata {
    SeriesMetadata {
        target_key: None,
        tvdb_id,
        name: name.to_string(),
        sort_name: name.to_string(),
        slug: name.to_ascii_lowercase().replace(' ', "-"),
        year: Some(2026),
        content_status: "Continuing".to_string(),
        first_aired: "2026-01-01".to_string(),
        overview: format!("{name} overview"),
        network: "Test Network".to_string(),
        runtime_minutes: 24,
        poster_url: format!("https://example.com/{tvdb_id}.jpg"),
        background_url: None,
        original_language: Some("jpn".to_string()),
        country: "JP".to_string(),
        canonical_tags: vec![],
        aliases: Vec::new(),
        tagged_aliases: Vec::new(),
        seasons: Vec::new(),
        episodes: Vec::new(),
        anime_mappings: Vec::new(),
        anime_movies: Vec::new(),
        anime_numbering_bridge: None,
        ratings: Default::default(),
        credits: Vec::new(),
        ..Default::default()
    }
}

#[test]
fn library_permission_request_shadowing_expands_and_normalizes_masks() {
    let request = scryer_domain::LibraryPermissionMask::from_permissions([
        scryer_domain::LibraryPermission::Request,
    ]);
    assert!(request.is_strictly_requestable());
    assert_eq!(request.normalized_for_storage(), request);

    let auto_approve = scryer_domain::LibraryPermissionMask::from_permissions([
        scryer_domain::LibraryPermission::AutoApproveRequests,
    ]);
    assert!(auto_approve.is_strictly_requestable());
    assert!(auto_approve.can_auto_approve_requests());
    assert!(
        auto_approve
            .with_request_shadowing()
            .contains(scryer_domain::LibraryPermissionMask::REQUEST)
    );
    assert_eq!(auto_approve.normalized_for_storage(), auto_approve);

    let manage_titles = scryer_domain::LibraryPermissionMask::from_permissions([
        scryer_domain::LibraryPermission::ManageTitles,
        scryer_domain::LibraryPermission::AutoApproveRequests,
        scryer_domain::LibraryPermission::Request,
    ]);
    assert!(!manage_titles.is_strictly_requestable());
    assert!(!manage_titles.can_auto_approve_requests());
    assert!(
        manage_titles
            .with_request_shadowing()
            .contains(scryer_domain::LibraryPermissionMask::AUTO_APPROVE_REQUESTS)
    );
    assert_eq!(
        manage_titles.normalized_for_storage(),
        scryer_domain::LibraryPermissionMask::MANAGE_TITLES
    );
}

#[tokio::test]
async fn list_libraries_for_manage_titles_ignores_app_settings_override() {
    let harness = bootstrap_media_request_app();
    let actor = test_user_with_app_permissions(
        "catalog-settings-only",
        AppPermissionMask::MANAGE_CATALOG_SETTINGS,
    );

    let manageable_libraries = harness
        .app
        .list_libraries_for_permission(
            &actor,
            Some(MediaFacet::Movie),
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await
        .expect("manageable libraries should load");
    assert!(
        manageable_libraries.is_empty(),
        "app-level catalog settings must not imply title queue management"
    );

    let visible_libraries = harness
        .app
        .list_libraries_for_permission(
            &actor,
            Some(MediaFacet::Movie),
            scryer_domain::LibraryPermission::View,
        )
        .await
        .expect("view libraries should still use app-level settings override");
    assert!(
        !visible_libraries.is_empty(),
        "catalog settings override should continue to expose visible libraries"
    );
}

#[tokio::test]
async fn submit_media_request_creates_request_requester_and_domain_event() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let outcome = harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id.clone(), 9010))
        .await
        .expect("request submission should succeed");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.id, outcome.request_id);
    assert_eq!(request.library_id, library_id);
    assert_eq!(request.status, MediaRequestStatus::Pending);
    assert_eq!(
        request.requested_quality_profile_id.as_deref(),
        Some(crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID),
        "unconfigured requests snapshot the built-in default profile"
    );
    assert_eq!(
        request.requested_quality_profile_name.as_deref(),
        Some("1080P")
    );
    assert!(request.requested_monitor_type.is_none());
    assert_eq!(request.created_by_user_id, harness.user.id);
    assert_eq!(request.requesters.len(), 1);
    assert_eq!(request.requesters[0].user_id, harness.user.id);
    assert_eq!(
        request.external_ids,
        vec![
            ExternalId::new("imdb".to_string(), "tt0009010".to_string()),
            ExternalId::new("imdb".to_string(), "tt1234567".to_string()),
            ExternalId::new("tvdb".to_string(), "9010".to_string()),
        ]
    );

    let events = harness.domain_events.events.lock().await;
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0].actor_user_id.as_deref(),
        Some(harness.user.id.as_str())
    );
    match &events[0].payload {
        DomainEventPayload::MediaRequestSubmitted(data) => {
            assert_eq!(data.request_id, request.id);
            assert_eq!(data.library_id, library_id);
            assert_eq!(data.title_name, "Glass Harbor");
            assert_eq!(data.external_ids, request.external_ids);
            assert_eq!(
                data.requested_quality_profile_id.as_deref(),
                Some(crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID)
            );
            assert_eq!(
                data.requested_quality_profile_name.as_deref(),
                Some("1080P")
            );
            assert!(data.requested_monitor_type.is_none());
        }
        other => panic!("unexpected event payload: {other:?}"),
    }
}

#[tokio::test]
async fn pending_media_request_blocks_profile_removal_after_library_allowlist_changes() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    harness
        .app
        .update_library_settings(
            &harness.manager,
            &library_id,
            LibrarySettingsOverrideDraft {
                request_quality_profile_ids: Some(vec!["4k".to_string()]),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("allow 4k before request submission");
    let mut input = media_request_input(library_id.clone(), 9088);
    input.requested_quality_profile_id = Some("4k".to_string());
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("submit pending request with explicit profile");

    harness
        .app
        .update_library_settings(
            &harness.manager,
            &library_id,
            LibrarySettingsOverrideDraft {
                request_quality_profile_ids: Some(vec!["1080p".to_string()]),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("library allowlist can subsequently remove the request profile");

    let error = harness
        .app
        .delete_quality_profile(&harness.manager, "4k")
        .await
        .expect_err("persisted pending request must remain a deletion reference");

    assert_matches!(
        error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("pending media request")
    );
}

#[tokio::test]
async fn submit_media_request_auto_approves_for_requester_with_auto_approve_permission() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let requester = library_permission_user(
        "auto-approved-requester",
        &library_id,
        &[scryer_domain::LibraryPermission::AutoApproveRequests],
    );

    let outcome = harness
        .app
        .submit_media_request(&requester, media_request_input(library_id.clone(), 9029))
        .await
        .expect("request submission should auto-approve");

    assert!(!outcome.request_id.is_empty());
    let titles = harness.titles.store.lock().await;
    assert_eq!(titles.len(), 1);
    let title_id = titles[0].id.clone();
    assert_eq!(titles[0].name, "Glass Harbor");
    assert_eq!(titles[0].library_id, library_id);
    drop(titles);

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.status, MediaRequestStatus::Approved);
    assert_eq!(request.created_title_id.as_deref(), Some(title_id.as_str()));
    assert_eq!(
        request.approved_quality_profile_id.as_deref(),
        Some(crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID),
        "unconfigured approvals snapshot the built-in default profile"
    );
    assert_eq!(
        request.approved_quality_profile_name.as_deref(),
        Some("1080P")
    );
    assert_eq!(
        request.resolved_by_user_id.as_deref(),
        Some(requester.id.as_str())
    );
    assert!(request.resolved_at.is_some());

    let events = harness.domain_events.events.lock().await;
    assert!(
        events
            .iter()
            .any(|event| matches!(event.payload, DomainEventPayload::MediaRequestSubmitted(_)))
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event.payload, DomainEventPayload::MediaRequestApproved(_)))
    );
}

#[tokio::test]
async fn auto_approved_media_request_queues_wanted_search_without_manage_titles() {
    use futures_util::FutureExt;
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let requester = library_permission_user(
        "auto-approved-searcher",
        &library_id,
        &[scryer_domain::LibraryPermission::AutoApproveRequests],
    );
    let wake = harness.app.runtime.acquisition.acquisition_wake.clone();
    let _ = wake.notified().now_or_never();

    harness
        .app
        .submit_media_request(&requester, media_request_input(library_id.clone(), 9031))
        .await
        .expect("request submission should auto-approve");

    let title = harness.titles.store.lock().await[0].clone();
    assert!(
        harness
            .app
            .require_library_permission(
                &requester,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await
            .is_err(),
        "the requester must lack ManageTitles for this to prove anything"
    );
    assert!(title.monitored);
    assert!(
        wake.notified().now_or_never().is_some(),
        "the post-approval wanted search must queue the new title and wake acquisition"
    );
}

#[tokio::test]
async fn series_request_without_monitor_type_gets_default_monitoring() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    harness
        .app
        .update_library_settings(
            &harness.user,
            &library_id,
            LibrarySettingsOverrideDraft {
                default_monitor_type: Some("MISSING_AND_FUTURE_EPISODES".into()),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("library default monitoring should save");
    let mut input = media_request_input(library_id.clone(), 9032);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = None;

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("series request should succeed");

    let request = harness.media_requests.requests.lock().await[0].clone();
    assert!(request.requested_monitor_type.is_none());

    let outcome = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request.id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("approval should create the series title");

    let titles = harness.titles.store.lock().await;
    let title = titles
        .iter()
        .find(|title| title.id == outcome.title_id)
        .expect("approved title should be stored");
    assert!(title.monitored);
    assert_eq!(
        title.options.monitor_type,
        Some(scryer_domain::MonitorType::MissingAndFutureEpisodes),
        "an absent monitor type takes the library's default monitoring"
    );
}

#[tokio::test]
async fn submit_media_request_uses_library_request_quality_profile_allowlist() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    harness
        .app
        .update_library_settings(
            &harness.user,
            &library_id,
            LibrarySettingsOverrideDraft {
                request_quality_profile_ids: Some(vec!["1080p".to_string(), "4k".to_string()]),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("request profile allowlist should save");

    let mut input = media_request_input(library_id.clone(), 9026);
    input.requested_quality_profile_id = Some("1080p".to_string());
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("allowlisted request profile should be accepted");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].requested_quality_profile_id.as_deref(),
        Some("1080p")
    );
    assert_eq!(
        requests[0].requested_quality_profile_name.as_deref(),
        Some("1080P")
    );
}

#[tokio::test]
async fn submit_media_request_rejects_profiles_outside_library_request_allowlist() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    harness
        .app
        .update_library_settings(
            &harness.user,
            &library_id,
            LibrarySettingsOverrideDraft {
                request_quality_profile_ids: Some(vec!["1080p".to_string()]),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("request profile allowlist should save");

    let mut input = media_request_input(library_id, 9027);
    input.requested_quality_profile_id = Some("4k".to_string());
    let error = harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect_err("request profile outside allowlist should fail");

    assert_matches!(
        error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("not allowed"),
        "unexpected error: {error:?}"
    );
    assert!(harness.media_requests.requests.lock().await.is_empty());
}

#[tokio::test]
async fn submit_media_request_defaults_missing_profile_to_library_request_default() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    harness
        .app
        .update_library_settings(
            &harness.user,
            &library_id,
            LibrarySettingsOverrideDraft {
                request_quality_profile_ids: Some(vec!["1080p".to_string(), "4k".to_string()]),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("request profile allowlist should save");

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id, 9028))
        .await
        .expect("missing profile should use request default");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(
        requests[0].requested_quality_profile_id.as_deref(),
        Some("1080p")
    );
}

#[tokio::test]
async fn media_request_activity_is_visible_to_library_viewers() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id.clone(), 9021))
        .await
        .expect("request submission should succeed");

    let viewer = library_permission_user(
        "request-activity-viewer",
        &library_id,
        &[scryer_domain::LibraryPermission::View],
    );
    let activities = harness
        .app
        .recent_activity(&viewer, 10, 0)
        .await
        .expect("request activity should be visible");

    assert_eq!(activities.len(), 1);
    assert_eq!(activities[0].kind, ActivityKind::SystemNotice);
    assert!(
        activities[0].message.contains("Requested 'Glass Harbor'"),
        "unexpected activity message: {}",
        activities[0].message
    );
}

#[tokio::test]
async fn submit_media_request_duplicate_same_user_creates_separate_submission_and_event() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let input = media_request_input(library_id, 9011);

    let first = harness
        .app
        .submit_media_request(&harness.user, input.clone())
        .await
        .expect("first request should succeed");
    let second = harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("duplicate request should succeed opaquely");

    assert_ne!(first.request_id, second.request_id);
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 2);
    assert!(requests.iter().all(|request| request.requesters.len() == 1));
    let request_ids = requests
        .iter()
        .map(|request| request.id.clone())
        .collect::<HashSet<_>>();
    assert_eq!(request_ids.len(), 2);
    drop(requests);

    let events = harness.domain_events.events.lock().await;
    assert_eq!(events.len(), 2);
    assert!(
        events
            .iter()
            .all(|event| matches!(event.payload, DomainEventPayload::MediaRequestSubmitted(_)))
    );
}

#[tokio::test]
async fn submit_media_request_second_user_creates_private_submission_without_exposing_prior_request()
 {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let input = media_request_input(library_id.clone(), 9012);
    let second_user = library_permission_user(
        "requester-two",
        &library_id,
        &[scryer_domain::LibraryPermission::Request],
    );

    let first = harness
        .app
        .submit_media_request(&harness.user, input.clone())
        .await
        .expect("first request should succeed");
    let second = harness
        .app
        .submit_media_request(&second_user, input)
        .await
        .expect("second request should attach opaquely");

    assert_ne!(first.request_id, second.request_id);
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 2);
    assert!(requests.iter().all(|request| request.requesters.len() == 1));
    let requester_ids = requests
        .iter()
        .flat_map(|request| request.requesters.iter().map(|entry| entry.user_id.clone()))
        .collect::<HashSet<_>>();
    assert!(requester_ids.contains(&harness.user.id));
    assert!(requester_ids.contains(&second_user.id));
    assert_eq!(requester_ids.len(), 2);
    drop(requests);

    let events = harness.domain_events.events.lock().await;
    let request_ids = events
        .iter()
        .map(|event| match &event.payload {
            DomainEventPayload::MediaRequestSubmitted(data) => data.request_id.clone(),
            other => panic!("unexpected event payload: {other:?}"),
        })
        .collect::<HashSet<_>>();
    assert_eq!(events.len(), 2);
    assert_eq!(request_ids.len(), 2);
}

#[tokio::test]
async fn submit_media_request_accepts_search_correlation_id_without_tvdb() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9019);
    input.external_ids = vec![ExternalId::new("imdb".to_string(), "tt7654321".to_string())];

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("imdb-backed search request should succeed");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].external_ids,
        vec![ExternalId::new("imdb".to_string(), "tt7654321".to_string())]
    );
}

#[tokio::test]
async fn submit_media_request_enriches_movie_external_ids_from_metadata() {
    let harness = bootstrap_media_request_app();
    let tvdb_id = 91_001;
    let mut movie = make_movie_metadata(tvdb_id, "External Movie");
    movie.imdb_id = "tt9100100".to_string();
    movie.tmdb_id = Some(810_010);
    movie.anidb_id = Some(710_010);
    movie.overview = "Hydrated overview".to_string();
    movie.ratings = TitleRatingSummary {
        rating: Some(8.6),
        rating_sources: vec!["imdb".to_string(), "tmdb".to_string()],
        external_ratings: vec![TitleExternalRating {
            source: "imdb".to_string(),
            value: Some(8.6),
            score: None,
            normalized: 8.6,
            votes: Some(12_345),
            url: "https://www.imdb.com/title/tt9100100/".to_string(),
        }],
    };
    let expected_rating_summary = movie.ratings.clone();
    let hydration_result =
        crate::catalog::facets::handler::movie_to_hydration_result(movie.clone(), "eng");
    let expected_external_ids = normalize_media_request_external_ids(
        crate::catalog::facets::handler::external_ids_from_hydration_metadata(
            vec![external_id("TVDB", tvdb_id)],
            &hydration_result.metadata_update,
        ),
    )
    .expect("hydration external ids should normalize");
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            movies: HashMap::from([(tvdb_id, movie)]),
            ..Default::default()
        }))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, tvdb_id);
    input.title = "External Movie".to_string();
    input.external_ids = vec![external_id("TVDB", tvdb_id)];
    input.overview = Some("Submitted overview".to_string());

    app.submit_media_request(&harness.user, input)
        .await
        .expect("TVDB-backed movie request should succeed");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].overview.as_deref(), Some("Hydrated overview"));
    assert_eq!(requests[0].rating_summary, expected_rating_summary);
    assert_eq!(requests[0].external_ids, expected_external_ids);
    assert_external_ids(
        &requests[0].external_ids,
        &[
            ("anidb", "710010"),
            ("imdb", "tt9100100"),
            ("tmdb", "810010"),
            ("tvdb", "91001"),
        ],
    );
}

#[tokio::test]
async fn submit_media_request_enriches_tmdb_only_movie_from_title_ref() {
    let harness = bootstrap_media_request_app();
    let tvdb_id = 91_021;
    let tmdb_id = 810_021;
    let mut movie = make_movie_metadata(tvdb_id, "TMDB Request Movie");
    movie.smg_id = Some(1_810_021);
    movie.tmdb_id = Some(tmdb_id);
    movie.imdb_id = "tt8100021".to_string();
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            movies: HashMap::from([(tvdb_id, movie)]),
            ..Default::default()
        }))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, tvdb_id);
    input.title = "TMDB Request Movie".to_string();
    input.external_ids = vec![external_id("tmdb", tmdb_id)];

    app.submit_media_request(&harness.user, input)
        .await
        .expect("TMDB-only movie request should enrich");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_external_ids(
        &requests[0].external_ids,
        &[
            ("imdb", "tt8100021"),
            ("smg", "1810021"),
            ("tmdb", "810021"),
            ("tvdb", "91021"),
        ],
    );
}

/// A series request that names only a TMDB id asks SMG to resolve (and, if
/// needed, create) the series, then enriches it by the SMG title id it gets
/// back. The series has no TVDB id at all.
#[tokio::test]
async fn submit_media_request_resolves_tmdb_only_series_by_smg_title_id() {
    let harness = bootstrap_media_request_app();
    let smg_id = 1_880_303;
    let tmdb_id = 880_303;
    let mut series = make_series_metadata(0, "TMDB Request Series");
    series.smg_id = Some(smg_id);
    series.tmdb_id = Some(tmdb_id);
    let gateway = MediaRequestMetadataGateway {
        series: HashMap::from([(smg_id, series)]),
        ..Default::default()
    };
    let resolve_calls = gateway.resolve_calls.clone();
    let app = harness
        .app
        .with_test_overrides(|builder| builder.with_metadata_gateway(Arc::new(gateway)));
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, 0);
    input.facet = MediaFacet::Series;
    input.title = "TMDB Request Series".to_string();
    input.external_ids = vec![ExternalId::with_kind("tmdb", "series", tmdb_id.to_string())];

    app.submit_media_request(&harness.user, input)
        .await
        .expect("TMDB-only series request should enrich");

    assert_eq!(
        resolve_calls.lock().expect("resolve calls lock").as_slice(),
        &[("series".to_string(), true)]
    );
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_external_ids(
        &requests[0].external_ids,
        &[("smg", "1880303"), ("tmdb", "880303")],
    );
}

#[tokio::test]
async fn submit_media_request_enriches_anime_external_ids_from_hydration_metadata() {
    let harness = bootstrap_media_request_app();
    let tvdb_id = 91_101;
    let mut series = make_series_metadata(tvdb_id, "Mapped Anime");
    series.anime_mappings = vec![AnimeMapping {
        mal_id: Some(111_001),
        mal_dub_id: None,
        anilist_id: Some(222_002),
        anidb_id: Some(333_003),
        kitsu_id: Some(444_004),
        simkl_id: Some(555_005),
        thetvdb_id: Some(tvdb_id),
        themoviedb_id: Some(666_006),
        imdb_id: Some(777_007),
        trakt_id: Some(888_008),
        alt_tvdb_id: None,
        thetvdb_season: None,
        thetvdb_part: None,
        score: None,
        anime_media_type: "tv".to_string(),
        global_media_type: "series".to_string(),
        status: "current".to_string(),
        mapping_type: "default".to_string(),
        episode_mappings: Vec::new(),
    }];
    let hydration_result =
        crate::catalog::facets::handler::series_to_hydration_result(series.clone(), "eng");
    let expected_external_ids = normalize_media_request_external_ids(
        crate::catalog::facets::handler::external_ids_from_hydration_metadata(
            vec![external_id("tvdb", tvdb_id)],
            &hydration_result.metadata_update,
        ),
    )
    .expect("hydration external ids should normalize");
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            series: HashMap::from([(tvdb_id, series)]),
            ..Default::default()
        }))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    let mut input = media_request_input(library_id, tvdb_id);
    input.facet = MediaFacet::Anime;
    input.title = "Mapped Anime".to_string();
    input.external_ids = vec![external_id("tvdb", tvdb_id)];

    app.submit_media_request(&harness.user, input)
        .await
        .expect("TVDB-backed anime request should succeed");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].external_ids, expected_external_ids);
    assert_external_ids(
        &requests[0].external_ids,
        &[
            ("anidb", "333003"),
            ("anilist", "222002"),
            ("imdb", "tt777007"),
            ("kitsu", "444004"),
            ("mal", "111001"),
            ("simkl", "555005"),
            ("tmdb", "666006"),
            ("trakt", "888008"),
            ("tvdb", "91101"),
        ],
    );
}

#[tokio::test]
async fn submit_media_request_keeps_original_ids_when_metadata_enrichment_fails() {
    let harness = bootstrap_media_request_app();
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            fail_detail: true,
            ..Default::default()
        }))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 91_201);
    input.external_ids = vec![external_id("TVDB", 91_201)];
    input.overview = Some("Submitted overview".to_string());
    let submitted_rating_summary = TitleRatingSummary {
        rating: Some(7.4),
        rating_sources: vec!["tmdb".to_string()],
        external_ratings: vec![TitleExternalRating {
            source: "tmdb".to_string(),
            value: Some(7.4),
            score: None,
            normalized: 7.4,
            votes: Some(9_876),
            url: "https://www.themoviedb.org/movie/91201".to_string(),
        }],
    };
    input.rating_summary = submitted_rating_summary.clone();

    app.submit_media_request(&harness.user, input)
        .await
        .expect("metadata failure should fail open");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].overview.as_deref(), Some("Submitted overview"));
    assert_eq!(requests[0].rating_summary, submitted_rating_summary);
    assert_external_ids(&requests[0].external_ids, &[("tvdb", "91201")]);
}

#[tokio::test]
async fn submit_media_request_checks_existing_titles_against_enriched_ids() {
    let harness = bootstrap_media_request_app();
    let tvdb_id = 91_301;
    let tmdb_id = 813_010;
    let mut movie = make_movie_metadata(tvdb_id, "Existing Via Tmdb");
    movie.tmdb_id = Some(tmdb_id);
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            movies: HashMap::from([(tvdb_id, movie)]),
            ..Default::default()
        }))
    });
    let mut existing = make_due_hydration_title("existing-tmdb", MediaFacet::Movie, tvdb_id);
    existing.external_ids = vec![external_id("tmdb", tmdb_id)];
    harness.titles.store.lock().await.push(existing);

    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, tvdb_id);
    input.external_ids = vec![external_id("tvdb", tvdb_id)];

    let error = app
        .submit_media_request(&harness.user, input)
        .await
        .expect_err("enriched tmdb identity should block existing title request");

    assert_matches!(
        error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("already exists"),
        "unexpected error: {error:?}"
    );
    assert!(harness.media_requests.requests.lock().await.is_empty());
}

#[tokio::test]
async fn submit_media_request_rejects_ids_that_cannot_correlate_to_smg_search() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9020);
    input.external_ids = vec![ExternalId::new("unknown".to_string(), "opaque".to_string())];

    let error = harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect_err("unsupported identity should fail");

    assert_matches!(
        error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("searchable SMG identifier"),
        "unexpected error: {error:?}"
    );
}

#[tokio::test]
async fn submit_media_request_allows_same_identity_in_different_libraries() {
    let harness = bootstrap_media_request_app();
    let default_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let alternate_library_id = "movie-library-alt".to_string();
    harness
        .libraries
        .libraries
        .lock()
        .await
        .push(custom_movie_library(&alternate_library_id, "Movie Alt"));

    harness
        .app
        .submit_media_request(
            &harness.user,
            media_request_input(default_library_id.clone(), 9013),
        )
        .await
        .expect("default library request should succeed");
    harness
        .app
        .submit_media_request(
            &harness.user,
            media_request_input(alternate_library_id.clone(), 9013),
        )
        .await
        .expect("alternate library request should succeed");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 2);
    assert!(
        requests
            .iter()
            .any(|request| request.library_id == default_library_id)
    );
    assert!(
        requests
            .iter()
            .any(|request| request.library_id == alternate_library_id)
    );
}

#[tokio::test]
async fn submit_media_request_blocks_existing_title_in_target_library() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    harness
        .titles
        .store
        .lock()
        .await
        .push(make_due_hydration_title(
            "existing-movie",
            MediaFacet::Movie,
            9014,
        ));

    let error = harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id, 9014))
        .await
        .expect_err("existing title identity should block request");

    assert_matches!(
        error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("already exists"),
        "unexpected error: {error:?}"
    );
    assert!(harness.media_requests.requests.lock().await.is_empty());
    assert!(harness.domain_events.events.lock().await.is_empty());
}

#[tokio::test]
async fn submit_media_request_requires_request_permission_and_matching_facet() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let requestless_user = library_permission_user("viewer", &library_id, &[]);

    let permission_error = harness
        .app
        .submit_media_request(
            &requestless_user,
            media_request_input(library_id.clone(), 9015),
        )
        .await
        .expect_err("request permission should be required");
    assert_matches!(
        permission_error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. },
        "unexpected permission error: {permission_error:?}"
    );

    let mut mismatched = media_request_input(library_id, 9016);
    mismatched.facet = MediaFacet::Series;
    let facet_error = harness
        .app
        .submit_media_request(&harness.user, mismatched)
        .await
        .expect_err("facet mismatch should fail");
    assert_matches!(
        facet_error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("facet"),
        "unexpected facet error: {facet_error:?}"
    );
}

#[tokio::test]
async fn submit_media_request_rejects_manage_titles_shadowed_request_permission() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let manager = library_permission_user(
        "manage-title-requester",
        &library_id,
        &[
            scryer_domain::LibraryPermission::ManageTitles,
            scryer_domain::LibraryPermission::Request,
            scryer_domain::LibraryPermission::AutoApproveRequests,
        ],
    );

    let error = harness
        .app
        .submit_media_request(&manager, media_request_input(library_id, 9037))
        .await
        .expect_err("manage titles should suppress personal request submission");

    assert_matches!(
        error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. },
        "unexpected error: {error:?}"
    );
    assert!(harness.media_requests.requests.lock().await.is_empty());
}

#[tokio::test]
async fn submit_media_request_allows_mixed_manage_and_request_libraries() {
    let harness = bootstrap_media_request_app();
    let managed_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let request_library_id = "movie-library-requestable".to_string();
    harness
        .libraries
        .libraries
        .lock()
        .await
        .push(custom_movie_library(
            &request_library_id,
            "Movie Requestable",
        ));
    let actor = library_permission_user_with_grants(
        "mixed-requester",
        &[
            (
                managed_library_id.as_str(),
                &[scryer_domain::LibraryPermission::ManageTitles][..],
            ),
            (
                request_library_id.as_str(),
                &[scryer_domain::LibraryPermission::Request][..],
            ),
        ],
    );

    harness
        .app
        .submit_media_request(
            &actor,
            media_request_input(request_library_id.clone(), 9038),
        )
        .await
        .expect("request-only library should accept submission");
    let managed_error = harness
        .app
        .submit_media_request(&actor, media_request_input(managed_library_id, 9039))
        .await
        .expect_err("managed library should reject personal submission");

    assert_matches!(
        managed_error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. },
        "unexpected managed-library error: {managed_error:?}"
    );
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].library_id, request_library_id);
    drop(requests);

    let requestable_libraries = harness
        .app
        .list_libraries_for_permission(
            &actor,
            Some(MediaFacet::Movie),
            scryer_domain::LibraryPermission::Request,
        )
        .await
        .expect("requestable libraries should load");
    assert_eq!(requestable_libraries.len(), 1);
    assert_eq!(requestable_libraries[0].id, request_library_id);
}

#[tokio::test]
async fn list_media_requests_filters_by_facet_and_manageable_libraries() {
    let harness = bootstrap_media_request_app();
    let default_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let alternate_library_id = "movie-library-queue".to_string();
    harness
        .libraries
        .libraries
        .lock()
        .await
        .push(custom_movie_library(&alternate_library_id, "Movie Queue"));

    harness
        .app
        .submit_media_request(
            &harness.user,
            media_request_input(default_library_id.clone(), 9017),
        )
        .await
        .expect("default library request should succeed");
    harness
        .app
        .submit_media_request(
            &harness.user,
            media_request_input(alternate_library_id.clone(), 9018),
        )
        .await
        .expect("alternate library request should succeed");

    let queue_manager = library_permission_user(
        "queue-manager",
        &alternate_library_id,
        &[scryer_domain::LibraryPermission::ManageTitles],
    );
    let requests = harness
        .app
        .list_media_requests(
            &queue_manager,
            ListMediaRequestsInput {
                facet: Some(MediaFacet::Movie),
                library_ids: Some(vec![default_library_id, alternate_library_id.clone()]),
                status: Some(MediaRequestStatus::Pending),
                requester_user_id: None,
                ..Default::default()
            },
        )
        .await
        .expect("request list should load");

    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].library_id, alternate_library_id);
    assert_eq!(requests[0].requesters.len(), 1);
}

#[tokio::test]
async fn manager_queue_filters_by_requester_within_manageable_libraries() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let other_library_id = "movie-library-unmanaged".to_string();
    harness
        .libraries
        .libraries
        .lock()
        .await
        .push(custom_movie_library(&other_library_id, "Unmanaged Movies"));
    let second_requester = library_permission_user(
        "queue-filter-requester",
        &library_id,
        &[scryer_domain::LibraryPermission::Request],
    );

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id.clone(), 9041))
        .await
        .expect("first requester's request should succeed");
    harness
        .app
        .submit_media_request(
            &second_requester,
            media_request_input(library_id.clone(), 9042),
        )
        .await
        .expect("second requester's request should succeed");
    harness
        .app
        .submit_media_request(
            &harness.user,
            media_request_input(other_library_id.clone(), 9043),
        )
        .await
        .expect("unmanaged library request should succeed");

    let queue_manager = library_permission_user(
        "queue-filter-manager",
        &library_id,
        &[scryer_domain::LibraryPermission::ManageTitles],
    );
    let list = |requester_user_id: Option<String>| {
        harness.app.list_media_requests(
            &queue_manager,
            ListMediaRequestsInput {
                facet: Some(MediaFacet::Movie),
                library_ids: None,
                status: None,
                requester_user_id,
                ..Default::default()
            },
        )
    };

    let unfiltered = list(None).await.expect("queue should load");
    assert_eq!(unfiltered.len(), 2);

    let filtered = list(Some(second_requester.id.clone()))
        .await
        .expect("filtered queue should load");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].created_by_user_id, second_requester.id);

    // The filter narrows the manager's queue; it never reaches a library the
    // manager cannot already see.
    let first_requester = list(Some(harness.user.id.clone()))
        .await
        .expect("filtered queue should load");
    assert_eq!(first_requester.len(), 1);
    assert_eq!(first_requester[0].library_id, library_id);

    let blank = list(Some("   ".to_string()))
        .await
        .expect("blank filter should load");
    assert_eq!(blank.len(), 2);
}

#[tokio::test]
async fn list_my_media_requests_filters_to_requester_owned_requests() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let second_user = library_permission_user(
        "requester-owned-list",
        &library_id,
        &[scryer_domain::LibraryPermission::Request],
    );

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id.clone(), 9031))
        .await
        .expect("first user's request should succeed");
    harness
        .app
        .submit_media_request(&second_user, media_request_input(library_id, 9032))
        .await
        .expect("second user's request should succeed");

    let requests = harness
        .app
        .list_my_media_requests(
            &second_user,
            ListMediaRequestsInput {
                facet: Some(MediaFacet::Movie),
                library_ids: None,
                status: None,
                requester_user_id: None,
                ..Default::default()
            },
        )
        .await
        .expect("own requests should load");

    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].created_by_user_id, second_user.id);
    assert!(
        requests[0]
            .requesters
            .iter()
            .any(|requester| requester.user_id == second_user.id)
    );
}

#[tokio::test]
async fn request_only_user_can_list_submitted_bluey_series_request() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let requester = library_permission_user(
        "bluey-requester-owned-list",
        &library_id,
        &[scryer_domain::LibraryPermission::Request],
    );
    let mut input = media_request_input(library_id.clone(), 353546);
    input.facet = MediaFacet::Series;
    input.title = "Bluey".to_string();
    input.sort_title = Some("Bluey".to_string());
    input.slug = Some("bluey".to_string());
    input.year = Some(2018);
    input.content_status = Some("Continuing".to_string());
    input.requested_monitor_type = Some("allEpisodes".to_string());
    input.external_ids = vec![
        ExternalId::new("tvdb".to_string(), "353546".to_string()),
        ExternalId::new("imdb".to_string(), "tt7678620".to_string()),
    ];

    harness
        .app
        .submit_media_request(&requester, input)
        .await
        .expect("request-only Bluey submission should succeed");

    let requests = harness
        .app
        .list_my_media_requests(
            &requester,
            ListMediaRequestsInput {
                facet: Some(MediaFacet::Series),
                library_ids: None,
                status: Some(MediaRequestStatus::Pending),
                requester_user_id: None,
                ..Default::default()
            },
        )
        .await
        .expect("requester should list own Bluey request");

    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].library_id, library_id);
    assert_eq!(requests[0].facet, MediaFacet::Series);
    assert_eq!(requests[0].title, "Bluey");
    assert_eq!(requests[0].status, MediaRequestStatus::Pending);
    assert_eq!(requests[0].created_by_user_id, requester.id);
    assert_eq!(
        requests[0].requested_monitor_type.as_deref(),
        Some("allepisodes")
    );
    assert!(
        requests[0]
            .requesters
            .iter()
            .any(|entry| entry.user_id == requester.id)
    );
}

#[tokio::test]
async fn requester_can_update_pending_request_preferences() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    harness
        .app
        .update_library_settings(
            &harness.user,
            &library_id,
            LibrarySettingsOverrideDraft {
                request_quality_profile_ids: Some(vec!["1080p".to_string(), "4k".to_string()]),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("request profile allowlist should save");
    let mut input = media_request_input(library_id, 9033);
    input.facet = MediaFacet::Series;
    input.requested_lease_days = Some(30);

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("request should succeed");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();

    let updated = harness
        .app
        .update_my_media_request(
            &harness.user,
            UpdateMediaRequestInput {
                request_id,
                requested_quality_profile_id: "1080p".to_string(),
                requested_monitor_type: Some("allEpisodes".to_string()),
                requested_monitor_selection: None,
                requested_lease_days: None,
                requested_required_audio_languages: None,
                requested_preferred_audio_languages: None,
            },
        )
        .await
        .expect("requester should update pending request");
    assert_eq!(updated.requested_lease_days, Some(30));
    let cleared = harness
        .app
        .update_my_media_request(
            &harness.user,
            UpdateMediaRequestInput {
                request_id: updated.id.clone(),
                requested_quality_profile_id: "1080p".into(),
                requested_monitor_type: Some("allEpisodes".into()),
                requested_monitor_selection: None,
                requested_lease_days: Some(None),
                requested_required_audio_languages: None,
                requested_preferred_audio_languages: None,
            },
        )
        .await
        .expect("explicit forever remains available");
    assert_eq!(cleared.requested_lease_days, None);

    assert_eq!(
        updated.requested_quality_profile_id.as_deref(),
        Some("1080p")
    );
    assert_eq!(
        updated.requested_quality_profile_name.as_deref(),
        Some("1080P")
    );
    assert_eq!(
        updated.requested_monitor_type.as_deref(),
        Some("allepisodes")
    );

    let events = harness.domain_events.events.lock().await;
    assert!(
        events
            .iter()
            .any(|event| matches!(event.payload, DomainEventPayload::MediaRequestUpdated(_)))
    );
}

#[tokio::test]
async fn requester_can_cancel_pending_request_without_resolving_overlapping_requests() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let input = media_request_input(library_id, 9034);

    harness
        .app
        .submit_media_request(&harness.user, input.clone())
        .await
        .expect("first request should succeed");
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("duplicate request should succeed");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();

    let canceled = harness
        .app
        .cancel_my_media_request(&harness.user, &request_id)
        .await
        .expect("requester should cancel pending request");

    assert_eq!(canceled, 1);
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].status, MediaRequestStatus::Canceled);
    assert_eq!(requests[1].status, MediaRequestStatus::Pending);
}

#[tokio::test]
async fn requester_cannot_update_or_cancel_after_manager_resolution() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id, 9035))
        .await
        .expect("request should succeed");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();
    harness
        .app
        .dismiss_media_request(&harness.manager, &request_id)
        .await
        .expect("manager should reject request");

    let update_error = harness
        .app
        .update_my_media_request(
            &harness.user,
            UpdateMediaRequestInput {
                request_id: request_id.clone(),
                requested_quality_profile_id: "1080p".to_string(),
                requested_monitor_type: None,
                requested_monitor_selection: None,
                requested_lease_days: None,
                requested_required_audio_languages: None,
                requested_preferred_audio_languages: None,
            },
        )
        .await
        .expect_err("resolved request cannot be updated");
    assert_matches!(
        update_error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("no longer pending"),
        "unexpected update error: {update_error:?}"
    );

    let cancel_error = harness
        .app
        .cancel_my_media_request(&harness.user, &request_id)
        .await
        .expect_err("resolved request cannot be canceled");
    assert_matches!(
        cancel_error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("no longer pending"),
        "unexpected cancel error: {cancel_error:?}"
    );
}

#[tokio::test]
async fn manager_reopens_a_dismissed_request_keeping_requester_and_recording_the_reopen() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id, 9036))
        .await
        .expect("request should succeed");
    let original = harness.media_requests.requests.lock().await[0].clone();
    harness
        .app
        .dismiss_media_request(&harness.manager, &original.id)
        .await
        .expect("manager should dismiss request");

    let reopened = harness
        .app
        .reopen_media_request(&harness.manager, &original.id)
        .await
        .expect("manager should reopen the dismissed request");

    assert_eq!(reopened.status, MediaRequestStatus::Pending);
    assert_eq!(reopened.created_by_user_id, original.created_by_user_id);
    assert_eq!(reopened.created_at, original.created_at);
    assert_eq!(reopened.resolved_by_user_id, None);
    assert_eq!(reopened.resolved_at, None);
    assert_eq!(harness.media_requests.requests.lock().await.len(), 1);

    let reopen_events = harness
        .domain_events
        .events
        .lock()
        .await
        .iter()
        .filter_map(|event| match &event.payload {
            DomainEventPayload::MediaRequestReopened(data) => {
                Some((event.actor_user_id.clone(), data.request_id.clone()))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        reopen_events,
        vec![(Some(harness.manager.id.clone()), original.id.clone())]
    );

    // From here the ordinary pending paths apply unchanged.
    harness
        .app
        .update_my_media_request(
            &harness.user,
            UpdateMediaRequestInput {
                request_id: original.id.clone(),
                requested_quality_profile_id: "1080p".to_string(),
                requested_monitor_type: None,
                requested_monitor_selection: None,
                requested_lease_days: None,
                requested_required_audio_languages: None,
                requested_preferred_audio_languages: None,
            },
        )
        .await
        .expect("requester can edit the reopened request");
    harness
        .app
        .approve_media_request(
            &harness.manager,
            &original.id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("manager can approve the reopened request");
    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Approved
    );
}

#[tokio::test]
async fn only_a_resolver_can_reopen_and_only_a_dismissed_request() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id.clone(), 9037))
        .await
        .expect("request should succeed");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();

    let pending_error = harness
        .app
        .reopen_media_request(&harness.manager, &request_id)
        .await
        .expect_err("a pending request is not reopened");
    assert_matches!(
        pending_error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("dismissed"),
        "unexpected error: {pending_error:?}"
    );

    harness
        .app
        .dismiss_media_request(&harness.manager, &request_id)
        .await
        .expect("manager should dismiss request");
    let requester_error = harness
        .app
        .reopen_media_request(&harness.user, &request_id)
        .await
        .expect_err("the requester cannot reopen their dismissed request");
    assert_matches!(
        requester_error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. },
        "unexpected error: {requester_error:?}"
    );
    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Rejected
    );

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id, 9038))
        .await
        .expect("second request should succeed");
    let canceled_id = harness.media_requests.requests.lock().await[1].id.clone();
    harness
        .app
        .cancel_my_media_request(&harness.user, &canceled_id)
        .await
        .expect("requester should cancel");
    let canceled_error = harness
        .app
        .reopen_media_request(&harness.manager, &canceled_id)
        .await
        .expect_err("a canceled request is not reopened");
    assert_matches!(
        canceled_error,
        AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. },
        "unexpected error: {canceled_error:?}"
    );
    assert!(
        !harness
            .domain_events
            .events
            .lock()
            .await
            .iter()
            .any(|event| matches!(event.payload, DomainEventPayload::MediaRequestReopened(_)))
    );
}

#[tokio::test]
async fn approval_waits_for_destructive_title_ownership() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id, 9022))
        .await
        .unwrap();
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();
    let first = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request_id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .unwrap();
    let mut pending = harness.media_requests.requests.lock().await[0].clone();
    pending.id = "pending-for-existing-title".into();
    pending.status = scryer_domain::MediaRequestStatus::Pending;
    pending.created_title_id = None;
    let pending_id = pending.id.clone();
    harness.media_requests.requests.lock().await.push(pending);
    let guard = harness
        .app
        .runtime
        .jobs
        .interactive_operation_guards
        .try_acquire(&format!("lifecycle-title:{}", first.title_id))
        .await
        .unwrap();
    let error = harness
        .app
        .approve_media_request(
            &harness.manager,
            &pending_id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect_err("lifecycle owns the title");
    assert!(error.to_string().contains("title is being modified"));
    assert_eq!(
        harness
            .media_requests
            .get(&pending_id)
            .await
            .unwrap()
            .unwrap()
            .status,
        scryer_domain::MediaRequestStatus::Pending
    );
    assert_eq!(harness.titles.store.lock().await.len(), 1);
    drop(guard);
    harness
        .app
        .approve_media_request(
            &harness.manager,
            &pending_id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        harness
            .media_requests
            .get(&pending_id)
            .await
            .unwrap()
            .unwrap()
            .status,
        scryer_domain::MediaRequestStatus::Approved
    );
}

#[tokio::test]
async fn approve_media_request_creates_title_and_resolves_overlapping_pending_requests() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let input = media_request_input(library_id.clone(), 9022);

    harness
        .app
        .submit_media_request(&harness.user, input.clone())
        .await
        .expect("first request should succeed");
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("duplicate request should succeed");

    let request_id = harness.media_requests.requests.lock().await[0].id.clone();
    let outcome = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request_id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("approval should create the title");

    assert!(outcome.search_error.is_none());
    let titles = harness.titles.store.lock().await;
    assert_eq!(titles.len(), 1);
    let title = &titles[0];
    assert_eq!(outcome.title_id, title.id);
    assert_eq!(title.name, "Glass Harbor");
    assert_eq!(title.library_id, library_id);
    assert_eq!(title.year, Some(2026));
    assert_eq!(
        title.poster_url.as_deref(),
        Some("https://example.com/9022.jpg")
    );
    assert!(
        title
            .legacy_tag_bag()
            .iter()
            .any(|tag| tag == "scryer:quality-profile:1080p")
    );
    drop(titles);

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 2);
    assert!(
        requests
            .iter()
            .all(|request| request.status == MediaRequestStatus::Approved)
    );
    assert!(requests.iter().all(|request| {
        request.created_title_id.as_deref() == Some(outcome.title_id.as_str())
            && request.approved_quality_profile_id.as_deref() == Some("1080p")
            && request.approved_quality_profile_name.as_deref() == Some("1080P")
            && request.resolved_by_user_id.as_deref() == Some(harness.manager.id.as_str())
            && request.resolved_at.is_some()
    }));
}

#[tokio::test]
async fn approve_media_request_accepts_legacy_case_profile_id_and_persists_canonical_tag() {
    let harness = bootstrap_media_request_app();
    harness
        .quality_profiles
        .set_profiles(vec![test_quality_profile("wizard-SERIES")])
        .await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    // The catalog holds only the wizard profile, so the request allowlist must
    // name it explicitly: the implicit default allowlist follows the built-in
    // default profile, which is absent from this deliberately reduced catalog.
    harness
        .app
        .update_library_settings(
            &harness.manager,
            &library_id,
            LibrarySettingsOverrideDraft {
                request_quality_profile_ids: Some(vec!["wizard-SERIES".to_string()]),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("allow the wizard profile for requests");
    let mut input = media_request_input(library_id, 9024);
    input.facet = MediaFacet::Series;
    input.requested_quality_profile_id = Some("wizard-SERIES".to_string());

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("request should accept the configured profile");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();
    let outcome = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request_id,
            "wizard-series",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("approval should resolve profile ids case-insensitively");

    let titles = harness.titles.store.lock().await;
    let title = titles
        .iter()
        .find(|title| title.id == outcome.title_id)
        .expect("approved title should exist");
    assert!(
        title
            .legacy_tag_bag()
            .iter()
            .any(|tag| tag == "scryer:quality-profile:wizard-SERIES")
    );
}

#[tokio::test]
async fn approve_series_media_request_applies_requested_monitor_type() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id.clone(), 9030);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("missingAndFutureEpisodes".to_string());

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("series request should succeed");

    let request = harness.media_requests.requests.lock().await[0].clone();
    assert_eq!(
        request.requested_monitor_type.as_deref(),
        Some("missingandfutureepisodes")
    );

    let outcome = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request.id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("approval should create the series title");

    let titles = harness.titles.store.lock().await;
    let title = titles
        .iter()
        .find(|title| title.id == outcome.title_id)
        .expect("approved title should be stored");
    assert!(title.monitored);
    assert!(
        title
            .legacy_tag_bag()
            .iter()
            .any(|tag| tag == "scryer:monitor-type:missingandfutureepisodes")
    );
}

#[tokio::test]
async fn approve_series_media_request_can_override_requested_monitor_type() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, 9036);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("allEpisodes".to_string());

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("series request should succeed");

    let request = harness.media_requests.requests.lock().await[0].clone();
    let outcome = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request.id,
            "1080p",
            Some("none".to_string()),
            None,
            None,
            None,
        )
        .await
        .expect("approval should create the series title");

    let titles = harness.titles.store.lock().await;
    let title = titles
        .iter()
        .find(|title| title.id == outcome.title_id)
        .expect("approved title should be stored");
    assert!(!title.monitored);
    assert!(
        title
            .legacy_tag_bag()
            .iter()
            .any(|tag| tag == "scryer:monitor-type:none")
    );
}

#[tokio::test]
async fn dismiss_media_request_resolves_overlapping_pending_requests_without_title() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let input = media_request_input(library_id, 9023);

    harness
        .app
        .submit_media_request(&harness.user, input.clone())
        .await
        .expect("first request should succeed");
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("duplicate request should succeed");

    let request_id = harness.media_requests.requests.lock().await[0].id.clone();
    let mut notification_wakes = harness
        .app
        .runtime
        .events
        .notification_event_broadcast
        .subscribe();
    let removed = harness
        .app
        .dismiss_media_request(&harness.manager, &request_id)
        .await
        .expect("dismiss should remove the request group");

    assert_eq!(removed, 2);
    timeout(Duration::from_millis(250), notification_wakes.recv())
        .await
        .expect("rejected media request should wake notifications")
        .expect("notification wake sender should remain open");
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 2);
    assert!(
        requests
            .iter()
            .all(|request| request.status == MediaRequestStatus::Rejected)
    );
    assert!(requests.iter().all(|request| {
        request.created_title_id.is_none()
            && request.approved_quality_profile_id.is_none()
            && request.resolved_by_user_id.as_deref() == Some(harness.manager.id.as_str())
            && request.resolved_at.is_some()
    }));
    drop(requests);
    assert!(harness.titles.store.lock().await.is_empty());
}

#[tokio::test]
async fn pending_media_request_counts_deduplicate_duplicate_identity_requests() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let input = media_request_input(library_id, 9024);

    harness
        .app
        .submit_media_request(&harness.user, input.clone())
        .await
        .expect("first request should succeed");
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("duplicate request should succeed");

    let counts = harness
        .app
        .pending_media_request_counts(&harness.manager)
        .await
        .expect("request counts should load");

    assert_eq!(counts.movie, 1);
    assert_eq!(counts.series, 0);
    assert_eq!(counts.anime, 0);
}

#[tokio::test]
async fn media_request_admin_surfaces_require_manage_titles_library_permission() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id.clone(), 9025))
        .await
        .expect("request submission should succeed");

    let config_admin = test_user_with_app_permissions(
        "catalog-config-admin",
        AppPermissionMask::MANAGE_CATALOG_SETTINGS,
    );

    let listed = harness
        .app
        .list_media_requests(
            &config_admin,
            ListMediaRequestsInput {
                facet: Some(MediaFacet::Movie),
                library_ids: None,
                status: Some(MediaRequestStatus::Pending),
                requester_user_id: None,
                ..Default::default()
            },
        )
        .await
        .expect("request list should load");
    assert!(listed.is_empty());

    let counts = harness
        .app
        .pending_media_request_counts(&config_admin)
        .await
        .expect("request counts should load");
    assert_eq!(counts.movie, 0);
    assert_eq!(counts.series, 0);
    assert_eq!(counts.anime, 0);
    assert!(
        !harness
            .app
            .can_manage_media_requests(&config_admin)
            .await
            .expect("permission check should load")
    );

    let events = harness
        .app
        .list_media_request_lifecycle_events_for_manager(&config_admin, 0, 10)
        .await
        .expect("request event list should load");
    assert!(events.is_empty());

    let request_manager = library_permission_user(
        "request-manager",
        &library_id,
        &[scryer_domain::LibraryPermission::ManageTitles],
    );
    let manager_events = harness
        .app
        .list_media_request_lifecycle_events_for_manager(&request_manager, 0, 10)
        .await
        .expect("manager request events should load");
    assert_eq!(manager_events.len(), 1);
}

fn advanced_monitor_selection() -> scryer_domain::MonitorSelection {
    scryer_domain::MonitorSelection {
        seasons: vec![2, 1],
        series_movies: vec![scryer_domain::MonitorSelectionMovie {
            name: "Harbor Movie".to_string(),
            external_ids: vec![ExternalId::new("tvdb".to_string(), "555".to_string())],
        }],
    }
}

#[tokio::test]
async fn dismiss_advanced_season_request_leaves_another_season_approvable() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, 9060);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("advanced".to_string());
    input.requested_monitor_selection = Some(scryer_domain::MonitorSelection {
        seasons: vec![1],
        series_movies: vec![],
    });
    harness
        .app
        .submit_media_request(&harness.user, input.clone())
        .await
        .unwrap();
    let mut other_requester = User::new_admin("other-requester");
    other_requester.authorization = harness.user.authorization.clone();
    input.requested_monitor_selection.as_mut().unwrap().seasons = vec![5];
    harness
        .app
        .submit_media_request(&other_requester, input)
        .await
        .unwrap();

    let requests = harness.media_requests.requests.lock().await.clone();
    assert_ne!(requests[0].id, requests[1].id);
    assert_eq!(
        harness
            .app
            .dismiss_media_request(&harness.manager, &requests[0].id)
            .await
            .unwrap(),
        1
    );
    assert!(harness.titles.store.lock().await.is_empty());
    let pending = harness
        .media_requests
        .get(&requests[1].id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(pending.status, MediaRequestStatus::Pending);
    assert_eq!(pending.requested_monitor_selection.unwrap().seasons, [5]);

    harness
        .app
        .approve_media_request(
            &harness.manager,
            &requests[1].id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("the other season remains independently approvable");
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests[0].status, MediaRequestStatus::Rejected);
    assert_eq!(requests[1].status, MediaRequestStatus::Approved);
}

/// Season 1 and season 2 Advanced requests for one series, the first
/// approved, so the title exists with a season 1 episode monitored, another
/// season 1 episode unmonitored by hand, and season 2 not monitored.
/// Returns the season 2 request and the three episode ids in that order.
async fn advanced_title_awaiting_a_second_season(
    harness: &MediaRequestTestHarness,
    tvdb_id: i64,
) -> (String, String, [String; 3]) {
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, tvdb_id);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("advanced".to_string());
    input.requested_monitor_selection = Some(scryer_domain::MonitorSelection {
        seasons: vec![1],
        series_movies: vec![],
    });
    harness
        .app
        .submit_media_request(&harness.user, input.clone())
        .await
        .unwrap();
    let mut other_requester = User::new_admin("other-requester");
    other_requester.authorization = harness.user.authorization.clone();
    input.requested_monitor_selection.as_mut().unwrap().seasons = vec![2];
    harness
        .app
        .submit_media_request(&other_requester, input)
        .await
        .unwrap();
    let requests = harness.media_requests.requests.lock().await.clone();
    let outcome = harness
        .app
        .approve_media_request(
            &harness.manager,
            &requests[0].id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("the season 1 approval creates the title");
    let title_id = outcome.title_id;

    let shows = &harness.app.services.catalog.shows;
    let mut season_ids = Vec::new();
    for season in ["1", "2"] {
        let collection = harness
            .app
            .create_collection(
                &harness.manager,
                title_id.clone(),
                "season".into(),
                season.into(),
                Some(format!("Season {season}")),
                None,
                Some(season.into()),
                Some(season.into()),
            )
            .await
            .expect("create season collection");
        shows
            .set_collections_monitored(std::slice::from_ref(&collection.id), season == "1")
            .await
            .unwrap();
        season_ids.push(collection.id);
    }
    let mut episode_ids = Vec::new();
    for (collection, season, number, monitored) in [
        (0, "1", "1", true),
        (0, "1", "2", false),
        (1, "2", "1", false),
    ] {
        let episode = harness
            .app
            .create_episode(
                &harness.manager,
                title_id.clone(),
                Some(season_ids[collection].clone()),
                "standard".into(),
                Some(number.into()),
                Some(season.into()),
                Some(format!("S0{season}E0{number}")),
                None,
                None,
                Some(1_500),
                false,
                false,
            )
            .await
            .expect("create episode");
        shows
            .set_episodes_monitored(std::slice::from_ref(&episode.id), monitored)
            .await
            .unwrap();
        episode_ids.push(episode.id);
    }
    (
        title_id,
        requests[1].id.clone(),
        episode_ids.try_into().unwrap(),
    )
}

async fn episode_monitored(
    harness: &MediaRequestTestHarness,
    title_id: &str,
) -> HashMap<String, bool> {
    harness
        .app
        .services
        .catalog
        .shows
        .list_episodes_for_title(title_id)
        .await
        .unwrap()
        .into_iter()
        .map(|episode| (episode.id, episode.monitored))
        .collect()
}

async fn season_collections_monitored(
    harness: &MediaRequestTestHarness,
    title_id: &str,
) -> HashMap<String, bool> {
    harness
        .app
        .services
        .catalog
        .shows
        .list_collections_for_title(title_id)
        .await
        .unwrap()
        .into_iter()
        .map(|collection| (collection.collection_index, collection.monitored))
        .collect()
}

/// Approving a second Advanced season request on a title an earlier approval
/// created monitors the added season and its episodes, and nothing else: the
/// other season keeps an episode unmonitored by hand, and the title's own
/// monitored flag is left as it was, also when the title is unmonitored and
/// when its facet is turned off for the instance (approval does not refuse a
/// turned-off facet; the background passes skip it).
#[tokio::test]
async fn approving_another_advanced_season_monitors_only_that_season() {
    for (title_monitored, facet_disabled) in [(true, false), (false, false), (true, true)] {
        let harness = bootstrap_media_request_app();
        let (title_id, second_request, [kept, hand_unmonitored, added]) =
            advanced_title_awaiting_a_second_season(&harness, 9066).await;
        if !title_monitored {
            let mut titles = harness.titles.store.lock().await;
            let title = titles
                .iter_mut()
                .find(|title| title.id == title_id)
                .unwrap();
            title.monitored = false;
        }
        if facet_disabled {
            super::facet_disabled_jobs::set_disabled_facets(&harness.app, &[MediaFacet::Series])
                .await;
        }

        let outcome = harness
            .app
            .approve_media_request(
                &harness.manager,
                &second_request,
                "1080p",
                None,
                None,
                None,
                None,
            )
            .await
            .expect("the season 2 approval reuses the title");
        assert_eq!(outcome.title_id, title_id);

        let case = format!("title monitored {title_monitored}, facet disabled {facet_disabled}");
        let episodes = episode_monitored(&harness, &title_id).await;
        assert!(episodes[&added], "{case}");
        assert!(episodes[&kept], "{case}");
        assert!(!episodes[&hand_unmonitored], "{case}");
        let seasons = season_collections_monitored(&harness, &title_id).await;
        assert!(seasons["2"], "{case}");
        assert!(seasons["1"], "{case}");
        let titles = harness.titles.store.lock().await;
        let title = titles.iter().find(|title| title.id == title_id).unwrap();
        assert_eq!(title.monitored, title_monitored, "{case}");
    }
}

#[tokio::test]
async fn submit_advanced_series_request_persists_the_monitor_selection() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, 9060);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("advanced".to_string());
    input.requested_monitor_selection = Some(advanced_monitor_selection());

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("advanced series request should succeed");

    let request = harness.media_requests.requests.lock().await[0].clone();
    assert_eq!(request.requested_monitor_type.as_deref(), Some("advanced"));
    let selection = request
        .requested_monitor_selection
        .expect("advanced request should keep its selection");
    // Stored normalized: seasons sorted and de-duplicated.
    assert_eq!(selection.seasons, vec![1, 2]);
    assert_eq!(selection.series_movies.len(), 1);
    assert_eq!(selection.series_movies[0].name, "Harbor Movie");
}

#[tokio::test]
async fn submit_advanced_series_request_without_a_selection_is_rejected() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, 9061);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("advanced".to_string());

    let error = harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect_err("advanced without a selection is a validation error");
    assert_matches!(
        &error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("advanced monitoring"),
        "unexpected error: {error:?}"
    );
}

#[tokio::test]
async fn submit_movie_request_rejects_the_advanced_monitor_type() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9062);
    input.requested_monitor_type = Some("advanced".to_string());
    input.requested_monitor_selection = Some(advanced_monitor_selection());

    let error = harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect_err("advanced monitoring is series-only");
    assert_matches!(
        &error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("series and anime"),
        "unexpected error: {error:?}"
    );
}

#[tokio::test]
async fn submit_non_advanced_series_request_drops_a_supplied_monitor_selection() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, 9063);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("allEpisodes".to_string());
    input.requested_monitor_selection = Some(advanced_monitor_selection());

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("request should succeed");

    let request = harness.media_requests.requests.lock().await[0].clone();
    assert_eq!(
        request.requested_monitor_type.as_deref(),
        Some("allepisodes")
    );
    assert!(request.requested_monitor_selection.is_none());
}

#[tokio::test]
async fn approve_advanced_series_request_applies_the_selection_to_the_created_title() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, 9064);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("advanced".to_string());
    input.requested_monitor_selection = Some(advanced_monitor_selection());

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("advanced series request should succeed");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();

    let outcome = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request_id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("approval should create the title");

    let titles = harness.titles.store.lock().await;
    let title = titles
        .iter()
        .find(|title| title.id == outcome.title_id)
        .expect("approved title should exist");
    assert!(
        title
            .legacy_tag_bag()
            .iter()
            .any(|tag| tag == "scryer:monitor-type:advanced")
    );
    drop(titles);

    let selection = harness
        .titles
        .monitor_selections
        .lock()
        .await
        .get(&outcome.title_id)
        .cloned()
        .expect("approved title should carry the requested selection");
    assert_eq!(selection.seasons, vec![1, 2]);
    assert_eq!(selection.series_movies.len(), 1);
}

#[tokio::test]
async fn approve_advanced_series_request_honours_an_approver_selection_override() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, 9065);
    input.facet = MediaFacet::Series;
    input.requested_monitor_type = Some("advanced".to_string());
    input.requested_monitor_selection = Some(advanced_monitor_selection());

    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("advanced series request should succeed");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();

    let outcome = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request_id,
            "1080p",
            None,
            Some(scryer_domain::MonitorSelection {
                seasons: vec![0, 3],
                series_movies: vec![],
            }),
            None,
            None,
        )
        .await
        .expect("approval should create the title");

    let selection = harness
        .titles
        .monitor_selections
        .lock()
        .await
        .get(&outcome.title_id)
        .cloned()
        .expect("approver override should be stored");
    assert_eq!(selection.seasons, vec![0, 3]);
    assert!(selection.series_movies.is_empty());
}

// ---------------------------------------------------------------------------
// Metadata snapshot (FR-030) and the shared enrichment cache (FR-021)
// ---------------------------------------------------------------------------

fn snapshot_content_ratings() -> Vec<crate::ContentRating> {
    vec![crate::ContentRating {
        country: "usa".to_string(),
        certifications: vec![crate::ContentCertification {
            value: "PG-13".to_string(),
            source: "tmdb".to_string(),
            release_type: Some(3),
        }],
        age_rating: Some(13),
        age_rating_source: Some("tmdb".to_string()),
    }]
}

fn snapshot_mdblist() -> crate::MdblistSummary {
    crate::MdblistSummary {
        mdblist_id: "mdb-fixture".to_string(),
        trakt_id: Some(4242),
        score: Some(70.0),
        score_average: Some(68.5),
        age_rating: Some(13),
        certification: "PG-13".to_string(),
        commonsense: Some(false),
    }
}

fn snapshot_award() -> crate::TitleAward {
    crate::TitleAward {
        award_qid: "Q100".to_string(),
        award_label: "Fixture Prize".to_string(),
        year: Some(2026),
        recipient_qid: "Q200".to_string(),
        recipient_label: "Fixture Subject".to_string(),
        claim_side: "nominee".to_string(),
    }
}

fn adult_canonical_tag() -> scryer_domain::CanonicalMediaTag {
    scryer_domain::CanonicalMediaTag {
        affinity_signals: Vec::new(),
        key: "canonical:genre:fixture".to_string(),
        category: "genre".to_string(),
        name: "Fixture".to_string(),
        confidence: Some(0.9),
        sources: vec!["fixture".to_string()],
        source_tag_keys: vec![],
        is_adult: true,
        is_spoiler: false,
    }
}

fn widen_movie_for_snapshot(movie: &mut MovieMetadata) {
    movie.genres = vec!["Drama".to_string(), "Thriller".to_string()];
    movie.content_ratings = snapshot_content_ratings();
    movie.mdblist = Some(snapshot_mdblist());
    movie.awards = vec![snapshot_award()];
    movie.tmdb_vote_average = Some(7.25);
    movie.tmdb_vote_count = Some(4321);
    movie.popularity = Some(19.5);
    movie.is_adult = true;
}

fn widen_series_for_snapshot(series: &mut SeriesMetadata) {
    series.genres = vec!["Drama".to_string()];
    series.content_ratings = snapshot_content_ratings();
    series.mdblist = Some(snapshot_mdblist());
    series.awards = vec![snapshot_award()];
    series.is_adult = true;
}

#[test]
fn media_request_snapshot_round_trips_a_movie() {
    let mut movie = make_movie_metadata(92_001, "Snapshot Movie");
    widen_movie_for_snapshot(&mut movie);
    let captured_at = chrono::Utc::now();

    let snapshot = crate::MediaRequestMetadataSnapshot::from_movie(&movie, captured_at);

    assert_eq!(
        snapshot.schema_version,
        crate::MEDIA_REQUEST_SNAPSHOT_SCHEMA_VERSION
    );
    assert!(!snapshot.partial);
    assert!(snapshot.missing.is_empty());
    assert_eq!(snapshot.source.as_deref(), Some("smg_movie"));
    assert_eq!(
        snapshot.genres,
        vec!["Drama".to_string(), "Thriller".to_string()]
    );
    assert_eq!(snapshot.content_ratings, snapshot_content_ratings());
    assert_eq!(snapshot.mdblist, Some(snapshot_mdblist()));
    assert_eq!(snapshot.awards, vec![snapshot_award()]);
    assert_eq!(snapshot.tmdb_vote_average, Some(7.25));
    assert_eq!(snapshot.tmdb_vote_count, Some(4321));
    assert_eq!(snapshot.popularity, Some(19.5));
    assert_eq!(snapshot.runtime_minutes, Some(100));
    assert_eq!(snapshot.studio.as_deref(), Some("Test Studio"));
    assert_eq!(snapshot.release_date.as_deref(), Some("2026-01-01"));
    assert!(snapshot.first_aired.is_none(), "movies have no first_aired");
    assert!(snapshot.is_adult);

    let reparsed = crate::MediaRequestMetadataSnapshot::parse(&snapshot.to_json());
    assert_eq!(reparsed, snapshot);
}

/// The gateway answers for the title. A tag flagged adult, such as Nudity,
/// does not make the title adult, and a title without one can be.
#[test]
fn media_request_snapshot_takes_the_gateways_adult_answer_and_not_the_tags() {
    let captured_at = chrono::Utc::now();
    for (is_adult, canonical_tags) in [(false, vec![adult_canonical_tag()]), (true, vec![])] {
        let mut movie = make_movie_metadata(92_003, "Snapshot Movie");
        movie.is_adult = is_adult;
        movie.canonical_tags = canonical_tags.clone();
        let snapshot = crate::MediaRequestMetadataSnapshot::from_movie(&movie, captured_at);
        assert_eq!(snapshot.is_adult, is_adult);

        let mut series = make_series_metadata(92_004, "Snapshot Series");
        series.is_adult = is_adult;
        series.canonical_tags = canonical_tags;
        let snapshot = crate::MediaRequestMetadataSnapshot::from_series(&series, &[], captured_at);
        assert_eq!(snapshot.is_adult, is_adult);
    }
}

#[test]
fn media_request_snapshot_round_trips_a_series() {
    let mut series = make_series_metadata(92_002, "Snapshot Series");
    widen_series_for_snapshot(&mut series);
    let captured_at = chrono::Utc::now();

    let snapshot = crate::MediaRequestMetadataSnapshot::from_series(&series, &[], captured_at);

    assert!(!snapshot.partial);
    assert_eq!(snapshot.source.as_deref(), Some("smg_series"));
    assert_eq!(snapshot.first_aired.as_deref(), Some("2026-01-01"));
    assert_eq!(snapshot.network.as_deref(), Some("Test Network"));
    assert_eq!(snapshot.country.as_deref(), Some("JP"));
    assert!(
        snapshot.release_date.is_none(),
        "series have no release_date"
    );
    assert!(
        snapshot.tmdb_vote_average.is_none() && snapshot.tmdb_vote_count.is_none(),
        "SMG publishes TMDB vote aggregates on movies only"
    );
    assert_eq!(snapshot.content_ratings, snapshot_content_ratings());

    let reparsed = crate::MediaRequestMetadataSnapshot::parse(&snapshot.to_json());
    assert_eq!(reparsed, snapshot);
}

fn snapshot_episode(
    season_number: i32,
    episode_number: i32,
    aired: &str,
) -> crate::EpisodeMetadata {
    crate::EpisodeMetadata {
        tvdb_id: i64::from(season_number * 100 + episode_number),
        tmdb_id: None,
        episode_number,
        name: format!("Episode {season_number}x{episode_number}"),
        aired: aired.to_string(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number,
        image_url: String::new(),
    }
}

/// The shape comes from the hydration's episode list, not from the series copy
/// it hands back for the snapshot, which carries no episodes.
#[test]
fn media_request_snapshot_series_shape_counts_the_hydrated_episodes() {
    let mut series = make_series_metadata(92_003, "Shaped Series");
    series.episodes = vec![
        snapshot_episode(0, 1, "2020-01-01"),
        snapshot_episode(1, 1, "2020-01-01"),
        snapshot_episode(1, 2, "2020-01-08"),
        snapshot_episode(2, 1, "2099-01-01"),
        snapshot_episode(2, 2, ""),
    ];
    let hydrated = crate::catalog::facets::handler::series_to_hydration_result(series, "eng");
    let raw = hydrated
        .raw_series
        .as_ref()
        .expect("series hydration keeps raw metadata");
    let captured_at = chrono::Utc::now();

    let snapshot =
        crate::MediaRequestMetadataSnapshot::from_series(raw, &hydrated.episodes, captured_at);

    let shape = snapshot
        .series_shape
        .expect("a series snapshot has a shape");
    assert_eq!(shape.season_count, 2, "specials are not a season");
    assert_eq!(shape.episode_count, 4, "regular episodes only");
    assert_eq!(shape.aired_at_capture, 2);
    assert_eq!(shape.upcoming_air_dates, vec!["2099-01-01".to_string()]);
}

#[test]
fn media_request_snapshot_parse_never_reads_absence_as_an_answer() {
    for stored in ["", "   ", "{}", "not json at all", "[1,2,3]"] {
        let snapshot = crate::MediaRequestMetadataSnapshot::parse(stored);
        assert!(
            snapshot.partial,
            "`{stored}` must read back as partial, not as a title with no facts"
        );
        assert_eq!(snapshot.missing, vec!["all".to_string()]);
        assert!(snapshot.is_missing("content_ratings"));
        assert_eq!(
            snapshot.schema_version,
            crate::MEDIA_REQUEST_SNAPSHOT_SCHEMA_VERSION
        );
    }

    let unavailable = crate::MediaRequestMetadataSnapshot::unavailable("enrichment_failed");
    assert!(unavailable.partial);
    assert_eq!(unavailable.missing, vec!["all".to_string()]);
    assert_eq!(unavailable.source.as_deref(), Some("enrichment_failed"));
    assert_eq!(
        crate::MediaRequestMetadataSnapshot::parse(&unavailable.to_json()),
        unavailable
    );
}

#[test]
fn media_request_snapshot_tolerates_a_document_missing_newer_fields() {
    let stored = r#"{"schema_version":1,"genres":["Drama"],"partial":false}"#;

    let snapshot = crate::MediaRequestMetadataSnapshot::parse(stored);

    assert!(!snapshot.partial);
    assert_eq!(snapshot.genres, vec!["Drama".to_string()]);
    assert!(snapshot.content_ratings.is_empty());
    assert!(snapshot.mdblist.is_none());
}

#[tokio::test]
async fn submit_media_request_persists_a_full_movie_metadata_snapshot() {
    let harness = bootstrap_media_request_app();
    let tvdb_id = 92_010;
    let mut movie = make_movie_metadata(tvdb_id, "Snapshot Movie");
    widen_movie_for_snapshot(&mut movie);
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            movies: HashMap::from([(tvdb_id, movie)]),
            ..Default::default()
        }))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, tvdb_id);
    input.external_ids = vec![external_id("TVDB", tvdb_id)];

    app.submit_media_request(&harness.user, input)
        .await
        .expect("request submission should succeed");

    let requests = harness.media_requests.requests.lock().await;
    let snapshot = crate::MediaRequestMetadataSnapshotExt::metadata_snapshot(&requests[0]);
    assert!(!snapshot.partial, "a successful enrichment is not partial");
    assert!(snapshot.missing.is_empty());
    assert_eq!(
        snapshot.source.as_deref(),
        Some("smg_titles"),
        "the bulk title read is the source that actually answered"
    );
    assert_eq!(snapshot.content_ratings, snapshot_content_ratings());
    assert_eq!(
        snapshot.genres,
        vec!["Drama".to_string(), "Thriller".to_string()]
    );
    assert_eq!(snapshot.mdblist, Some(snapshot_mdblist()));
    assert_eq!(snapshot.awards, vec![snapshot_award()]);
    assert_eq!(snapshot.tmdb_vote_count, Some(4321));
    assert!(snapshot.is_adult);
    assert!(snapshot.captured_at.is_some());
}

/// Asking for one title by its own id is not a listing: neither adult switch
/// gates it, and the request rules decide with the gateway's answer.
#[tokio::test]
async fn an_adult_title_can_be_requested_by_its_id_by_someone_not_shown_them() {
    let harness = bootstrap_media_request_app();
    let tvdb_id = 92_011;
    let mut movie = make_movie_metadata(tvdb_id, "Snapshot Movie");
    movie.is_adult = true;
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            movies: HashMap::from([(tvdb_id, movie)]),
            ..Default::default()
        }))
    });
    assert!(!app.adult_content_allowed().await.unwrap());
    assert_eq!(
        app.adult_titles_for(&harness.user).await.unwrap(),
        crate::AdultTitles::LeaveOut
    );

    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, tvdb_id);
    input.external_ids = vec![external_id("TVDB", tvdb_id)];
    app.submit_media_request(&harness.user, input)
        .await
        .expect("an adult title is requested by its id like any other");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    let snapshot = crate::MediaRequestMetadataSnapshotExt::metadata_snapshot(&requests[0]);
    drop(requests);
    let document = super::request_rules_facts::document_with_snapshot(snapshot);
    assert_eq!(document["facts"]["is_adult"], true);
}

#[tokio::test]
async fn submit_media_request_persists_series_facts_without_a_second_gateway_read() {
    let harness = bootstrap_media_request_app();
    let tvdb_id = 92_020;
    let mut series = make_series_metadata(tvdb_id, "Snapshot Series");
    widen_series_for_snapshot(&mut series);
    let detail_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            series: HashMap::from([(tvdb_id, series)]),
            detail_calls: detail_calls.clone(),
            ..Default::default()
        }))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut input = media_request_input(library_id, tvdb_id);
    input.facet = MediaFacet::Series;
    input.external_ids = vec![external_id("tvdb", tvdb_id)];

    app.submit_media_request(&harness.user, input)
        .await
        .expect("series request submission should succeed");

    assert_eq!(
        detail_calls.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the series snapshot rides on the hydration read, it does not add one"
    );
    let requests = harness.media_requests.requests.lock().await;
    let snapshot = crate::MediaRequestMetadataSnapshotExt::metadata_snapshot(&requests[0]);
    assert!(!snapshot.partial);
    assert_eq!(snapshot.source.as_deref(), Some("smg_series"));
    assert_eq!(snapshot.content_ratings, snapshot_content_ratings());
    assert_eq!(snapshot.network.as_deref(), Some("Test Network"));
    assert_eq!(snapshot.awards, vec![snapshot_award()]);
}

#[tokio::test]
async fn submit_media_request_records_a_partial_snapshot_when_enrichment_fails() {
    let harness = bootstrap_media_request_app();
    let tvdb_id = 92_030;
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            movies: HashMap::from([(tvdb_id, make_movie_metadata(tvdb_id, "Unreachable"))]),
            fail_detail: true,
            ..Default::default()
        }))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, tvdb_id);
    input.external_ids = vec![external_id("TVDB", tvdb_id)];

    app.submit_media_request(&harness.user, input)
        .await
        .expect("a metadata outage must never fail a submission");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1, "the request still exists");
    let snapshot = crate::MediaRequestMetadataSnapshotExt::metadata_snapshot(&requests[0]);
    assert!(snapshot.partial);
    assert_eq!(snapshot.missing, vec!["all".to_string()]);
    assert_eq!(snapshot.source.as_deref(), Some("enrichment_failed"));
    assert!(
        snapshot.content_ratings.is_empty() && snapshot.genres.is_empty(),
        "an unreachable gateway yields no facts, and says so"
    );
}

/// A movie request app whose gateway counts every read that reaches SMG.
fn staging_app(
    tvdb_id: i64,
    fail_detail: bool,
) -> (
    MediaRequestTestHarness,
    AppUseCase,
    Arc<std::sync::atomic::AtomicUsize>,
    SubmitMediaRequestInput,
) {
    let harness = bootstrap_media_request_app();
    let mut movie = make_movie_metadata(tvdb_id, "Staged Movie");
    widen_movie_for_snapshot(&mut movie);
    let detail_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            movies: HashMap::from([(tvdb_id, movie)]),
            fail_detail,
            detail_calls: detail_calls.clone(),
            ..Default::default()
        }))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, tvdb_id);
    input.external_ids = vec![external_id("TVDB", tvdb_id)];
    (harness, app, detail_calls, input)
}

fn smg_reads(detail_calls: &std::sync::atomic::AtomicUsize) -> usize {
    detail_calls.load(std::sync::atomic::Ordering::SeqCst)
}

fn staged_record_count(harness: &MediaRequestTestHarness) -> usize {
    harness
        .media_requests
        .staged_metadata
        .lock()
        .expect("staged metadata lock")
        .len()
}

#[tokio::test]
async fn a_preview_of_an_unstaged_subject_reads_no_smg_and_writes_nothing() {
    let (harness, app, detail_calls, input) = staging_app(92_040, false);

    for _ in 0..3 {
        let preflight = app
            .preview_my_request_decision(&harness.user, input.clone())
            .await
            .expect("a preview of an unstaged subject still answers");
        assert!(
            preflight.metadata_partial,
            "nothing was staged, so the metadata reads as unavailable"
        );
    }

    assert_eq!(smg_reads(&detail_calls), 0, "a preview never reaches SMG");
    assert_eq!(staged_record_count(&harness), 0, "a preview never writes");
    assert!(
        harness.media_requests.requests.lock().await.is_empty(),
        "a preview creates no request"
    );
}

#[tokio::test]
async fn staging_then_previews_and_the_submit_read_smg_once() {
    let (harness, app, detail_calls, input) = staging_app(92_041, false);

    let staged = app
        .stage_my_request_metadata(
            &harness.user,
            &input.library_id,
            MediaFacet::Movie,
            input.external_ids.clone(),
        )
        .await
        .expect("staging should succeed");
    assert!(!staged.metadata_partial);
    assert_eq!(smg_reads(&detail_calls), 1, "staging is the one SMG read");
    assert_eq!(staged_record_count(&harness), 1);

    // The request dialog previews on every edit.
    for _ in 0..3 {
        let preflight = app
            .preview_my_request_decision(&harness.user, input.clone())
            .await
            .expect("preview should succeed");
        assert!(
            !preflight.metadata_partial,
            "the preview reads the staged record"
        );
    }
    // Opening the dialog again on the same subject stages again.
    app.stage_my_request_metadata(
        &harness.user,
        &input.library_id,
        MediaFacet::Movie,
        input.external_ids.clone(),
    )
    .await
    .expect("staging again should succeed");

    let normalized = normalize_media_request_external_ids(input.external_ids.clone())
        .expect("request external ids should normalize");
    let staged_enrichment = app
        .staged_request_metadata(&MediaFacet::Movie, &normalized)
        .await
        .expect("the subject is staged");

    app.submit_media_request(&harness.user, input)
        .await
        .expect("request submission should succeed");

    assert_eq!(
        smg_reads(&detail_calls),
        1,
        "previews, a second staging and the submit all reuse the one read"
    );
    let requests = harness.media_requests.requests.lock().await;
    let snapshot = crate::MediaRequestMetadataSnapshotExt::metadata_snapshot(&requests[0]);
    assert_eq!(
        snapshot, staged_enrichment.snapshot,
        "what the requester was shown is what the request was stored with"
    );
    assert!(!snapshot.partial);
}

#[tokio::test]
async fn a_submit_of_an_unstaged_subject_reads_smg_once_and_stages_it() {
    let (harness, app, detail_calls, input) = staging_app(92_042, false);

    app.submit_media_request(&harness.user, input.clone())
        .await
        .expect("request submission should succeed");

    assert_eq!(smg_reads(&detail_calls), 1);
    assert_eq!(
        staged_record_count(&harness),
        1,
        "the submit staged what it read"
    );
    let requests = harness.media_requests.requests.lock().await;
    let snapshot = crate::MediaRequestMetadataSnapshotExt::metadata_snapshot(&requests[0]);
    assert!(!snapshot.partial, "the request carries the full snapshot");
    drop(requests);

    let preflight = app
        .preview_my_request_decision(&harness.user, input)
        .await
        .expect("preview should succeed");
    assert!(!preflight.metadata_partial);
    assert_eq!(
        smg_reads(&detail_calls),
        1,
        "a later preview of the same subject reads the staged record"
    );
}

#[tokio::test]
async fn a_failed_staging_keeps_the_preview_and_the_submit_agreeing() {
    let (harness, app, detail_calls, input) = staging_app(92_043, true);

    let staged = app
        .stage_my_request_metadata(
            &harness.user,
            &input.library_id,
            MediaFacet::Movie,
            input.external_ids.clone(),
        )
        .await
        .expect("an SMG outage does not fail the staging step");
    assert!(staged.metadata_partial);
    let reads_after_staging = smg_reads(&detail_calls);
    assert!(reads_after_staging >= 1, "staging asked SMG");
    assert_eq!(staged_record_count(&harness), 1, "the outage is staged too");

    let preflight = app
        .preview_my_request_decision(&harness.user, input.clone())
        .await
        .expect("preview should succeed");
    assert!(preflight.metadata_partial);

    app.submit_media_request(&harness.user, input.clone())
        .await
        .expect("a metadata outage must never fail a submission");
    assert_eq!(
        smg_reads(&detail_calls),
        reads_after_staging,
        "the submit reads the staged outage instead of asking SMG again"
    );
    let requests = harness.media_requests.requests.lock().await;
    let snapshot = crate::MediaRequestMetadataSnapshotExt::metadata_snapshot(&requests[0]);
    assert!(snapshot.partial);
    assert_eq!(snapshot.source.as_deref(), Some("enrichment_failed"));
    drop(requests);

    // The requester opening the dialog again is the retry.
    app.stage_my_request_metadata(
        &harness.user,
        &input.library_id,
        MediaFacet::Movie,
        input.external_ids,
    )
    .await
    .expect("staging again should succeed");
    assert!(
        smg_reads(&detail_calls) > reads_after_staging,
        "staging again asks SMG again when the record established nothing"
    );
}

#[tokio::test]
async fn a_stale_staged_record_is_not_reused() {
    let (harness, app, detail_calls, input) = staging_app(92_044, false);
    let normalized = normalize_media_request_external_ids(input.external_ids.clone())
        .expect("request external ids should normalize");
    let key = crate::media_requests::media_request_staging_key(&MediaFacet::Movie, &normalized);

    app.stage_request_metadata(&MediaFacet::Movie, normalized.clone(), false)
        .await;
    assert_eq!(smg_reads(&detail_calls), 1);
    // Age the record to just past its freshness window.
    {
        let mut staged = harness
            .media_requests
            .staged_metadata
            .lock()
            .expect("staged metadata lock");
        let record = staged.get_mut(&key).expect("the record is staged");
        record.staged_at = Utc::now()
            - crate::media_requests::STAGED_REQUEST_METADATA_FRESH_FOR
            - chrono::Duration::minutes(1);
    }

    assert!(
        app.staged_request_metadata(&MediaFacet::Movie, &normalized)
            .await
            .is_none(),
        "a stale record does not answer a preview"
    );
    assert_eq!(
        smg_reads(&detail_calls),
        1,
        "and the preview read asks nobody"
    );

    app.submit_media_request(&harness.user, input)
        .await
        .expect("request submission should succeed");
    assert_eq!(
        smg_reads(&detail_calls),
        2,
        "the submit refreshes the stale record with one read"
    );
    assert!(
        app.staged_request_metadata(&MediaFacet::Movie, &normalized)
            .await
            .is_some(),
        "and the refreshed record answers again"
    );
}

#[tokio::test]
async fn a_staged_outage_stops_answering_within_minutes() {
    let (harness, app, detail_calls, input) = staging_app(92_047, true);
    let normalized = normalize_media_request_external_ids(input.external_ids.clone())
        .expect("request external ids should normalize");
    let key = crate::media_requests::media_request_staging_key(&MediaFacet::Movie, &normalized);

    let staged = app
        .stage_request_metadata(&MediaFacet::Movie, normalized.clone(), false)
        .await;
    assert!(staged.snapshot.partial);
    let reads_after_staging = smg_reads(&detail_calls);
    assert!(
        app.staged_request_metadata(&MediaFacet::Movie, &normalized)
            .await
            .is_some(),
        "the outage answers while it is recent, so a preview and its submit agree"
    );

    // Age the outage past its short window, well inside the 24 hours a
    // record that established something answers for.
    {
        let mut records = harness
            .media_requests
            .staged_metadata
            .lock()
            .expect("staged metadata lock");
        let record = records.get_mut(&key).expect("the outage is staged");
        record.staged_at = Utc::now()
            - crate::media_requests::STAGED_REQUEST_METADATA_UNAVAILABLE_FRESH_FOR
            - chrono::Duration::minutes(1);
    }
    assert!(
        app.staged_request_metadata(&MediaFacet::Movie, &normalized)
            .await
            .is_none(),
        "an old outage no longer answers"
    );

    app.submit_media_request(&harness.user, input)
        .await
        .expect("a metadata outage must never fail a submission");
    assert!(
        smg_reads(&detail_calls) > reads_after_staging,
        "a later submit asks SMG again instead of reusing the old outage"
    );
}

/// The batch staging app, its SMG detail read count and the resolves it saw.
type BatchStagingApp = (
    MediaRequestTestHarness,
    AppUseCase,
    Arc<std::sync::atomic::AtomicUsize>,
    Arc<std::sync::Mutex<Vec<(String, bool)>>>,
);

/// A request app over three movies and three series, one of the series known
/// to SMG only by a TMDB id until it is resolved.
fn batch_staging_app(fail_detail: bool) -> BatchStagingApp {
    let harness = bootstrap_media_request_app();
    let mut movies = HashMap::new();
    for tvdb_id in [93_001, 93_002, 93_003] {
        let mut movie = make_movie_metadata(tvdb_id, &format!("Batch Movie {tvdb_id}"));
        widen_movie_for_snapshot(&mut movie);
        movies.insert(tvdb_id, movie);
    }
    let mut series = HashMap::new();
    for tvdb_id in [94_001, 94_002, 94_003] {
        let mut item = make_series_metadata(tvdb_id, &format!("Batch Series {tvdb_id}"));
        item.smg_id = Some(tvdb_id + 1_000_000);
        item.tmdb_id = Some(tvdb_id + 2_000_000);
        series.insert(tvdb_id, item);
    }
    let detail_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let resolve_calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let app = harness.app.with_test_overrides(|builder| {
        builder.with_metadata_gateway(Arc::new(MediaRequestMetadataGateway {
            movies,
            series,
            fail_detail,
            detail_calls: detail_calls.clone(),
            resolve_calls: resolve_calls.clone(),
        }))
    });
    (harness, app, detail_calls, resolve_calls)
}

/// Movies and series a list would request together: known ones, one of each
/// that SMG does not have, a series named only by a TMDB id, and a subject
/// that names nothing SMG can look up.
fn batch_staging_subjects() -> Vec<(MediaFacet, Vec<ExternalId>)> {
    vec![
        (MediaFacet::Movie, vec![external_id("tvdb", 93_001)]),
        (MediaFacet::Series, vec![external_id("tvdb", 94_001)]),
        (MediaFacet::Movie, vec![external_id("tvdb", 93_002)]),
        (MediaFacet::Anime, vec![external_id("tvdb", 94_002)]),
        (MediaFacet::Movie, vec![external_id("tvdb", 93_999)]),
        (MediaFacet::Series, vec![external_id("tvdb", 94_999)]),
        (MediaFacet::Series, vec![external_id("tmdb", 2_094_003)]),
        (MediaFacet::Movie, vec![external_id("tvdb", 93_003)]),
        // A source that names no title.
        (MediaFacet::Series, vec![external_id("unlisted", 7)]),
        // Named twice: staged once.
        (MediaFacet::Movie, vec![external_id("tvdb", 93_001)]),
    ]
}

/// A staged payload without the instants it was captured at, which differ
/// between two runs of the same read.
fn staged_payload_without_instants(payload_json: &str) -> serde_json::Value {
    fn strip(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(map) => {
                map.remove("captured_at");
                map.values_mut().for_each(strip);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut value: serde_json::Value =
        serde_json::from_str(payload_json).expect("a staged payload is JSON");
    strip(&mut value);
    value
}

#[tokio::test]
async fn a_staging_batch_reads_smg_once_per_kind_and_stages_what_single_staging_would() {
    let (batch_harness, batch_app, batch_reads, batch_resolves) = batch_staging_app(false);
    batch_app
        .stage_request_metadata_batch(batch_staging_subjects())
        .await;
    assert_eq!(
        smg_reads(&batch_reads),
        2,
        "one movie read and one series read for the whole batch"
    );
    assert_eq!(
        batch_resolves.lock().expect("resolve calls lock").len(),
        1,
        "the one series named only by a provider id is resolved in one call"
    );

    // The same subjects staged one at a time, as each submit used to.
    let (single_harness, single_app, single_reads, _) = batch_staging_app(false);
    for (facet, external_ids) in batch_staging_subjects() {
        single_app
            .stage_request_metadata(&facet, external_ids, false)
            .await;
    }
    assert!(smg_reads(&single_reads) > smg_reads(&batch_reads));

    let payloads = |harness: &MediaRequestTestHarness| {
        harness
            .media_requests
            .staged_metadata
            .lock()
            .expect("staged metadata lock")
            .iter()
            .map(|(key, record)| {
                (
                    key.clone(),
                    staged_payload_without_instants(&record.payload_json),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let batch_payloads = payloads(&batch_harness);
    let mut single_payloads = payloads(&single_harness);
    // The batch leaves a subject that names nothing to its submit, which
    // settles it without SMG; single staging stores that answer.
    let unidentifiable = crate::media_requests::media_request_staging_key(
        &MediaFacet::Series,
        &[external_id("unlisted", 7)],
    );
    assert!(single_payloads.remove(&unidentifiable).is_some());
    assert_eq!(batch_payloads.len(), 8);
    assert_eq!(batch_payloads, single_payloads);

    // Every staged subject now answers without SMG, as a submit would read it.
    let reads_after_batch = smg_reads(&batch_reads);
    for (facet, external_ids) in batch_staging_subjects() {
        batch_app
            .stage_request_metadata(&facet, external_ids, false)
            .await;
    }
    batch_app
        .stage_request_metadata_batch(batch_staging_subjects())
        .await;
    assert_eq!(smg_reads(&batch_reads), reads_after_batch);
}

#[tokio::test]
async fn a_staging_batch_that_cannot_reach_smg_stages_nothing() {
    let (harness, app, reads, _) = batch_staging_app(true);
    app.stage_request_metadata_batch(batch_staging_subjects())
        .await;
    assert_eq!(smg_reads(&reads), 2);
    assert_eq!(
        staged_record_count(&harness),
        0,
        "an outage of the batched read is not recorded against every subject; each submit asks for its own"
    );
}

#[tokio::test]
async fn staging_requires_request_permission_before_smg_is_asked() {
    let (harness, app, detail_calls, input) = staging_app(92_045, false);
    let stranger = library_permission_user("stranger", &input.library_id, &[]);

    let error = app
        .stage_my_request_metadata(
            &stranger,
            &input.library_id,
            MediaFacet::Movie,
            input.external_ids,
        )
        .await
        .expect_err("a caller without request permission is refused");
    assert_matches!(error, AppError::UnauthorizedReason { .. }, "{error:?}");
    assert_eq!(smg_reads(&detail_calls), 0);
    assert_eq!(staged_record_count(&harness), 0);
}

#[tokio::test]
async fn housekeeping_removes_only_staged_records_past_retention() {
    let (harness, app, _detail_calls, _input) = staging_app(92_046, false);
    let now = Utc::now();
    {
        let mut staged = harness
            .media_requests
            .staged_metadata
            .lock()
            .expect("staged metadata lock");
        for (key, age) in [
            ("movie|tvdb=1", chrono::Duration::days(8)),
            ("movie|tvdb=2", chrono::Duration::days(30)),
            ("movie|tvdb=3", chrono::Duration::days(6)),
            ("movie|tvdb=4", chrono::Duration::hours(1)),
        ] {
            staged.insert(
                key.to_string(),
                crate::StagedMediaRequestMetadata {
                    staging_key: key.to_string(),
                    payload_json: "{}".to_string(),
                    staged_at: now - age,
                },
            );
        }
    }

    assert_eq!(app.purge_stale_staged_request_metadata(now).await, 2);

    let staged = harness
        .media_requests
        .staged_metadata
        .lock()
        .expect("staged metadata lock");
    let mut kept: Vec<&str> = staged.keys().map(String::as_str).collect();
    kept.sort_unstable();
    assert_eq!(kept, vec!["movie|tvdb=3", "movie|tvdb=4"]);
}

#[test]
fn staging_key_ignores_external_id_order_and_case() {
    let a = crate::media_requests::media_request_staging_key(
        &MediaFacet::Movie,
        &[external_id("TVDB", 42), external_id("imdb", "tt0000042")],
    );
    let b = crate::media_requests::media_request_staging_key(
        &MediaFacet::Movie,
        &[external_id("imdb", "tt0000042"), external_id("tvdb", 42)],
    );
    assert_eq!(a, b);
    assert_ne!(
        a,
        crate::media_requests::media_request_staging_key(
            &MediaFacet::Series,
            &[external_id("tvdb", 42), external_id("imdb", "tt0000042")],
        ),
        "the same identifiers under a different facet are a different subject"
    );
}

#[tokio::test]
async fn a_held_list_request_waits_for_review_despite_auto_approve() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let owner = library_permission_user(
        "list-owner",
        &library_id,
        &[scryer_domain::LibraryPermission::AutoApproveRequests],
    );
    let mut input = media_request_input(library_id, 9031);
    input.origin = scryer_domain::MediaRequestOrigin::PublicList {
        subscription_id: "public-list-one".to_string(),
    };
    input.admission = crate::MediaRequestAdmission::HoldForReview;

    harness
        .app
        .submit_media_request(&owner, input)
        .await
        .expect("held request should be admitted");

    assert!(harness.titles.store.lock().await.is_empty());
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].status, MediaRequestStatus::Pending);
    assert_eq!(
        requests[0].origin,
        scryer_domain::MediaRequestOrigin::PublicList {
            subscription_id: "public-list-one".to_string()
        }
    );
}

#[tokio::test]
async fn a_title_manager_sees_and_cancels_their_own_held_request() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let owner = library_permission_user(
        "managing-list-owner",
        &library_id,
        &[scryer_domain::LibraryPermission::ManageTitles],
    );
    let other_manager = library_permission_user(
        "another-manager",
        &library_id,
        &[scryer_domain::LibraryPermission::ManageTitles],
    );
    let mut input = media_request_input(library_id, 9035);
    input.origin = scryer_domain::MediaRequestOrigin::PublicList {
        subscription_id: "public-list-one".to_string(),
    };
    input.admission = crate::MediaRequestAdmission::HoldForReview;
    let outcome = harness
        .app
        .submit_media_request(&owner, input)
        .await
        .expect("held request should be admitted");

    let mine = harness
        .app
        .list_my_media_requests(
            &owner,
            ListMediaRequestsInput {
                facet: Some(MediaFacet::Movie),
                library_ids: None,
                status: None,
                requester_user_id: None,
                ..Default::default()
            },
        )
        .await
        .expect("owner should list their requests");
    assert_eq!(
        mine.iter().map(|request| &request.id).collect::<Vec<_>>(),
        vec![&outcome.request_id]
    );

    let refused = harness
        .app
        .cancel_my_media_request(&other_manager, &outcome.request_id)
        .await
        .expect_err("a manager who did not file the request cannot withdraw it");
    assert_matches!(
        refused,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
    );

    let canceled = harness
        .app
        .cancel_my_media_request(&owner, &outcome.request_id)
        .await
        .expect("owner should cancel their held request");
    assert_eq!(canceled, 1);
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests[0].status, MediaRequestStatus::Canceled);
}

#[tokio::test]
async fn dismissing_a_public_list_request_excludes_the_title_from_that_list() {
    use crate::lists::test_support::{membership, subscription};

    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    *harness.lists.subscriptions.lock().unwrap() = vec![subscription("public-list-one")];
    let mut input = media_request_input(library_id, 9032);
    input.origin = scryer_domain::MediaRequestOrigin::PublicList {
        subscription_id: "public-list-one".to_string(),
    };
    input.admission = crate::MediaRequestAdmission::HoldForReview;
    let outcome = harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("held request should be admitted");
    let mut row = membership(
        "public-list-one",
        "item-one",
        scryer_domain::ListMembershipState::Held,
    );
    row.request_id = Some(outcome.request_id.clone());
    harness.lists.insert_rows(vec![row]);

    harness
        .app
        .dismiss_media_request(&harness.manager, &outcome.request_id)
        .await
        .expect("dismiss should succeed");

    let exclusions = harness.lists.exclusions.lock().unwrap().clone();
    assert_eq!(exclusions.len(), 1);
    assert_eq!(
        exclusions[0].scope,
        scryer_domain::ListExclusionScope::List {
            subscription_id: "public-list-one".to_string()
        }
    );
    assert_eq!(exclusions[0].display_title, "Glass Harbor");
    assert_eq!(
        harness.lists.row("public-list-one", "item-one").state,
        scryer_domain::ListMembershipState::Excluded
    );
}

#[tokio::test]
async fn dismissing_a_manual_request_creates_no_exclusion() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let outcome = harness
        .app
        .submit_media_request(&harness.user, media_request_input(library_id, 9033))
        .await
        .expect("request should be admitted");

    harness
        .app
        .dismiss_media_request(&harness.manager, &outcome.request_id)
        .await
        .expect("dismiss should succeed");

    assert!(harness.lists.exclusions.lock().unwrap().is_empty());
}

fn request_audio_codes(codes: &[&str]) -> Vec<String> {
    crate::normalize_required_audio_requirements(codes.iter().map(|code| code.to_string()))
}

#[tokio::test]
async fn a_request_stores_its_audio_languages_and_approval_lands_them_on_the_title() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9301);
    input.requested_required_audio_languages = Some(vec!["en".to_string()]);
    input.requested_preferred_audio_languages =
        Some(vec!["original".to_string(), "fr".to_string()]);
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("request");
    let request = harness.media_requests.requests.lock().await[0].clone();
    assert_eq!(
        request.requested_required_audio_languages,
        Some(request_audio_codes(&["en"]))
    );
    assert_eq!(
        request.requested_preferred_audio_languages,
        Some(request_audio_codes(&["original", "fr"]))
    );

    let approved = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request.id,
            "1080p",
            None,
            None,
            None,
            None,
        )
        .await
        .expect("approved");
    assert_eq!(
        harness
            .app
            .load_title_required_audio_override(&approved.title_id)
            .await
            .unwrap(),
        Some(request_audio_codes(&["en"]))
    );
    assert_eq!(
        harness
            .app
            .load_title_preferred_audio_override(&approved.title_id)
            .await
            .unwrap(),
        Some(request_audio_codes(&["original", "fr"]))
    );
}

#[tokio::test]
async fn a_failed_audio_override_write_does_not_strand_the_approval() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9305);
    input.requested_required_audio_languages = Some(vec!["en".to_string()]);
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("request");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();
    *harness.settings.write_error_key.lock().await =
        Some(crate::TITLE_REQUIRED_AUDIO_OVERRIDE_KEY.to_string());
    let events_before = harness.domain_events.events.lock().await.len();

    let approved = harness
        .app
        .approve_media_request(
            &harness.manager,
            &request_id,
            "1080p",
            None,
            None,
            Some(Some(30)),
            None,
        )
        .await
        .expect("the approval completes although the override write failed");

    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests[0].status, MediaRequestStatus::Approved);
    assert_eq!(
        requests[0].created_title_id.as_deref(),
        Some(approved.title_id.as_str())
    );
    drop(requests);
    let events = harness.domain_events.events.lock().await;
    let published = &events[events_before..];
    assert!(
        published
            .iter()
            .any(|event| matches!(event.payload, DomainEventPayload::TitleAdded(_))),
        "{published:?}"
    );
    assert!(
        published
            .iter()
            .any(|event| matches!(event.payload, DomainEventPayload::MediaRequestApproved(_))),
        "{published:?}"
    );
    drop(events);
    assert!(approved.claim_error.is_none(), "{:?}", approved.claim_error);
    assert_eq!(harness.lifecycle_claims.all().await.len(), 1);
    // The title simply inherits.
    assert_eq!(
        harness
            .app
            .load_title_required_audio_override(&approved.title_id)
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn an_approver_can_replace_or_drop_the_requested_audio_languages() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9302);
    input.requested_required_audio_languages = Some(vec!["en".to_string()]);
    input.requested_preferred_audio_languages = Some(vec!["fr".to_string()]);
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("request");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();

    let approved = harness
        .app
        .approve_media_request_with_audio_languages(
            &harness.manager,
            &request_id,
            "1080p",
            None,
            None,
            None,
            None,
            crate::ApprovedAudioLanguages {
                required: Some(None),
                preferred: Some(Some(vec!["de".to_string()])),
            },
            None,
        )
        .await
        .expect("approved");
    assert_eq!(
        harness
            .app
            .load_title_required_audio_override(&approved.title_id)
            .await
            .unwrap(),
        None,
        "the approver sent the required languages back to inheriting"
    );
    assert_eq!(
        harness
            .app
            .load_title_preferred_audio_override(&approved.title_id)
            .await
            .unwrap(),
        Some(request_audio_codes(&["de"]))
    );
}

#[tokio::test]
async fn a_request_with_an_unknown_audio_language_is_refused() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9303);
    input.requested_preferred_audio_languages = Some(vec!["zzzzzz".to_string()]);
    let error = harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect_err("refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::AudioLanguageUnknown),
        "{error:?}"
    );
    assert!(harness.media_requests.requests.lock().await.is_empty());
}

#[tokio::test]
async fn updating_a_request_keeps_or_replaces_its_audio_languages() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9304);
    input.requested_required_audio_languages = Some(vec!["en".to_string()]);
    input.requested_preferred_audio_languages = Some(vec!["fr".to_string()]);
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("request");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();
    let updated = harness
        .app
        .update_my_media_request(
            &harness.user,
            UpdateMediaRequestInput {
                request_id,
                requested_quality_profile_id: "1080p".to_string(),
                requested_monitor_type: None,
                requested_monitor_selection: None,
                requested_lease_days: None,
                requested_required_audio_languages: None,
                requested_preferred_audio_languages: Some(Some(vec!["de".to_string()])),
            },
        )
        .await
        .expect("updated");
    assert_eq!(
        updated.requested_required_audio_languages,
        Some(request_audio_codes(&["en"])),
        "an omitted field keeps the stored value"
    );
    assert_eq!(
        updated.requested_preferred_audio_languages,
        Some(request_audio_codes(&["de"]))
    );
}

#[tokio::test]
async fn an_approver_audio_override_is_validated_before_the_title_is_created() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut input = media_request_input(library_id, 9306);
    input.requested_required_audio_languages = Some(vec!["en".to_string()]);
    harness
        .app
        .submit_media_request(&harness.user, input)
        .await
        .expect("request");
    let request_id = harness.media_requests.requests.lock().await[0].id.clone();

    let error = harness
        .app
        .approve_media_request_with_audio_languages(
            &harness.manager,
            &request_id,
            "1080p",
            None,
            None,
            None,
            None,
            crate::ApprovedAudioLanguages {
                required: Some(Some(vec!["zzzzzz".to_string()])),
                preferred: None,
            },
            None,
        )
        .await
        .expect_err("refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::AudioLanguageUnknown),
        "{error:?}"
    );
    let requests = harness.media_requests.requests.lock().await;
    assert_eq!(requests[0].status, MediaRequestStatus::Pending);
    assert_eq!(requests[0].created_title_id, None);
    drop(requests);
    assert!(
        harness.titles.store.lock().await.is_empty(),
        "a refused override creates no title"
    );
}

#[test]
fn only_a_title_without_episodes_refuses_the_advanced_monitor_type() {
    use crate::media_requests::normalize_requested_monitor_type;

    let accepted = [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
        .map(|facet| normalize_requested_monitor_type(&facet, Some("Advanced".to_string())).ok());
    assert_eq!(
        accepted,
        [
            None,
            Some(Some("advanced".to_string())),
            Some(Some("advanced".to_string()))
        ]
    );
}

/// An approved request for a movie asked for its one file. For a title with
/// episodes it says nothing until the affected episodes are known.
#[tokio::test]
async fn a_reporter_s_request_covers_a_movie_and_needs_episodes_for_the_rest() {
    use scryer_rules::request::Observation;

    for (facet, covered) in [
        (MediaFacet::Movie, true),
        (MediaFacet::Series, false),
        (MediaFacet::Anime, false),
    ] {
        let harness = bootstrap_media_request_app();
        let mut title = make_due_hydration_title("title-reported", facet.clone(), 9070);
        title.library_id = scryer_domain::default_library_id_for_facet(&facet);
        let mut input = media_request_input(title.library_id.clone(), 9070);
        input.facet = facet.clone();
        harness
            .app
            .submit_media_request(&harness.user, input)
            .await
            .expect("submit request");
        {
            let mut requests = harness.media_requests.requests.lock().await;
            requests[0].status = MediaRequestStatus::Approved;
            requests[0].created_title_id = Some(title.id.clone());
        }

        let answer = crate::media_issues::reporter_requested_affected_media(
            &harness.app,
            &harness.user,
            &title,
            &[],
            &[],
        )
        .await;
        match answer {
            Observation::Known { value, .. } => assert!(value && covered, "{facet:?}"),
            Observation::Unknown { reason } => {
                assert!(!covered, "{facet:?}");
                assert_eq!(reason, "affected_media_scope_missing", "{facet:?}");
            }
            other => panic!("{facet:?}: {other:?}"),
        }
    }
}
