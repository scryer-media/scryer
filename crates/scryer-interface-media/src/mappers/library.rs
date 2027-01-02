use super::runtime::monitor_type_value_from_normalized;
use super::*;

fn import_facet_from_payload(payload: &Value) -> Option<MediaFacetValue> {
    let parameters = payload.get("parameters")?.as_array()?;
    for parameter in parameters {
        let (key, value) = match parameter {
            Value::Array(values) => (
                values.first().and_then(Value::as_str),
                values.get(1).and_then(Value::as_str),
            ),
            Value::Object(_) => (
                parameter.get("key").and_then(Value::as_str),
                parameter.get("value").and_then(Value::as_str),
            ),
            _ => (None, None),
        };
        let Some(key) = key else {
            continue;
        };
        if key != "*scryer_facet" {
            continue;
        }
        let Some(value) = value else {
            continue;
        };
        return MediaFacetValue::parse(value);
    }
    None
}

fn path_basename(path: &str) -> Option<String> {
    let path = stored_path_to_path_buf(path.trim());
    let display = path.to_string_lossy();
    let trimmed = display.trim().trim_end_matches(std::path::MAIN_SEPARATOR);
    if trimmed.is_empty() {
        return None;
    }
    path.file_name()
        .and_then(|value| value.to_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn looks_like_weaver_job_id(title: &str, source_ref: &str) -> bool {
    let trimmed = title.trim();
    !trimmed.is_empty()
        && (trimmed == source_ref
            || (trimmed.len() >= 4 && trimmed.chars().all(|ch| ch.is_ascii_digit())))
}

fn import_source_title_from_payload(
    payload: &Value,
    source_system: &str,
    source_ref: &str,
    source_path: Option<&str>,
) -> Option<String> {
    let payload_title = payload
        .get("source_title")
        .and_then(Value::as_str)
        .or_else(|| payload.get("name").and_then(Value::as_str))
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(ToString::to_string);

    let fallback_path_title = source_path.and_then(path_basename).or_else(|| {
        payload
            .get("dest_dir")
            .and_then(Value::as_str)
            .and_then(path_basename)
    });

    if source_system.eq_ignore_ascii_case("weaver")
        && payload_title
            .as_deref()
            .is_some_and(|title| looks_like_weaver_job_id(title, source_ref))
    {
        return fallback_path_title.or(payload_title);
    }

    payload_title.or(fallback_path_title)
}

pub fn from_title(app: &AppUseCase, title: Title) -> TitlePayload {
    from_title_projected(app, title, scryer_application::TitleRowProjection::ALL)
}

pub fn from_title_projected(
    app: &AppUseCase,
    title: Title,
    projection: scryer_application::TitleRowProjection,
) -> TitlePayload {
    // The deprecated `tags` field is the labels followed by the settings and
    // anime facts in their legacy entry form, in a fixed order.
    let legacy_tags = title.legacy_tag_bag();
    let options = &title.options;
    let quality_profile_id = options.quality_profile_id.clone();
    let monitor_type = options.monitor_type.and_then(MonitorTypeValue::from_domain);
    let has_episodes = scryer_application::facet_definition(&title.facet).has_episodes;
    let use_season_folders = if has_episodes {
        options.use_season_folders
    } else {
        None
    };
    let monitor_specials = options.monitor_specials;
    let inter_season_movies = options.inter_season_movies;
    let filler_policy = options.filler_policy.map(FillerPolicyValue::from_domain);
    let recap_policy = options.recap_policy.map(RecapPolicyValue::from_domain);
    let release_numbering = options
        .release_numbering
        .map(ReleaseNumberingValue::from_domain);
    let search_languages = options.search_languages.clone();
    let search_aliases = options.search_aliases.clone();
    let (library_numbering, community_layout_available, library_layout_applied) = if !has_episodes {
        (None, false, false)
    } else {
        (
            options
                .library_numbering
                .map(LibraryNumberingValue::from_domain),
            options.community_layout_available,
            options.effective_library_numbering() == scryer_domain::LibraryNumbering::Community
                && options.library_layout_applied,
        )
    };
    let anime_facts = title.anime_facts.clone();
    let poster_upstream = title.poster_source_url.as_deref().or(title
        .poster_url
        .as_deref()
        .filter(|url| url.starts_with("http")));
    let background_upstream = title.background_source_url.as_deref().or(title
        .background_url
        .as_deref()
        .filter(|url| url.starts_with("http")));
    let poster_url = projection
        .poster
        .then(|| {
            app.media_image_url(
                poster_upstream,
                Some(ImageProxyOwnerType::Title),
                Some(&title.id),
                ImageProxyKind::Poster,
                "w250",
            )
        })
        .flatten();
    let background_url = projection
        .background
        .then(|| {
            app.media_image_url(
                background_upstream,
                Some(ImageProxyOwnerType::Title),
                Some(&title.id),
                ImageProxyKind::Fanart,
                "w1280",
            )
        })
        .flatten();

    TitlePayload {
        id: title.id.into(),
        library_id: title.library_id.into(),
        name: title.name,
        facet: MediaFacetValue::from_domain(title.facet),
        monitored: title.monitored,
        tags: legacy_tags,
        labels: title.tags,
        search_languages,
        search_aliases,
        mal_score: anime_facts.mal_score,
        anime_media_type: anime_facts.media_type.map(AnimeMediaTypeValue::from_domain),
        anime_status: anime_facts.status.map(AnimeStatusValue::from_domain),
        external_ids: title
            .external_ids
            .into_iter()
            .map(|id| ExternalIdPayload {
                source: id.source,
                kind: id.kind,
                value: id.value,
            })
            .collect(),
        created_at: title.created_at,
        year: title.year,
        overview: title.overview,
        poster_url: poster_url.clone(),
        poster_source_url: poster_url,
        background_url: background_url.clone(),
        background_source_url: background_url,
        sort_title: title.sort_title,
        slug: title.slug,
        imdb_id: title.imdb_id,
        runtime_minutes: title.runtime_minutes,
        popularity: title.popularity,
        canonical_tags: title
            .canonical_tags
            .into_iter()
            .map(|tag| CanonicalMediaTagPayload {
                key: tag.key,
                category: tag.category,
                name: tag.name,
                confidence: tag.confidence,
                sources: tag.sources,
                source_tag_keys: tag.source_tag_keys,
                is_adult: tag.is_adult,
                is_spoiler: tag.is_spoiler,
            })
            .collect(),
        content_status: title.content_status,
        language: title.language,
        first_aired: parse_date(title.first_aired),
        network: title.network,
        studio: title.studio,
        country: title.country,
        aliases: title.aliases,
        tagged_aliases: title
            .tagged_aliases
            .into_iter()
            .map(|alias| TitleAliasPayload {
                name: alias.name,
                language: alias.language,
                country: alias.country,
            })
            .collect(),
        metadata_language: title.metadata_language,
        metadata_fetched_at: title.metadata_fetched_at,
        min_availability: title.min_availability,
        quality_profile_id: quality_profile_id.map(Into::into),
        root_folder_id: title.root_folder_id.into(),
        monitor_type,
        use_season_folders,
        monitor_specials,
        inter_season_movies,
        filler_policy,
        recap_policy,
        release_numbering,
        library_numbering,
        community_layout_available,
        library_layout_applied,
    }
}

pub fn from_title_rating_summary(ratings: TitleRatingSummary) -> TitleRatingPayload {
    TitleRatingPayload {
        rating: ratings.rating,
        rating_sources: ratings.rating_sources,
        external_ratings: ratings
            .external_ratings
            .into_iter()
            .map(|rating| TitleExternalRatingPayload {
                source: rating.source,
                value: rating.value,
                score: rating.score,
                normalized: rating.normalized,
                votes: rating.votes,
                url: rating.url,
            })
            .collect(),
    }
}

/// Map one cached credit onto its GraphQL payload.
///
/// The provider's portrait URL is never handed to clients directly: it goes
/// through the same opaque `/images/media/{token}/{variant}` route posters use,
/// registered against the owning title. `w185` is the only sized portrait the
/// proxy serves (`original` is the other), so it is the card default; clients
/// re-variant with `selectMediaImageVariantUrl`. A credit with no upstream image
/// resolves to null rather than a token that could only 404.
pub fn from_title_credit(
    app: &AppUseCase,
    title_id: &str,
    credit: TitleCredit,
) -> TitleCreditPayload {
    from_credit(app, ImageProxyOwnerType::Title, Some(title_id), credit)
}

pub fn from_movie_entity_credit(
    app: &AppUseCase,
    movie_entity_id: &str,
    credit: TitleCredit,
) -> TitleCreditPayload {
    from_credit(
        app,
        ImageProxyOwnerType::Movie,
        Some(movie_entity_id),
        credit,
    )
}

/// Map the credits of a title read straight from the metadata gateway, one
/// that need not be in the library. Portraits are registered against the
/// metadata owner the title's poster uses.
pub fn from_metadata_credits(
    app: &AppUseCase,
    owner_type: ImageProxyOwnerType,
    owner_id: Option<&str>,
    credits: Vec<TitleCredit>,
) -> Vec<TitleCreditPayload> {
    credits
        .into_iter()
        .map(|credit| from_credit(app, owner_type, owner_id, credit))
        .collect()
}

/// Map where a title can be watched, in the gateway's order.
pub fn from_title_watch_providers(
    providers: Vec<scryer_domain::TitleWatchProvider>,
) -> Vec<TitleWatchProviderPayload> {
    use scryer_domain::TitleWatchAccess;
    providers
        .into_iter()
        .map(|provider| TitleWatchProviderPayload {
            provider_id: provider.provider_id,
            name: provider.name,
            access: match provider.access {
                TitleWatchAccess::Stream => TitleWatchAccessValue::Stream,
                TitleWatchAccess::Rent => TitleWatchAccessValue::Rent,
                TitleWatchAccess::Buy => TitleWatchAccessValue::Buy,
            },
        })
        .collect()
}

/// Map a title's trailers, in the gateway's order.
pub fn from_title_trailers(trailers: Vec<scryer_domain::TitleTrailer>) -> Vec<TitleTrailerPayload> {
    use scryer_domain::{TitleTrailerKind, TitleTrailerSite};
    trailers
        .into_iter()
        .map(|trailer| TitleTrailerPayload {
            site: match trailer.site {
                TitleTrailerSite::Youtube => TitleTrailerSiteValue::Youtube,
                TitleTrailerSite::Vimeo => TitleTrailerSiteValue::Vimeo,
                TitleTrailerSite::Dailymotion => TitleTrailerSiteValue::Dailymotion,
                TitleTrailerSite::Other => TitleTrailerSiteValue::Other,
            },
            key: trailer.key,
            url: trailer.url,
            language: trailer.language,
            name: trailer.name,
            kind: trailer.kind.map(|kind| match kind {
                TitleTrailerKind::Trailer => TitleTrailerKindValue::Trailer,
                TitleTrailerKind::Teaser => TitleTrailerKindValue::Teaser,
            }),
            official: trailer.official,
        })
        .collect()
}

fn from_credit(
    app: &AppUseCase,
    owner_type: ImageProxyOwnerType,
    owner_id: Option<&str>,
    credit: TitleCredit,
) -> TitleCreditPayload {
    let person_image_url = Some(credit.person_image_url.trim())
        .filter(|url| !url.is_empty())
        .and_then(|url| {
            app.media_image_url(
                Some(url),
                Some(owner_type),
                owner_id,
                ImageProxyKind::Person,
                "w185",
            )
        });
    TitleCreditPayload {
        kind: credit.kind,
        person_name: credit.person_name,
        person_original_name: credit.person_original_name,
        person_image_url,
        character: credit.character_name,
        language: credit.language,
        billing_order: credit.billing_order,
        episode_count: credit.episode_count,
    }
}

/// Project one media request.
///
/// `policy` carries the decision trace and the lease claim, which live in other
/// tables and are therefore read by the caller in one batch rather than one
/// query per row (see `AppUseCase::media_request_policy_facts`). Passing `None`
/// projects the request with no lease and no decision — exactly what a request
/// that was never evaluated looks like — so a call site that has no use for the
/// policy detail pays nothing for it.
pub fn from_media_request(
    app: &AppUseCase,
    request: MediaRequest,
    policy: Option<&scryer_application::request_rules::MediaRequestPolicyFacts>,
) -> MediaRequestPayload {
    let owner_id = request.id.to_string();
    let poster_url = app.media_image_url(
        request.poster_url.as_deref(),
        Some(ImageProxyOwnerType::MediaRequest),
        Some(&owner_id),
        ImageProxyKind::Poster,
        "w250",
    );
    // Unlike the poster, no placeholder: requests submitted before background
    // art was captured must fall back to the poster on the card.
    let background_url = request
        .background_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .and_then(|url| {
            app.media_image_url(
                Some(url),
                Some(ImageProxyOwnerType::MediaRequest),
                Some(&owner_id),
                ImageProxyKind::Fanart,
                "w1280",
            )
        });
    let policy_projection = super::request_rules::project_media_request_policy(&request, policy);
    let metadata = super::request_rules::from_media_request_metadata(
        &scryer_application::MediaRequestMetadataSnapshotExt::metadata_snapshot(&request),
    );
    let origin = super::lists::from_media_request_origin(
        &request.origin,
        policy.and_then(|facts| facts.public_list_name.clone()),
    );
    let requested_lease_days = request.requested_lease_days;
    let approved_lease_days = request.approved_lease_days;
    let policy_tags = request.policy_tags.clone();
    let rating_summary = request.rating_summary;
    MediaRequestPayload {
        id: request.id.into(),
        library_id: request.library_id.into(),
        facet: MediaFacetValue::from_domain(request.facet),
        status: MediaRequestStatusValue::from_domain(request.status),
        identity_fingerprint: request.identity_fingerprint,
        title: request.title,
        sort_title: request.sort_title,
        slug: request.slug,
        poster_url,
        background_url,
        year: request.year,
        overview: request.overview,
        runtime_minutes: request.runtime_minutes,
        language: request.language,
        content_status: request.content_status,
        rating: rating_summary.rating,
        rating_sources: rating_summary.rating_sources,
        external_ratings: rating_summary
            .external_ratings
            .into_iter()
            .map(|rating| MediaRequestExternalRatingPayload {
                source: rating.source,
                value: rating.value,
                score: rating.score,
                normalized: rating.normalized,
                votes: rating.votes,
                url: rating.url,
            })
            .collect(),
        requested_quality_profile_id: request.requested_quality_profile_id.map(Into::into),
        requested_quality_profile_name: request.requested_quality_profile_name,
        requested_monitor_type: request
            .requested_monitor_type
            .as_deref()
            .and_then(monitor_type_value_from_normalized),
        requested_monitor_selection: request
            .requested_monitor_selection
            .as_ref()
            .map(monitor_selection_payload),
        requested_required_audio_languages: request.requested_required_audio_languages.clone(),
        requested_preferred_audio_languages: request.requested_preferred_audio_languages.clone(),
        resolved_by_user_id: request.resolved_by_user_id.map(Into::into),
        resolved_at: request.resolved_at,
        created_title_id: request.created_title_id.map(Into::into),
        approved_quality_profile_id: request.approved_quality_profile_id.map(Into::into),
        approved_quality_profile_name: request.approved_quality_profile_name,
        external_ids: request
            .external_ids
            .into_iter()
            .map(|id| ExternalIdPayload {
                source: id.source,
                kind: id.kind,
                value: id.value,
            })
            .collect(),
        requesters: request
            .requesters
            .into_iter()
            .map(|requester| MediaRequestRequesterPayload {
                user_id: requester.user_id.into(),
                username: requester.username,
                avatar_url: requester.avatar_url,
                requested_at: requester.requested_at,
            })
            .collect(),
        created_by_user_id: request.created_by_user_id.into(),
        created_at: request.created_at,
        updated_at: request.updated_at,
        requested_lease_days: requested_lease_days
            .map(|days| i32::try_from(days).unwrap_or(i32::MAX)),
        approved_lease_days: approved_lease_days
            .map(|days| i32::try_from(days).unwrap_or(i32::MAX)),
        lease: policy_projection.lease,
        decision: policy_projection.decision,
        policy_tags,
        metadata,
        origin,
    }
}

/// Map a library, reading each root's title count from `root_title_counts`
/// (keyed by root id, as `AppUseCase::library_root_title_counts` returns it).
pub fn from_library(
    library: Library,
    root_title_counts: &std::collections::HashMap<String, i64>,
) -> LibraryPayload {
    let is_bootstrap_default_root_set =
        scryer_application::is_bootstrap_default_library_root_set(&library);
    LibraryPayload {
        id: library.id.into(),
        facet: MediaFacetValue::from_domain(library.facet),
        name: library.name,
        slug: library.slug,
        is_default: library.is_default,
        is_bootstrap_default_root_set,
        roots: library
            .roots
            .into_iter()
            .map(|root| LibraryRootPayload {
                title_count: root_title_counts
                    .get(&root.id)
                    .map_or(0, |count| i32::try_from(*count).unwrap_or(i32::MAX)),
                available_bytes: scryer_application::sampled_available_bytes(
                    &root.path,
                    Utc::now(),
                )
                .map(Long::from),
                id: root.id.into(),
                path: root.path,
                is_default: root.is_default,
            })
            .collect(),
        removed_title_count: 0,
    }
}

pub fn from_library_scan_summary(summary: LibraryScanSummary) -> LibraryScanSummaryPayload {
    LibraryScanSummaryPayload {
        scanned: summary.scanned as i32,
        matched: summary.matched as i32,
        imported: summary.imported as i32,
        skipped: summary.skipped as i32,
        unmatched: summary.unmatched as i32,
        arr_files_direct: summary.arr_files_direct as i32,
        arr_files_from_history: summary.arr_files_from_history as i32,
        arr_files_conflicted: summary.arr_files_conflicted as i32,
    }
}

pub fn from_pending_import_counts(counts: PendingImportCounts) -> PendingImportCountsPayload {
    PendingImportCountsPayload {
        movie: counts.movie as i32,
        series: counts.series as i32,
        anime: counts.anime as i32,
    }
}

fn from_activity_window_counts(counts: ActivityWindowCounts) -> ActivityWindowCountsPayload {
    ActivityWindowCountsPayload {
        grabbed: counts.grabbed as i32,
        upgraded: counts.upgraded as i32,
        imported: counts.imported as i32,
        import_failed: counts.import_failed as i32,
        download_failed: counts.download_failed as i32,
    }
}

pub fn from_dashboard_activity_stats(
    stats: DashboardActivityStats,
) -> DashboardActivityStatsPayload {
    DashboardActivityStatsPayload {
        current: from_activity_window_counts(stats.current),
        previous: from_activity_window_counts(stats.previous),
    }
}

pub fn from_storage_root_usage(usage: StorageRootUsage) -> StorageRootUsagePayload {
    StorageRootUsagePayload {
        root_id: usage.root_id,
        path: usage.path,
        library_id: usage.library_id.into(),
        library_name: usage.library_name,
        facet: MediaFacetValue::from_domain(usage.facet),
        used_bytes: usage.used_bytes.map(Long::from),
        total_bytes: usage.total_bytes.map(Long::from),
        capacity_caveat: usage.capacity_caveat.map(|caveat| match caveat {
            CapacityCaveat::DockerDesktopFileShare => {
                StorageCapacityCaveatValue::DockerDesktopFileShare
            }
        }),
        library_bytes: None,
        root_bytes: None,
    }
}

pub fn from_media_request_counts(counts: MediaRequestCounts) -> MediaRequestCountsPayload {
    MediaRequestCountsPayload {
        movie: counts.movie as i32,
        series: counts.series as i32,
        anime: counts.anime as i32,
    }
}

fn from_pending_import_search_attempt(
    attempt: PendingImportSearchAttempt,
) -> PendingImportSearchAttemptPayload {
    PendingImportSearchAttemptPayload {
        query: attempt.query,
        result_count: attempt.result_count as i32,
        top_results: attempt.top_results,
        summary: attempt.summary,
    }
}

/// Map one pending import onto its payload.
///
/// Fallible for the same reason [`from_title_history_record`] is: `created_at`
/// is stored as text, and an unparseable timestamp is surfaced as a validation
/// error rather than papered over with a sentinel date.
pub fn from_pending_import_item(
    item: PendingImportItem,
) -> scryer_application::AppResult<PendingImportItemPayload> {
    Ok(PendingImportItemPayload {
        id: item.id.into(),
        library_id: item.library_id.into(),
        facet: MediaFacetValue::from_domain(item.facet),
        status: PendingImportStatusValue::from_application(item.status),
        title_id: item.title_id.map(Into::into),
        title_name: item.title_name,
        title_slug: item.title_slug,
        title_folder_path: item.title_folder_path,
        display_name: item.display_name,
        path: item.path,
        folder_path: item.folder_path,
        query: item.query,
        year_hint: item.year_hint,
        reason: item.reason.code().to_owned(),
        reason_class: PendingImportReasonClassValue::from_application(item.reason_class),
        search_attempts: item
            .search_attempts
            .into_iter()
            .map(from_pending_import_search_attempt)
            .collect(),
        size_bytes: item.size_bytes.map(Long::from),
        created_at: parse_datetime(&item.created_at, "pending import created_at")
            .map_err(scryer_application::AppError::Repository)?,
    })
}

pub fn from_pending_import_connection(
    connection: PendingImportConnection,
    offset: i64,
) -> scryer_application::AppResult<PendingImportConnectionPayload> {
    let items = connection
        .items
        .into_iter()
        .map(from_pending_import_item)
        .collect::<scryer_application::AppResult<Vec<_>>>()?;
    let has_more = offset.saturating_add(items.len() as i64) < connection.total;
    Ok(PendingImportConnectionPayload {
        items,
        total_count: connection.total as i32,
        has_more,
    })
}

pub fn from_resolve_pending_import_result(
    app: &AppUseCase,
    result: ResolvePendingImportResult,
) -> ResolvePendingImportPayload {
    ResolvePendingImportPayload {
        title: from_title(app, result.title),
        created: result.created,
        library_scan: result.library_scan.map(from_library_scan_summary),
        metadata_hydration_state: AddTitleHydrationStateValue::from_application(
            result.metadata_hydration_state,
        ),
    }
}

pub fn from_ignore_pending_import_result(
    result: IgnorePendingImportResult,
) -> IgnorePendingImportPayload {
    IgnorePendingImportPayload {
        id: graphql_turbo::ID::from(result.id),
        status: PendingImportStatusValue::from_application(result.status),
    }
}

pub fn from_cancel_library_scan_result(
    result: scryer_application::CancelLibraryScanResult,
) -> CancelLibraryScanPayload {
    CancelLibraryScanPayload {
        session_id: graphql_turbo::ID::from(result.session_id),
        accepted: result.accepted,
    }
}

pub fn from_library_scan_phase_progress(
    progress: scryer_application::LibraryScanPhaseProgress,
) -> LibraryScanPhaseProgressPayload {
    LibraryScanPhaseProgressPayload {
        total: progress.total as i32,
        completed: progress.completed as i32,
        failed: progress.failed as i32,
    }
}

pub fn from_library_scan_session(
    session: scryer_application::LibraryScanSession,
) -> LibraryScanProgressPayload {
    LibraryScanProgressPayload {
        session_id: session.session_id.into(),
        facet: MediaFacetValue::from_domain(session.facet),
        library_id: session.library_id.map(Into::into),
        mode: LibraryScanModeValue::from_application(session.mode),
        status: LibraryScanStatusValue::from_application(session.status),
        started_at: session.started_at,
        updated_at: session.updated_at,
        found_titles: session.found_titles as i32,
        title_match_total_known: session.title_match_total_known,
        title_match_progress: from_library_scan_phase_progress(session.title_match_progress),
        hydration_total_known: session.metadata_total_known,
        hydration_progress: from_library_scan_phase_progress(session.metadata_progress),
        media_analysis_total_known: session.file_total_known,
        media_analysis_progress: from_library_scan_phase_progress(session.file_progress),
        summary: session.summary.map(from_library_scan_summary),
        failure_reason: session.failure_reason,
    }
}

pub fn from_job_definition(definition: JobDefinition) -> JobDefinitionPayload {
    JobDefinitionPayload {
        key: JobKeyValue::from_application(definition.key),
        custom_job_id: definition.custom_job_id.map(Into::into),
        display_name: definition.display_name,
        description: definition.description,
        category: JobCategoryValue::from_application(definition.category),
        section: JobSectionValue::from_application(definition.section),
        manual_trigger_allowed: definition.manual_trigger_allowed,
        uses_library_scan_progress: definition.uses_library_scan_progress,
        wait_reason: definition
            .wait_reason
            .map(JobWaitReasonValue::from_application),
        schedule: JobScheduleInfoPayload {
            kind: JobScheduleKindValue::from_application(definition.schedule.kind),
            description: definition.schedule.description,
            interval_seconds: definition
                .schedule
                .interval_seconds
                .map(|value| value as i32),
            initial_delay_seconds: definition
                .schedule
                .initial_delay_seconds
                .map(|value| value as i32),
            basis: definition
                .schedule
                .basis
                .map(JobScheduleBasisValue::from_application),
            window: definition
                .schedule
                .window
                .map(|window| JobScheduleWindowPayload {
                    start_time_local: format!("{:02}:00", window.start_hour),
                    end_time_local: format!("{:02}:00", window.end_hour),
                }),
            host_clock: definition
                .schedule
                .host_clock
                .map(|clock| JobHostClockPayload {
                    now: clock.with_timezone(&chrono::Utc),
                    utc_offset_minutes: clock.offset().local_minus_utc() / 60,
                }),
            next_run_at: definition.schedule.next_run_at,
            last_idle_check_at: definition.schedule.last_idle_check_at,
            error_reason: definition.schedule.error_reason,
        },
    }
}

pub fn from_job_run_progress(
    progress: scryer_application::JobRunProgress,
) -> JobRunProgressPayload {
    JobRunProgressPayload {
        done: progress.done.map(Long),
        total: progress.total.map(Long),
        unit: progress.unit.map(JobProgressUnitValue::from_application),
        rate: progress.rate,
        estimated_finish_at: progress.estimated_finish_at,
        phase: progress.phase,
    }
}

pub fn from_job_run(run: JobRun) -> JobRunPayload {
    let custom_job_id = run.custom_job_id().map(|id| id.to_string().into());
    JobRunPayload {
        service_pass: run.job_key.is_service_pass(),
        long_running: run.job_key.is_long_running(),
        title_id: run.activity.subject.title_id,
        episode_id: run.activity.subject.episode_id,
        id: run.id.into(),
        job_key: JobKeyValue::from_application(run.job_key),
        custom_job_id,
        display_name: run.display_name,
        category: JobCategoryValue::from_application(run.category),
        section: JobSectionValue::from_application(run.section),
        status: JobRunStatusValue::from_application(run.status),
        trigger_source: JobTriggerSourceValue::from_application(run.trigger_source),
        started_at: run.started_at,
        completed_at: run.completed_at,
        summary_json: run.summary_json.map(json_string_to_value),
        summary_text: run.summary_text,
        error_text: run.error_text,
        progress_json: run.progress_json.map(json_string_to_value),
        library_scan_progress: run.library_scan_progress.map(from_library_scan_session),
        trigger_ref_id: run.activity.trigger_ref_id.map(Into::into),
        runs_on: JobRunsOnPayload {
            worker: run.activity.runs_on.worker().map(str::to_owned),
        },
        progress: from_job_run_progress(run.activity.progress),
        queue: run.activity.queue.map(|slot| JobRunQueuePayload {
            position: slot
                .position
                .map(|position| i32::try_from(position).unwrap_or(i32::MAX)),
            waiting_for: slot.waiting_for.code().to_string(),
            reason_facts: slot.reason_facts.into_iter().map(Into::into).collect(),
        }),
        source_read: run
            .activity
            .source_read
            .map(|read| JobRunSourceReadPayload {
                mode: match read.mode {
                    scryer_application::JobRunSourceMode::Link => JobRunSourceModeValue::Link,
                    scryer_application::JobRunSourceMode::Mapped => JobRunSourceModeValue::Mapped,
                },
                fallback: read.fallback,
            }),
        transcode_job_id: run.activity.transcode_job_id.map(Into::into),
        outcome_reason: run.activity.outcome_reason,
        outcome_facts: run
            .activity
            .outcome_facts
            .into_iter()
            .map(Into::into)
            .collect(),
        controls: JobRunControlsPayload {
            cancellable: run.controls.cancellable && !run.status.is_terminal(),
            pausable: run.controls.pausable && !run.status.is_terminal(),
        },
    }
}

pub fn from_media_rename_plan(plan: RenamePlan) -> MediaRenamePlanPayload {
    MediaRenamePlanPayload {
        facet: MediaFacetValue::from_domain(plan.facet),
        title_id: plan.title_id.map(Into::into),
        template: plan.template,
        collision_policy: RenameCollisionPolicyValue::from_app_str(plan.collision_policy.as_str())
            .unwrap_or(RenameCollisionPolicyValue::Skip),
        missing_metadata_policy: RenameMissingMetadataPolicyValue::from_app_str(
            plan.missing_metadata_policy.as_str(),
        )
        .unwrap_or(RenameMissingMetadataPolicyValue::FallbackTitle),
        fingerprint: plan.fingerprint,
        total: plan.total as i32,
        renamable: plan.renamable as i32,
        noop: plan.noop as i32,
        conflicts: plan.conflicts as i32,
        errors: plan.errors as i32,
        folder_repairs: plan.folder_repairs.len() as i32,
        organizing_folder_changes: plan
            .naming_context
            .iter()
            .filter(|context| context.organizing_folder_changed)
            .count() as i32,
        naming_context: plan
            .naming_context
            .into_iter()
            .map(|context| MediaRenameNamingContextPayload {
                title_id: context.title_id.into(),
                language: context.language,
                current_relative_path: context.current_relative_path,
                proposed_relative_path: context.proposed_relative_path,
                organizing_folder_changed: context.organizing_folder_changed,
            })
            .collect(),
        items: plan
            .items
            .into_iter()
            .map(from_media_rename_plan_item)
            .collect(),
    }
}

fn from_media_rename_plan_item(item: RenamePlanItem) -> MediaRenamePlanItemPayload {
    let (collision_episode_ids, collision_occupant_episode_ids) = item
        .episode_collision
        .map(|collision| {
            (
                collision.episode_ids.into_iter().map(Into::into).collect(),
                collision
                    .occupant_episode_ids
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            )
        })
        .unwrap_or_default();
    MediaRenamePlanItemPayload {
        collection_id: item.collection_id.map(Into::into),
        series_movie_link_ids: item
            .series_movie_link_ids
            .into_iter()
            .map(Into::into)
            .collect(),
        current_path: item.current_path,
        proposed_path: item.proposed_path,
        normalized_filename: item.normalized_filename,
        collision: item.collision,
        reason_code: item.reason_code.code().to_owned(),
        write_action: item.write_action.as_str().to_string(),
        source_size_bytes: item.source_size_bytes.map(Long::from_u64_saturating),
        source_mtime_unix_ms: item.source_mtime_unix_ms.map(Long::from),
        collision_episode_ids,
        collision_occupant_episode_ids,
    }
}

pub fn from_media_rename_apply(result: RenameApplyResult) -> MediaRenameApplyPayload {
    MediaRenameApplyPayload {
        plan_fingerprint: result.plan_fingerprint,
        total: result.total as i32,
        applied: result.applied as i32,
        skipped: result.skipped as i32,
        failed: result.failed as i32,
        items: result
            .items
            .into_iter()
            .map(from_media_rename_apply_item)
            .collect(),
    }
}

fn from_media_rename_apply_item(item: RenameApplyItemResult) -> MediaRenameApplyItemPayload {
    MediaRenameApplyItemPayload {
        collection_id: item.collection_id.map(Into::into),
        series_movie_link_ids: item
            .series_movie_link_ids
            .into_iter()
            .map(Into::into)
            .collect(),
        current_path: item.current_path,
        proposed_path: item.proposed_path,
        final_path: item.final_path,
        write_action: item.write_action.as_str().to_string(),
        status: item.status.as_str().to_string(),
        reason_code: item.reason_code.code().to_owned(),
        error_message: item.error_message,
    }
}

pub fn from_collection(collection: Collection) -> CollectionPayload {
    CollectionPayload {
        id: collection.id.into(),
        title_id: collection.title_id.into(),
        collection_type: collection.collection_type.into(),
        collection_index: collection.collection_index,
        label: collection.label,
        ordered_path: collection.ordered_path,
        narrative_order: collection.narrative_order,
        first_episode_number: collection.first_episode_number,
        last_episode_number: collection.last_episode_number,
        monitored: collection.monitored,
        created_at: collection.created_at,
    }
}

pub fn from_movie_entity(
    app: &AppUseCase,
    permission_title_id: String,
    movie: scryer_domain::MovieEntity,
) -> MovieEntityPayload {
    let owner_id = movie.id.to_string();
    let ratings = from_title_rating_summary(movie.ratings.unwrap_or_default());
    let poster_url = app.media_image_url(
        movie.poster_url.as_deref(),
        Some(ImageProxyOwnerType::Movie),
        Some(&owner_id),
        ImageProxyKind::Poster,
        "w250",
    );
    MovieEntityPayload {
        permission_title_id: permission_title_id.into(),
        id: movie.id.into(),
        title: movie.title,
        slug: movie.slug,
        year: movie.year,
        overview: movie.overview,
        poster_url,
        runtime_minutes: movie.runtime_minutes,
        content_status: movie.content_status,
        imdb_id: movie.imdb_id,
        tvdb_id: movie.tvdb_id,
        tmdb_id: movie.tmdb_id,
        mal_id: movie.mal_id,
        anidb_id: movie.anidb_id,
        ratings,
    }
}

pub fn from_series_movie_link(
    app: &AppUseCase,
    link: scryer_domain::SeriesMovieLink,
) -> SeriesMovieLinkPayload {
    let series_title_id = link.series_title_id.clone();
    SeriesMovieLinkPayload {
        id: link.id.into(),
        movie: from_movie_entity(app, series_title_id, link.movie),
        narrative_order: link.narrative_order,
        after_season: link.after_season,
        before_season: link.before_season,
        linked_episode_id: link.linked_episode_id.map(Into::into),
        continuity_status: link.continuity_status,
        movie_form: link.movie_form,
        signal_summary: link.signal_summary,
        monitoring_override: link.monitoring_override,
        metadata_active: link.metadata_active,
        monitored: link.monitored,
        tags: link.tags,
    }
}

pub fn from_episode(app: &AppUseCase, episode: Episode) -> EpisodePayload {
    let image_url = app.media_image_url(
        episode.image_url.as_deref(),
        Some(ImageProxyOwnerType::Episode),
        Some(&episode.id),
        ImageProxyKind::EpisodeStill,
        "w300",
    );
    EpisodePayload {
        id: episode.id.into(),
        title_id: episode.title_id.into(),
        collection_id: episode.collection_id.map(Into::into),
        episode_type: episode.episode_type.into(),
        episode_number: episode.episode_number,
        season_number: episode.season_number,
        episode_label: episode.episode_label,
        title: episode.title,
        overview: episode.overview,
        air_date: parse_date(episode.air_date),
        duration_seconds: episode.duration_seconds,
        recorded_multi_audio: episode.has_multi_audio,
        recorded_subtitle: episode.has_subtitle,
        is_filler: episode.is_filler,
        is_recap: episode.is_recap,
        absolute_number: episode.absolute_number,
        layout_season_number: episode.layout.as_ref().map(|layout| layout.season_number),
        layout_episode_number: episode.layout.as_ref().map(|layout| layout.episode_number),
        layout_season_name: episode.layout.and_then(|layout| layout.season_name),
        image_url,
        monitored: episode.monitored,
        created_at: episode.created_at,
    }
}

pub fn from_episode_media_availability(
    availability: EpisodeMediaAvailability,
) -> EpisodeMediaAvailabilityPayload {
    let state = match availability.state {
        EpisodeMediaAvailabilityState::Available => EpisodeMediaAvailabilityStateValue::Available,
        EpisodeMediaAvailabilityState::PendingScan => {
            EpisodeMediaAvailabilityStateValue::PendingScan
        }
        EpisodeMediaAvailabilityState::ScanFailed => EpisodeMediaAvailabilityStateValue::ScanFailed,
        EpisodeMediaAvailabilityState::ReviewRequired => {
            EpisodeMediaAvailabilityStateValue::ReviewRequired
        }
        EpisodeMediaAvailabilityState::Missing => EpisodeMediaAvailabilityStateValue::Missing,
        EpisodeMediaAvailabilityState::Unmonitored => {
            EpisodeMediaAvailabilityStateValue::Unmonitored
        }
    };
    EpisodeMediaAvailabilityPayload {
        state,
        primary_quality_label: availability.primary_quality_label,
    }
}

pub fn fallback_episode_media_availability(monitored: bool) -> EpisodeMediaAvailabilityPayload {
    EpisodeMediaAvailabilityPayload {
        state: if monitored {
            EpisodeMediaAvailabilityStateValue::Missing
        } else {
            EpisodeMediaAvailabilityStateValue::Unmonitored
        },
        primary_quality_label: None,
    }
}

pub fn from_calendar_episode(
    app: &AppUseCase,
    ep: CalendarEpisode,
    availability: Option<EpisodeMediaAvailability>,
    playback_links: Vec<MediaServerPlaybackLinkPayload>,
) -> CalendarEpisodePayload {
    let media_availability = availability
        .map(from_episode_media_availability)
        .unwrap_or_else(|| fallback_episode_media_availability(ep.monitored));
    let is_movie = scryer_application::facet_definition_by_id(&ep.title_facet)
        .is_some_and(|definition| !definition.has_episodes);
    let image_url = app.media_image_url(
        ep.image_url.as_deref(),
        Some(if is_movie {
            ImageProxyOwnerType::Title
        } else {
            ImageProxyOwnerType::Episode
        }),
        Some(if is_movie { &ep.title_id } else { &ep.id }),
        if is_movie {
            ImageProxyKind::Poster
        } else {
            ImageProxyKind::EpisodeStill
        },
        if is_movie { "w250" } else { "w300" },
    );
    let title_background_url = ep
        .title_background_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .and_then(|url| {
            app.media_image_url(
                Some(url).filter(|url| url.starts_with("http")),
                Some(ImageProxyOwnerType::Title),
                Some(&ep.title_id),
                ImageProxyKind::Fanart,
                "w1280",
            )
        });
    CalendarEpisodePayload {
        id: ep.id.into(),
        title_id: ep.title_id.into(),
        library_id: ep.library_id.into(),
        library_name: ep.library_name,
        library_slug: ep.library_slug,
        title_name: ep.title_name,
        title_slug: ep.title_slug,
        title_facet: ep.title_facet,
        season_number: ep.season_number,
        episode_number: ep.episode_number,
        episode_title: ep.episode_title,
        overview: ep.overview,
        image_url,
        title_background_url,
        air_date: parse_date(ep.air_date),
        air_date_estimated: ep.air_date_estimated,
        monitored: ep.monitored,
        media_availability,
        playback_links,
    }
}

pub fn from_reassign_episode_file_result(
    result: scryer_application::ReassignEpisodeFileResult,
) -> crate::types::ReassignEpisodeFilePayload {
    let ids = |ids: Vec<String>| ids.into_iter().map(Into::into).collect::<Vec<ID>>();
    crate::types::ReassignEpisodeFilePayload {
        file: from_title_media_file(result.file),
        previous_path: result.previous_path,
        previous_episode_ids: ids(result.previous_episode_ids),
        episode_ids: ids(result.episode_ids),
        demoted_file_ids: ids(result.demoted_file_ids),
        promoted_file_ids: ids(result.promoted_file_ids),
    }
}

pub fn from_library_media_file_page(
    page: scryer_application::LibraryMediaFilePage,
) -> crate::types::LibraryMediaFileConnectionPayload {
    crate::types::LibraryMediaFileConnectionPayload {
        items: page
            .items
            .into_iter()
            .map(from_library_media_file_row)
            .collect(),
        total_count: i32::try_from(page.totals.count).unwrap_or(i32::MAX),
        total_size_bytes: Long::from(page.totals.size_bytes),
    }
}

fn from_library_media_file_row(
    row: scryer_application::LibraryMediaFileRow,
) -> crate::types::LibraryMediaFileRowPayload {
    crate::types::LibraryMediaFileRowPayload {
        id: row.id.into(),
        title_id: row.title_id.into(),
        title_name: row.title_name,
        title_year: row.title_year,
        library_id: row.library_id.into(),
        facet: MediaFacetValue::from_domain(row.facet),
        episode_id: row.episode_id.map(Into::into),
        season_number: row.season_number,
        episode_number: row.episode_number,
        episode_title: row.episode_title,
        episode_count: row.episode_count,
        role: MediaFileRoleValue::from_application(row.role),
        file_path: row.file_path,
        size_bytes: Long::from(row.size_bytes),
        quality_label: row.quality_label,
        release_group: row.release_group,
        audio_languages: row.audio_languages,
        video_codec: row.video_codec.map(|codec| codec.to_string()),
        video_width: row.video_width,
        video_height: row.video_height,
        video_hdr_format: row.video_hdr_format,
        audio_codec: row.audio_codec,
        audio_channels: row.audio_channels,
        quality_profile_name: row.quality_profile_name,
        created_at: parse_required_datetime(&row.created_at, "library media file created_at"),
    }
}

pub fn from_title_media_file(file: scryer_application::TitleMediaFile) -> TitleMediaFilePayload {
    TitleMediaFilePayload {
        profile_slot: file.profile_slot,
        analysis: file.analysis_details.into(),
        analysis_attempt: file.analysis_attempt.map(Into::into),
        id: file.id.into(),
        title_id: file.title_id.into(),
        episode_id: file.episode_id.map(Into::into),
        series_movie_link_ids: file
            .series_movie_link_ids
            .into_iter()
            .map(Into::into)
            .collect(),
        file_path: file.file_path,
        size_bytes: Long::from(file.size_bytes),
        role: file.role.as_str().to_string(),
        quality_label: file.quality_label,
        scan_status: file.scan_status.code().to_string(),
        created_at: parse_required_datetime(&file.created_at, "title media file created_at"),
        video_codec: file.video_codec.map(|codec| codec.to_string()),
        video_width: file.video_width,
        video_height: file.video_height,
        video_bitrate_kbps: file.video_bitrate_kbps,
        video_bit_depth: file.video_bit_depth,
        video_hdr_format: file.video_hdr_format,
        video_frame_rate: file.video_frame_rate,
        video_profile: file.video_profile,
        audio_codec: file.audio_codec,
        audio_channels: file.audio_channels,
        audio_bitrate_kbps: file.audio_bitrate_kbps,
        audio_languages: file.audio_languages,
        audio_streams: file
            .audio_streams
            .into_iter()
            .map(|s| crate::types::AudioStreamDetailPayload {
                inferred_language: scryer_application::inferred_audio_track_language(
                    s.language.as_deref(),
                    s.name.as_deref(),
                ),
                profile: s.profile,
                name: s.name,
                codec: s.codec,
                channels: s.channels,
                language: s.language,
                bitrate_kbps: s.bitrate_kbps,
            })
            .collect(),
        subtitle_languages: file.subtitle_languages,
        subtitle_codecs: file.subtitle_codecs,
        subtitle_streams: file
            .subtitle_streams
            .into_iter()
            .map(|s| crate::types::SubtitleStreamDetailPayload {
                codec: s.codec,
                language: s.language,
                name: s.name,
                forced: s.forced,
                default: s.default,
            })
            .collect(),
        has_multiaudio: file.has_multiaudio,
        duration_seconds: file.duration_seconds,
        num_chapters: file.num_chapters,
        container_format: file.container_format,
        scene_name: file.scene_name,
        release_group: file.release_group,
        source_type: file.source_type,
        resolution: file.resolution,
        video_codec_parsed: file.video_codec_parsed.map(|codec| codec.to_string()),
        audio_codec_parsed: file.audio_codec_parsed,
        acquisition_score: file.acquisition_score,
        scoring_log: file.scoring_log,
        indexer_source: file.indexer_source,
        grabbed_release_title: file.grabbed_release_title,
        grabbed_at: parse_optional_datetime(file.grabbed_at, "title media file grabbed_at"),
        edition: file.edition,
        original_file_path: file.original_file_path,
        release_hash: file.release_hash,
        release_listing: file
            .release_listing_json
            .as_deref()
            .and_then(release_listing_payload),
        source: file.source,
    }
}

pub fn from_media_file_source(
    source: &scryer_application::MediaFileSourceFacts,
) -> crate::types::MediaFileSourcePayload {
    use crate::types::MediaFileSourceKindValue;
    use scryer_application::MediaFileSourceKind;
    let analysis = source.analysis.as_ref();
    crate::types::MediaFileSourcePayload {
        kind: match source.kind {
            MediaFileSourceKind::Transcode | MediaFileSourceKind::KeptTranscode => {
                MediaFileSourceKindValue::Transcode
            }
            MediaFileSourceKind::ExternalEncode => MediaFileSourceKindValue::ExternalEncode,
        },
        file_path: source.file_path.clone(),
        size_bytes: Long::from(source.size_bytes),
        quality_label: source.quality_label.clone(),
        resolution: source.resolution.clone(),
        scene_name: source.scene_name.clone(),
        release_group: source.release_group.clone(),
        source_type: source.source_type.clone(),
        video_codec_parsed: source.video_codec_parsed.map(|codec| codec.to_string()),
        audio_codec_parsed: source.audio_codec_parsed.clone(),
        edition: source.edition.clone(),
        grabbed_release_title: source.grabbed_release_title.clone(),
        indexer_source: source.indexer_source.clone(),
        release_hash: source.release_hash.clone(),
        acquisition_score: source.acquisition_score,
        video_codec: analysis
            .and_then(|analysis| analysis.video_codec)
            .map(|codec| codec.to_string()),
        video_width: analysis.and_then(|analysis| analysis.video_width),
        video_height: analysis.and_then(|analysis| analysis.video_height),
        duration_seconds: analysis.and_then(|analysis| analysis.duration_seconds),
        original_replaced: source.original_replaced,
    }
}

/// The display payload for a persisted listing snapshot; an unreadable one is
/// shown as absent rather than failing the file.
fn release_listing_payload(raw: &str) -> Option<crate::types::ReleaseListingPayload> {
    let view = scryer_application::release_listing_view(raw)?;
    Some(crate::types::ReleaseListingPayload {
        published_at: view.published_at,
        age_days_at_grab: view
            .age_days_at_grab
            .map(|days| i32::try_from(days).unwrap_or(i32::MAX)),
        thumbs_up: view.thumbs_up,
        thumbs_down: view.thumbs_down,
        is_password_protected: view.is_password_protected,
        indexer_languages: view.indexer_languages,
        extra: graphql_turbo::Json(serde_json::Value::Object(view.extra.into_iter().collect())),
        captured_at: view.captured_at,
    })
}

pub fn from_import_record(record: scryer_domain::ImportRecord) -> ImportRecordPayload {
    // Automatic and manual imports persist different result shapes; the
    // application-layer overlay is the one reader that understands both, so a
    // manual failure carries its reason here too instead of reading as null.
    let overlay = scryer_application::import_record_result_overlay(&record);
    let source_fault = overlay
        .source_fault
        .map(ImportSourceFaultValue::from_domain);
    let (error_message, decision, skip_reason, title_id, source_path, dest_path) = (
        overlay.error_message,
        overlay.decision.map(ImportDecisionValue::from_domain),
        overlay.skip_reason.map(ImportSkipReasonValue::from_domain),
        overlay.title_id,
        overlay.source_path,
        overlay.dest_path,
    );

    let payload = scryer_codec::json::from_str::<serde_json::Value>(&record.payload_json).ok();
    let source_title = payload.as_ref().and_then(|payload| {
        import_source_title_from_payload(
            payload,
            &record.source_system,
            &record.source_ref,
            source_path.as_deref(),
        )
    });
    let facet = payload.as_ref().and_then(import_facet_from_payload);

    ImportRecordPayload {
        id: record.id.into(),
        source_system: record.source_system,
        source_ref: record.source_ref,
        source_title,
        facet,
        import_type: ImportTypeValue::from_domain(record.import_type),
        status: ImportStatusValue::from_domain(record.status),
        error_message,
        decision,
        skip_reason,
        source_fault,
        title_id: title_id.map(Into::into),
        source_path,
        dest_path,
        started_at: parse_optional_datetime(record.started_at, "import history started_at"),
        finished_at: parse_optional_datetime(record.finished_at, "import history finished_at"),
        created_at: parse_required_datetime(&record.created_at, "import history created_at"),
    }
}

use scryer_application::location::folder_match::{
    ChangeTitleFolderPreview, ChangeTitleFolderResult, DisplacedTitleRepair, FolderMatchOutcome,
    FolderMatchOwnership, FolderMatchResolution, FolderMatchTitleRef,
};

/// Stored paths carry an internal escape form for names the platform cannot
/// spell in UTF-8; the API always hands back the real path.
fn display_path(path: &str) -> String {
    scryer_application::stored_paths::stored_path_to_display_string(path)
}

pub fn folder_match_resolution_into_application(
    value: FolderMatchResolutionValue,
) -> FolderMatchResolution {
    match value {
        FolderMatchResolutionValue::Assign => FolderMatchResolution::Assign,
        FolderMatchResolutionValue::Swap => FolderMatchResolution::Swap,
        FolderMatchResolutionValue::TakeOver => FolderMatchResolution::TakeOver,
    }
}

fn from_folder_match_resolution(resolution: FolderMatchResolution) -> FolderMatchResolutionValue {
    match resolution {
        FolderMatchResolution::Assign => FolderMatchResolutionValue::Assign,
        FolderMatchResolution::Swap => FolderMatchResolutionValue::Swap,
        FolderMatchResolution::TakeOver => FolderMatchResolutionValue::TakeOver,
    }
}

fn from_folder_match_ownership(ownership: FolderMatchOwnership) -> FolderMatchOwnershipValue {
    match ownership {
        FolderMatchOwnership::Unowned => FolderMatchOwnershipValue::Unowned,
        FolderMatchOwnership::OwnedByThisTitle => FolderMatchOwnershipValue::OwnedByThisTitle,
        FolderMatchOwnership::OwnedByAnotherTitle => FolderMatchOwnershipValue::OwnedByAnotherTitle,
    }
}

fn from_folder_match_outcome(outcome: FolderMatchOutcome) -> FolderMatchOutcomeValue {
    match outcome {
        FolderMatchOutcome::AlreadyOwned => FolderMatchOutcomeValue::AlreadyOwned,
        FolderMatchOutcome::Assigned => FolderMatchOutcomeValue::Assigned,
        FolderMatchOutcome::Swapped => FolderMatchOutcomeValue::Swapped,
        FolderMatchOutcome::TakenOver => FolderMatchOutcomeValue::TakenOver,
    }
}

fn from_folder_match_title_ref(title: FolderMatchTitleRef) -> FolderMatchTitleRefPayload {
    FolderMatchTitleRefPayload {
        id: ID::from(title.title_id),
        name: title.title_name,
        // Stored paths are an internal encoding; the API always shows the real one.
        folder_path: title.folder_path.as_deref().map(display_path),
    }
}

fn from_displaced_title_repair(displaced: DisplacedTitleRepair) -> DisplacedTitleRepairPayload {
    DisplacedTitleRepairPayload {
        id: ID::from(displaced.title_id),
        name: displaced.title_name,
        previous_folder_path: display_path(&displaced.previous_folder_path),
        repair_reason_code: displaced.repair_reason_code.code().to_owned(),
    }
}

pub fn from_change_title_folder_preview(
    preview: ChangeTitleFolderPreview,
) -> ChangeTitleFolderPreviewPayload {
    ChangeTitleFolderPreviewPayload {
        facet: MediaFacetValue::from_domain(preview.facet),
        title: from_folder_match_title_ref(preview.title),
        library_id: ID::from(preview.library_id),
        library_name: preview.library_name,
        current_root_id: preview.current_root_id.map(ID::from),
        current_root_path: preview.current_root_path.as_deref().map(display_path),
        selected_folder_path: display_path(&preview.selected_folder_path),
        selected_root_id: ID::from(preview.selected_root_id),
        selected_root_path: display_path(&preview.selected_root_path),
        ownership: from_folder_match_ownership(preview.ownership),
        current_owner: preview.current_owner.map(from_folder_match_title_ref),
        current_folder_tracked_media_count: preview.current_folder_tracked_media_count as i32,
        selected_folder_tracked_media_count: preview.selected_folder_tracked_media_count as i32,
        files_will_move: preview.files_will_move,
        no_op: preview.no_op,
        available_resolutions: preview
            .available_resolutions
            .into_iter()
            .map(from_folder_match_resolution)
            .collect(),
    }
}

/// Domain selection -> GraphQL payload.
pub fn monitor_selection_payload(
    selection: &scryer_domain::MonitorSelection,
) -> MonitorSelectionPayload {
    MonitorSelectionPayload {
        season_numbers: selection.seasons.clone(),
        series_movies: selection
            .series_movies
            .iter()
            .map(|movie| MonitorSelectionMoviePayload {
                name: movie.name.clone(),
                external_ids: movie
                    .external_ids
                    .iter()
                    .map(|external_id| ExternalIdPayload {
                        source: external_id.source.clone(),
                        kind: external_id.kind.clone(),
                        value: external_id.value.clone(),
                    })
                    .collect(),
            })
            .collect(),
    }
}

pub fn from_change_title_folder_result(
    result: ChangeTitleFolderResult,
) -> ChangeTitleFolderPayload {
    ChangeTitleFolderPayload {
        outcome: from_folder_match_outcome(result.outcome),
        title: from_folder_match_title_ref(result.title),
        previous_folder_path: result.previous_folder_path.as_deref().map(display_path),
        detached_media_file_count: result.detached_media_file_count as i32,
        scan: result.scan.map(from_library_scan_summary),
        swapped_title: result.swapped_title.map(from_folder_match_title_ref),
        swapped_title_scan: result.swapped_title_scan.map(from_library_scan_summary),
        displaced_title: result.displaced_title.map(from_displaced_title_repair),
    }
}

/// GraphQL input -> domain selection. Normalization (dedupe, dropping movies
/// with no usable identifier) happens in the application layer.
pub fn monitor_selection_from_input(
    input: MonitorSelectionInput,
) -> scryer_domain::MonitorSelection {
    scryer_domain::MonitorSelection {
        seasons: input.season_numbers,
        series_movies: input
            .series_movies
            .unwrap_or_default()
            .into_iter()
            .map(|movie| scryer_domain::MonitorSelectionMovie {
                name: movie.name,
                external_ids: movie
                    .external_ids
                    .into_iter()
                    .map(|external_id| external_id.into_domain())
                    .collect(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod job_definition_tests {
    use super::*;
    use scryer_application::{JobKey, JobWaitReason};

    #[test]
    fn a_job_schedule_reaches_the_api_as_typed_parts() {
        let mut definition = JobDefinition::from_key(JobKey::ArtworkEncoding, None);
        definition.wait_reason = Some(JobWaitReason::LibraryScans);
        definition.schedule.host_clock =
            chrono::DateTime::parse_from_rfc3339("2031-04-11T08:31:00-03:30").ok();

        let payload = from_job_definition(definition);

        assert_eq!(payload.wait_reason, Some(JobWaitReasonValue::LibraryScans));
        assert_eq!(
            payload.schedule.basis,
            Some(JobScheduleBasisValue::DailyWindow)
        );
        assert_eq!(
            payload.schedule.window,
            Some(JobScheduleWindowPayload {
                start_time_local: "03:00".into(),
                end_time_local: "09:00".into(),
            })
        );
        let clock = payload.schedule.host_clock.expect("host clock");
        assert_eq!(clock.now.to_rfc3339(), "2031-04-11T12:01:00+00:00");
        assert_eq!(clock.utc_offset_minutes, -210);
    }
}
