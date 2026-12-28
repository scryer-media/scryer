use crate::*;
use base64_simd::STANDARD as BASE64;
use chrono::{DateTime, Utc};
use graphql_turbo::{Context, ID, Result as GqlResult};
use scryer_application::{
    AppError, ExternalImportSetupSecretDraft as AppExternalImportSetupSecretDraft,
    ExternalImportSetupSecretDraftStatus, ExternalImportSetupSecretInstanceKind,
    ExternalImportSetupSecretOverrideDraft, ImageProxyKind, ImageProxyOwnerType, RenamePlan,
    RenameWriteAction, SortDirection, TitleCatalogSort, TitleCatalogSortKey,
    is_supported_title_history_event_type, supported_title_history_event_types,
};
use scryer_domain::TitleHistoryEventType;
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::mappers::{from_download_queue_item, from_media_request};
use scryer_interface_media::types::*;
use std::{collections::HashMap, path::Path};

pub(crate) fn from_metadata_search_item(
    app: &scryer_application::AppUseCase,
    item: scryer_application::RichMetadataSearchItem,
) -> MetadataSearchItemPayload {
    let owner_id = item
        .smg_id
        .map(|id| id.to_string())
        .unwrap_or_else(|| item.tvdb_id.to_string());
    let poster_url = item
        .poster_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .and_then(|url| {
            app.media_image_url(
                Some(url),
                Some(ImageProxyOwnerType::MetadataSearch),
                Some(&owner_id),
                ImageProxyKind::Poster,
                "w250",
            )
        });
    MetadataSearchItemPayload {
        tvdb_id: item.tvdb_id,
        smg_id: item.smg_id,
        tmdb_id: item
            .external_ids
            .iter()
            .find(|external_id| external_id.source.eq_ignore_ascii_case("tmdb"))
            .and_then(|external_id| external_id.value.parse().ok()),
        primary_source: item.primary_source,
        external_ids: item
            .external_ids
            .into_iter()
            .map(|external_id| ExternalIdPayload {
                source: external_id.source,
                kind: external_id.kind,
                value: external_id.value,
            })
            .collect(),
        name: item.name,
        imdb_id: item.imdb_id,
        slug: item.slug,
        type_hint: item.type_hint,
        year: item.year,
        status: item.status,
        overview: item.overview,
        popularity: item.popularity,
        poster_url,
        language: item.language,
        runtime_minutes: item.runtime_minutes,
        sort_title: item.sort_title,
        existing_title_id: None,
        present_in_library_ids: Vec::new(),
    }
}

/// The non-hidden directories (and, when asked, regular files) under `path`,
/// sorted by lowercased name. Links are not followed into. Windows has no
/// folder at `/`, so there it lists the drives. Blocking.

pub(crate) fn browse_path_entries(
    path: &str,
    include_files: bool,
    #[cfg_attr(not(target_os = "android"), allow(unused_variables))] with_space: bool,
) -> Result<Vec<DirectoryEntryPayload>, AppError> {
    use scryer_application::disk::{Disk, EntryKind};
    #[cfg(windows)]
    if path == "/" {
        return Ok(scryer_application::disk::drive_roots()
            .into_iter()
            .map(|root| {
                let path = root.to_string_lossy().into_owned();
                DirectoryEntryPayload::entry(path.clone(), path, true)
            })
            .collect());
    }
    if !Path::new(path).is_absolute() {
        return Err(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::BrowsePathNotAbsolute,
            "Path must be absolute.",
        ));
    }
    #[cfg(target_os = "android")]
    if let Some(roots) = std::env::var_os(android_storage::ENVIRONMENT)
        .map(|value| android_storage::roots_from(&value))
        .filter(|roots| android_storage::is_above_a_root(Path::new(path), roots))
    {
        // A drive plugged in after the server started is not in the list it
        // was given, so the folder the volumes mount under is read as well.
        let mounted = Disk::process()
            .list_blocking(Path::new(android_storage::MOUNTS))
            .map(|listed| {
                listed
                    .into_iter()
                    .filter(|entry| matches!(entry.reading.kind(), Some(EntryKind::Directory)))
                    .map(|entry| entry.path)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        // The shares Scryer connects to itself are starting points too: they
        // are mounted nowhere on the device, so no volume above names them.
        // Read from the mounts in memory; no share is contacted to list them.
        let volumes = android_storage::starting_points(roots, mounted)
            .into_iter()
            .map(|root| {
                let kind = storage_kind_value(android_storage::kind_of(&root));
                (root, kind)
            });
        let shares = Disk::process()
            .network_share_roots()
            .into_iter()
            .map(|root| (root, StorageLocationKindValue::NetworkShare));
        return Ok(volumes
            .chain(shares)
            .map(|(root, kind)| {
                // One capacity call per volume, and only when the figures
                // were asked for; a device mounts a handful of volumes.
                let space = with_space
                    .then(|| scryer_application::folder_space_blocking(&root))
                    .flatten();
                let shown = root.to_string_lossy().into_owned();
                DirectoryEntryPayload {
                    name: shown.clone(),
                    path: shown,
                    is_directory: true,
                    storage_kind: Some(kind),
                    available_bytes: space.map(|(available, _)| Long(available)),
                    total_bytes: space.map(|(_, total)| Long(total)),
                }
            })
            .collect());
    }
    let listed = Disk::process()
        .list_blocking(Path::new(path))
        .map_err(|error| browse_path_error(path, &error))?;
    let mut entries: Vec<DirectoryEntryPayload> = Vec::new();
    for entry in listed {
        let is_directory = match entry.reading.kind() {
            Some(EntryKind::Directory) => true,
            Some(EntryKind::File) if include_files => false,
            _ => continue,
        };
        let Some(name) = entry.path.file_name() else {
            continue;
        };
        let name = name.to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        entries.push(DirectoryEntryPayload::entry(
            name,
            entry.path.to_string_lossy().into_owned(),
            is_directory,
        ));
    }
    entries.sort_by_key(|a| a.name.to_lowercase());
    Ok(entries)
}

pub(crate) fn browse_path_error(
    path: &str,
    error: &scryer_application::disk::DiskError,
) -> AppError {
    use scryer_application::disk::reason;
    use scryer_interface_core::refusal;
    let (reason, message) = match error.reason() {
        reason::DISK_PATH_MISSING => (
            refusal::InterfaceReason::BrowseDirectoryMissing,
            format!("Directory does not exist: {path}"),
        ),
        reason::DISK_PERMISSION_DENIED => (
            refusal::InterfaceReason::BrowseDirectoryUnreadable,
            format!("Directory is not readable: {path}"),
        ),
        reason::DISK_WRONG_KIND => (
            refusal::InterfaceReason::BrowsePathNotDirectory,
            format!("Path is not a directory: {path}"),
        ),
        _ => (
            refusal::InterfaceReason::BrowseDirectoryUnavailable,
            format!("Directory cannot be opened: {path}"),
        ),
    };
    AppError::validation_refused(reason, message)
}

pub(crate) async fn require_library_settings_permission(ctx: &Context<'_>) -> GqlResult<()> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    app.require_library_settings_read_permission(&actor)
        .await
        .map_err(to_gql_error)
}

pub(crate) fn supported_title_history_values_message() -> String {
    supported_title_history_event_types()
        .iter()
        .map(TitleHistoryEventType::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn parse_required_datetime(value: &str, field: &str) -> Result<DateTime<Utc>, AppError> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| {
            AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::TimestampInvalid,
                format!("invalid {field} timestamp: {error}"),
            )
        })
}

pub(crate) fn parse_supported_title_history_event_types(
    event_types: Option<Vec<TitleHistoryEventTypeValue>>,
) -> GqlResult<Option<Vec<TitleHistoryEventType>>> {
    let Some(event_types) = event_types else {
        return Ok(None);
    };

    let supported_values = supported_title_history_values_message();
    let mut parsed = Vec::with_capacity(event_types.len());
    for value in event_types {
        let event_type = value.into_domain();
        if !is_supported_title_history_event_type(event_type) {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::HistoryEventTypeInvalid,
                format!(
                    "unsupported title history event type `{}`. Supported values: {supported_values}",
                    event_type.as_str()
                ),
            )));
        }
        parsed.push(event_type);
    }

    Ok(Some(parsed))
}

pub(crate) fn title_catalog_sort_from_input(
    sort: Option<TitleCatalogSortInput>,
) -> TitleCatalogSort {
    let Some(sort) = sort else {
        return TitleCatalogSort::default();
    };
    let key = match sort.key {
        TitleCatalogSortKeyValue::Title => TitleCatalogSortKey::Title,
        TitleCatalogSortKeyValue::Library => TitleCatalogSortKey::Library,
        TitleCatalogSortKeyValue::Monitored => TitleCatalogSortKey::Monitored,
        TitleCatalogSortKeyValue::Quality => TitleCatalogSortKey::Quality,
        TitleCatalogSortKeyValue::Profile => TitleCatalogSortKey::Profile,
        TitleCatalogSortKeyValue::Episodes => TitleCatalogSortKey::Episodes,
        TitleCatalogSortKeyValue::Status => TitleCatalogSortKey::Status,
        TitleCatalogSortKeyValue::Size => TitleCatalogSortKey::Size,
        TitleCatalogSortKeyValue::Added => TitleCatalogSortKey::Added,
        TitleCatalogSortKeyValue::Year => TitleCatalogSortKey::Year,
        TitleCatalogSortKeyValue::Runtime => TitleCatalogSortKey::Runtime,
        TitleCatalogSortKeyValue::Root => TitleCatalogSortKey::Root,
        TitleCatalogSortKeyValue::Popularity => TitleCatalogSortKey::Popularity,
        TitleCatalogSortKeyValue::MediaResolution => TitleCatalogSortKey::MediaResolution,
        TitleCatalogSortKeyValue::MediaHdr => TitleCatalogSortKey::MediaHdr,
        TitleCatalogSortKeyValue::MediaAudioCodec => TitleCatalogSortKey::MediaAudioCodec,
        TitleCatalogSortKeyValue::RatingScryer => TitleCatalogSortKey::RatingScryer,
        TitleCatalogSortKeyValue::RatingImdb => TitleCatalogSortKey::RatingImdb,
        TitleCatalogSortKeyValue::RatingRottenTomatoes => TitleCatalogSortKey::RatingRottenTomatoes,
        TitleCatalogSortKeyValue::RatingPopcornmeter => TitleCatalogSortKey::RatingPopcornmeter,
        TitleCatalogSortKeyValue::RatingMetacritic => TitleCatalogSortKey::RatingMetacritic,
        TitleCatalogSortKeyValue::RatingMetacriticUser => TitleCatalogSortKey::RatingMetacriticUser,
        TitleCatalogSortKeyValue::RatingLetterboxd => TitleCatalogSortKey::RatingLetterboxd,
        TitleCatalogSortKeyValue::RatingTmdb => TitleCatalogSortKey::RatingTmdb,
        TitleCatalogSortKeyValue::RatingTvdb => TitleCatalogSortKey::RatingTvdb,
        TitleCatalogSortKeyValue::RatingTrakt => TitleCatalogSortKey::RatingTrakt,
        TitleCatalogSortKeyValue::RatingMyanimelist => TitleCatalogSortKey::RatingMyanimelist,
        TitleCatalogSortKeyValue::RatingAnilist => TitleCatalogSortKey::RatingAnilist,
        TitleCatalogSortKeyValue::RatingAnidb => TitleCatalogSortKey::RatingAnidb,
        TitleCatalogSortKeyValue::RatingMdblist => TitleCatalogSortKey::RatingMdblist,
    };
    let direction = sort
        .direction
        .map(SortDirectionValue::into_application)
        .unwrap_or(SortDirection::Asc);
    TitleCatalogSort::new(key, direction)
}

pub(crate) fn wanted_item_types(
    values: Option<Vec<WantedItemTypeValue>>,
) -> Vec<scryer_application::WantedItemType> {
    use scryer_application::WantedItemType;
    let mut types = Vec::new();
    for value in values.unwrap_or_default() {
        let item_type = match value {
            WantedItemTypeValue::Movie => WantedItemType::Movie,
            WantedItemTypeValue::Episode => WantedItemType::Episode,
            WantedItemTypeValue::Special => WantedItemType::Special,
        };
        if !types.contains(&item_type) {
            types.push(item_type);
        }
    }
    types
}

/// Project a page of media requests together with the policy detail that lives
/// in other tables — the decision trace and the lifecycle claim holding the
/// title.
///
/// The facts are loaded for the whole page in one call rather than per row, and
/// a failure to load them degrades to requests without policy detail: a request
/// list that errors because a trace row could not be read is strictly worse than
/// one that shows the requests.

pub(crate) async fn media_requests_with_policy(
    ctx: &Context<'_>,
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    requests: Vec<scryer_domain::MediaRequest>,
) -> Vec<MediaRequestPayload> {
    // The decision trace and the list name are read only for a query that
    // selects them. The list name is shown inside `origin`.
    let look_ahead = ctx.look_ahead();
    let selection = scryer_application::request_rules::MediaRequestPolicySelection {
        decision: look_ahead.field("decision").exists(),
        public_list_name: look_ahead.field("origin").exists(),
    };
    let facts = app
        .media_request_policy_facts(actor, &requests, selection)
        .await
        .unwrap_or_default();
    requests
        .into_iter()
        .map(|request| {
            let policy = facts.get(&request.id).cloned().unwrap_or_default();
            from_media_request(app, request, Some(&policy))
        })
        .collect()
}

pub(crate) fn from_download_history_page(
    page: scryer_application::DownloadHistoryPage,
) -> DownloadHistoryPagePayload {
    DownloadHistoryPagePayload {
        items: page
            .items
            .into_iter()
            .map(from_download_queue_item)
            .collect(),
        has_more: page.has_more,
        total_count: page.total_count as i32,
        available_clients: page
            .available_clients
            .into_iter()
            .map(|client| DownloadClientFilterOptionPayload {
                client_id: client.client_id.into(),
                client_name: client.client_name,
                client_type: client.client_type,
            })
            .collect(),
    }
}

pub(crate) fn from_download_queue_page(
    page: scryer_application::DownloadQueuePage,
) -> DownloadQueuePagePayload {
    DownloadQueuePagePayload {
        items: page
            .items
            .into_iter()
            .map(from_download_queue_item)
            .collect(),
        has_more: page.has_more,
        total_count: usize_to_i32_saturating(page.total_count),
        available_clients: page
            .available_clients
            .into_iter()
            .map(|client| DownloadClientFilterOptionPayload {
                client_id: client.client_id.into(),
                client_name: client.client_name,
                client_type: client.client_type,
            })
            .collect(),
        revision: Long::from_u64_saturating(page.revision),
        updated_at: page.updated_at,
        ready: page.ready,
        stale: page.stale,
    }
}

pub(crate) fn from_download_import_page(
    page: scryer_application::DownloadImportPage,
) -> DownloadImportPagePayload {
    DownloadImportPagePayload {
        items: page
            .items
            .into_iter()
            .map(from_download_queue_item)
            .collect(),
        has_more: page.has_more,
        total_count: page.total_count as i32,
    }
}

pub(crate) fn wanted_kind_to_application(value: WantedKindValue) -> scryer_application::WantedKind {
    match value {
        WantedKindValue::Missing => scryer_application::WantedKind::Missing,
        WantedKindValue::CutoffUpgrade => scryer_application::WantedKind::CutoffUpgrade,
        WantedKindValue::AwaitingAvailability => {
            scryer_application::WantedKind::AwaitingAvailability
        }
    }
}

pub(crate) fn from_acquisition_search_job_view(
    view: scryer_application::AcquisitionSearchJobView,
) -> scryer_application::AppResult<AcquisitionSearchJobPayload> {
    let state = match view.state.as_str() {
        "completed" => AcquisitionSearchJobStateValue::Completed,
        "cancelled" => AcquisitionSearchJobStateValue::Cancelled,
        "failed" => AcquisitionSearchJobStateValue::Failed,
        _ => AcquisitionSearchJobStateValue::Running,
    };
    let started_at = chrono::DateTime::parse_from_rfc3339(&view.started_at)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .map_err(|error| {
            scryer_application::AppError::Repository(format!(
                "invalid acquisition search job started_at: {error}"
            ))
        })?;
    let finished_at = view
        .finished_at
        .as_deref()
        .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
        .map(|dt| dt.with_timezone(&chrono::Utc));
    Ok(AcquisitionSearchJobPayload {
        job_run: None,
        id: view.id.into(),
        state,
        total: view.total,
        processed: view.processed,
        grabbed_count: view.grabbed_count,
        failed_count: view.failed_count,
        current_title: view.current_title,
        started_at,
        finished_at,
    })
}

pub fn from_interactive_release_search_snapshot(
    snapshot: scryer_application::InteractiveReleaseSearchSnapshot,
) -> InteractiveReleaseSearchPayload {
    let continuation = snapshot.raw_continuation();
    let deadline_reached = snapshot
        .raw_page
        .as_ref()
        .is_some_and(|page| page.deadline_reached);
    let safe_limit = snapshot.limit.map_or(usize::MAX, |limit| limit as usize);
    let results = snapshot
        .result_iter()
        .take(safe_limit)
        .cloned()
        .map(|mut result| {
            if snapshot.raw_page.is_some() && result.parsed_release_metadata.is_none() {
                result.parsed_release_metadata = Some(Box::new(
                    scryer_application::parse_release_metadata(&result.title),
                ));
            }
            crate::mappers::from_search_result(result)
        })
        .collect();
    let quality_profile_results = snapshot
        .profile_results
        .iter()
        .map(|profile| InteractiveReleaseSearchProfileResultsPayload {
            quality_profile_key: profile.profile_slot.as_str().to_string(),
            quality_profile_name: profile.quality_profile_name.clone(),
            results: profile
                .results
                .iter()
                .take(safe_limit)
                .cloned()
                .map(crate::mappers::from_search_result)
                .collect(),
        })
        .collect();
    let main_quality_profile_name = snapshot.main_profile_name.clone();
    let state = match snapshot.state {
        scryer_application::InteractiveReleaseSearchState::Running => {
            InteractiveReleaseSearchStateValue::Running
        }
        scryer_application::InteractiveReleaseSearchState::Completed => {
            InteractiveReleaseSearchStateValue::Completed
        }
        scryer_application::InteractiveReleaseSearchState::Cancelled => {
            InteractiveReleaseSearchStateValue::Cancelled
        }
    };
    let indexers = snapshot
        .indexers
        .into_iter()
        .map(|indexer| InteractiveReleaseSearchIndexerPayload {
            indexer_id: indexer.indexer_id.into(),
            name: indexer.name,
            status: match indexer.status {
                scryer_application::InteractiveReleaseSearchIndexerStatus::Pending => {
                    InteractiveReleaseSearchIndexerStatusValue::Pending
                }
                scryer_application::InteractiveReleaseSearchIndexerStatus::Searching => {
                    InteractiveReleaseSearchIndexerStatusValue::Searching
                }
                scryer_application::InteractiveReleaseSearchIndexerStatus::Completed => {
                    InteractiveReleaseSearchIndexerStatusValue::Completed
                }
                scryer_application::InteractiveReleaseSearchIndexerStatus::Failed => {
                    InteractiveReleaseSearchIndexerStatusValue::Failed
                }
                scryer_application::InteractiveReleaseSearchIndexerStatus::Skipped => {
                    InteractiveReleaseSearchIndexerStatusValue::Skipped
                }
            },
            result_count: indexer.result_count as i32,
            priority: indexer.priority as i32,
            elapsed_ms: indexer
                .elapsed_ms
                .map(|elapsed| i32::try_from(elapsed).unwrap_or(i32::MAX)),
            failure_reason: indexer.failure_reason,
            failure_reason_code: indexer.failure_reason_code.map(str::to_owned),
            retry_after_seconds: indexer
                .retry_after
                .map(|delay| delay.as_secs().min(i32::MAX as u64) as i32),
            caps_source: indexer.caps.map(|caps| {
                use scryer_application::IndexerCapsSource as Source;
                match caps.source {
                    Source::Fresh => IndexerCapsSourceValue::Fresh,
                    Source::ManagedMetadata => IndexerCapsSourceValue::ManagedMetadata,
                    Source::Refreshed => IndexerCapsSourceValue::Refreshed,
                    Source::Stale => IndexerCapsSourceValue::Stale,
                    Source::Permissive => IndexerCapsSourceValue::Permissive,
                    Source::ProviderDeclarations => IndexerCapsSourceValue::ProviderDeclarations,
                }
            }),
            caps_reason: indexer.caps.and_then(|caps| caps.reason).map(str::to_owned),
            caps_retry_after_seconds: indexer
                .caps
                .and_then(|caps| caps.retry_after)
                .map(|delay| delay.as_secs().min(i32::MAX as u64) as i32),
            rate_limited: indexer.rate_limited,
            skip_reason: indexer.skip_reason.map(|reason| {
                use scryer_application::InteractiveIndexerSkipReason as Reason;
                match reason {
                    Reason::IndexerDisabled => {
                        InteractiveReleaseSearchSkipReasonValue::IndexerDisabled
                    }
                    Reason::TemporarilyDisabled => {
                        InteractiveReleaseSearchSkipReasonValue::TemporarilyDisabled
                    }
                    Reason::BackedOff => InteractiveReleaseSearchSkipReasonValue::BackedOff,
                    Reason::NoTextSearch => InteractiveReleaseSearchSkipReasonValue::NoTextSearch,
                    Reason::MonthlyLimit { .. } => {
                        InteractiveReleaseSearchSkipReasonValue::MonthlyLimit
                    }
                    Reason::QueryBudget => InteractiveReleaseSearchSkipReasonValue::QueryBudget,
                }
            }),
            skipped_until: indexer.skipped_until,
            unroutable_results: {
                // Clients have always been given these in the order of their codes.
                let mut counts: Vec<_> = indexer.unroutable_results.into_iter().collect();
                counts.sort_unstable_by_key(|(reason, _)| reason.code());
                counts
                    .into_iter()
                    .map(
                        |(reason, count)| InteractiveReleaseSearchUnroutableResultsPayload {
                            reason: reason.code().to_string(),
                            count: i32::try_from(count).unwrap_or(i32::MAX),
                        },
                    )
                    .collect()
            },
        })
        .collect();
    InteractiveReleaseSearchPayload {
        id: snapshot.id.into(),
        state,
        results,
        quality_profile_results,
        main_quality_profile_name,
        indexers,
        started_at: snapshot.started_at,
        completed_at: snapshot.completed_at,
        next_cursor: continuation,
        deadline_reached,
        failure_reason: snapshot
            .raw_failure_reason
            .map(|_| "Raw search could not complete".to_owned()),
        failure_reason_code: snapshot.raw_failure_reason.map(str::to_owned),
    }
}

pub(crate) fn from_cutoff_unmet_item(
    item: scryer_application::CutoffUnmetItem,
    convergence: scryer_application::WantedViewConvergence,
    quality_profiles: Option<&HashMap<String, Vec<scryer_application::TitleQualityProfileView>>>,
) -> CutoffUnmetItemPayload {
    let quality_profile = quality_profiles.and_then(|by_title| {
        by_title.get(&item.title_id).map(|profiles| {
            QualityProfileAssignmentPayload::from_title_profiles(&item.profile_slot, Some(profiles))
        })
    });
    CutoffUnmetItemPayload {
        quality_profile,
        title_id: item.title_id.into(),
        title_name: item.title_name,
        title_slug: item.title_slug,
        title_facet: MediaFacetValue::from_domain(item.title_facet),
        library_id: item.library_id.into(),
        library_name: item.library_name,
        library_slug: item.library_slug,
        episode_id: item.episode_id.map(Into::into),
        season_number: item.season_number,
        episode_number: item.episode_number,
        current_tier: item.current_tier,
        target_tier: item.target_tier,
        convergence_state: convergence_state_to_value(convergence.state),
        indexers_covered: convergence.indexers_covered,
        indexers_routed: convergence.indexers_routed,
    }
}

pub(crate) fn convergence_state_to_value(
    state: scryer_application::WantedConvergenceState,
) -> ConvergenceStateValue {
    match state {
        scryer_application::WantedConvergenceState::Queued => ConvergenceStateValue::Queued,
        scryer_application::WantedConvergenceState::Searching => ConvergenceStateValue::Searching,
        scryer_application::WantedConvergenceState::Converged => ConvergenceStateValue::Converged,
        scryer_application::WantedConvergenceState::Deferred => ConvergenceStateValue::Deferred,
    }
}

#[derive(Clone, Copy)]
pub(crate) struct TitlePayloadSelection {
    pub(crate) include_external_ids: bool,
    pub(crate) row: scryer_application::TitleRowProjection,
}

impl TitlePayloadSelection {
    pub(crate) fn from_ctx(ctx: &Context<'_>) -> Self {
        let lookahead = ctx.look_ahead();
        let title_field_exists = |name: &str| {
            lookahead.field(name).exists() || lookahead.field("items").field(name).exists()
        };
        Self {
            include_external_ids: title_field_exists("externalIds"),
            row: scryer_application::TitleRowProjection {
                name: title_field_exists("name"),
                monitored: title_field_exists("monitored"),
                tags: [
                    "tags",
                    "qualityProfileId",
                    "monitorType",
                    "useSeasonFolders",
                    "monitorSpecials",
                    "interSeasonMovies",
                    "fillerPolicy",
                    "recapPolicy",
                    "releaseNumbering",
                    "useSeasonFoldersOverride",
                    "effectiveUseSeasonFolders",
                    "inheritsUseSeasonFolders",
                    "effectiveFillerPolicy",
                    "effectiveRecapPolicy",
                    "labels",
                    "searchLanguages",
                    "searchAliases",
                    "libraryNumbering",
                    "communityLayoutAvailable",
                    "libraryLayoutApplied",
                    "malScore",
                    "animeMediaType",
                    "animeStatus",
                ]
                .into_iter()
                .any(title_field_exists),
                root_folder_id: title_field_exists("rootFolderId")
                    || title_field_exists("rootFolderPath"),
                created_by: false,
                created_at: title_field_exists("createdAt"),
                year: title_field_exists("year"),
                overview: title_field_exists("overview"),
                poster: title_field_exists("posterUrl") || title_field_exists("posterSourceUrl"),
                background: title_field_exists("backgroundUrl")
                    || title_field_exists("backgroundSourceUrl"),
                sort_title: title_field_exists("sortTitle"),
                catalog_sort_key: false,
                slug: title_field_exists("slug"),
                imdb_id: title_field_exists("imdbId"),
                runtime_minutes: title_field_exists("runtimeMinutes"),
                popularity: title_field_exists("popularity"),
                content_status: title_field_exists("contentStatus"),
                language: title_field_exists("language"),
                first_aired: title_field_exists("firstAired"),
                network: title_field_exists("network"),
                studio: title_field_exists("studio"),
                country: title_field_exists("country"),
                aliases: title_field_exists("aliases"),
                tagged_aliases: title_field_exists("taggedAliases"),
                metadata_language: title_field_exists("metadataLanguage"),
                metadata_fetched_at: title_field_exists("metadataFetchedAt"),
                min_availability: title_field_exists("minAvailability"),
                digital_release_date: false,
                movie_release_dates: false,
                folder_path: false,
            },
        }
    }
}

pub(crate) fn indexer_error_operation_value(
    operation: scryer_application::IndexerErrorOperation,
) -> IndexerErrorOperationValue {
    match operation {
        scryer_application::IndexerErrorOperation::ConnectionTest => {
            IndexerErrorOperationValue::ConnectionTest
        }
        scryer_application::IndexerErrorOperation::InteractiveSearch => {
            IndexerErrorOperationValue::InteractiveSearch
        }
        scryer_application::IndexerErrorOperation::AutomaticSearch => {
            IndexerErrorOperationValue::AutomaticSearch
        }
        scryer_application::IndexerErrorOperation::RssSync => IndexerErrorOperationValue::RssSync,
        scryer_application::IndexerErrorOperation::IndexerAction => {
            IndexerErrorOperationValue::IndexerAction
        }
        scryer_application::IndexerErrorOperation::ManagementSync => {
            IndexerErrorOperationValue::ManagementSync
        }
        scryer_application::IndexerErrorOperation::CapsRefresh => {
            IndexerErrorOperationValue::CapsRefresh
        }
    }
}

pub(crate) fn indexer_error_classification_value(
    classification: scryer_application::IndexerErrorClassification,
) -> IndexerErrorClassificationValue {
    use scryer_application::IndexerErrorClassification as Value;
    match classification {
        Value::NewznabInvalidApiKey => IndexerErrorClassificationValue::NewznabInvalidApiKey,
        Value::NewznabAccountSuspended => IndexerErrorClassificationValue::NewznabAccountSuspended,
        Value::NewznabInsufficientPrivileges => {
            IndexerErrorClassificationValue::NewznabInsufficientPrivileges
        }
        Value::NewznabRegistrationDenied => {
            IndexerErrorClassificationValue::NewznabRegistrationDenied
        }
        Value::NewznabRegistrationsClosed => {
            IndexerErrorClassificationValue::NewznabRegistrationsClosed
        }
        Value::NewznabInvalidRegistration => {
            IndexerErrorClassificationValue::NewznabInvalidRegistration
        }
        Value::NewznabInvalidRegistrationEmail => {
            IndexerErrorClassificationValue::NewznabInvalidRegistrationEmail
        }
        Value::NewznabRegistrationFailed => {
            IndexerErrorClassificationValue::NewznabRegistrationFailed
        }
        Value::NewznabMissingParameter => IndexerErrorClassificationValue::NewznabMissingParameter,
        Value::NewznabIncorrectParameter => {
            IndexerErrorClassificationValue::NewznabIncorrectParameter
        }
        Value::NewznabNoSuchFunction => IndexerErrorClassificationValue::NewznabNoSuchFunction,
        Value::NewznabFunctionNotAvailable => {
            IndexerErrorClassificationValue::NewznabFunctionNotAvailable
        }
        Value::NewznabNoSuchItem => IndexerErrorClassificationValue::NewznabNoSuchItem,
        Value::NewznabRequestLimitReached => {
            IndexerErrorClassificationValue::NewznabRequestLimitReached
        }
        Value::NewznabDownloadLimitReached => {
            IndexerErrorClassificationValue::NewznabDownloadLimitReached
        }
        Value::NewznabUnknownError => IndexerErrorClassificationValue::NewznabUnknownError,
        Value::NewznabApiDisabled => IndexerErrorClassificationValue::NewznabApiDisabled,
        Value::HttpBadRequest => IndexerErrorClassificationValue::HttpBadRequest,
        Value::HttpUnauthorized => IndexerErrorClassificationValue::HttpUnauthorized,
        Value::HttpForbidden => IndexerErrorClassificationValue::HttpForbidden,
        Value::HttpNotFound => IndexerErrorClassificationValue::HttpNotFound,
        Value::HttpRequestTimeout => IndexerErrorClassificationValue::HttpRequestTimeout,
        Value::HttpRateLimited => IndexerErrorClassificationValue::HttpRateLimited,
        Value::HttpServerError => IndexerErrorClassificationValue::HttpServerError,
        Value::Unknown => IndexerErrorClassificationValue::Unknown,
    }
}

pub(crate) fn from_indexer_error_summary(
    error: scryer_application::IndexerErrorSummary,
) -> IndexerErrorSummaryPayload {
    IndexerErrorSummaryPayload {
        id: ID::from(error.id),
        indexer_id: ID::from(error.indexer_id),
        indexer_name: error.indexer_name,
        operation: indexer_error_operation_value(error.operation),
        occurred_at: error.occurred_at.to_rfc3339(),
        http_status: error.http_status.map(i32::from),
        classification: indexer_error_classification_value(error.classification),
        provider_error_code: error.provider_error_code.map(i32::from),
        message: error.message,
        content_type: error.content_type,
    }
}

pub(crate) fn from_indexer_error_detail(
    detail: scryer_application::IndexerErrorDetail,
) -> IndexerErrorDetailPayload {
    IndexerErrorDetailPayload {
        error: from_indexer_error_summary(detail.summary),
        response: detail.response.map(|response| IndexerErrorResponsePayload {
            status: i32::from(response.status),
            headers: response
                .headers
                .into_iter()
                .map(|header| IndexerErrorHeaderPayload {
                    name: header.name,
                    value: String::from_utf8(header.value.clone()).ok(),
                    value_base64: BASE64.encode_to_string(header.value),
                })
                .collect(),
            body_base64: BASE64.encode_to_string(response.body),
        }),
    }
}

pub(crate) fn gql_secret_instance_kind_query(
    kind: ExternalImportSetupSecretInstanceKind,
) -> ExternalImportConnectionKind {
    match kind {
        ExternalImportSetupSecretInstanceKind::Sonarr => ExternalImportConnectionKind::Sonarr,
        ExternalImportSetupSecretInstanceKind::Radarr => ExternalImportConnectionKind::Radarr,
        ExternalImportSetupSecretInstanceKind::Prowlarr => ExternalImportConnectionKind::Prowlarr,
    }
}

pub(crate) fn api_key_override_payload_query(
    override_entry: ExternalImportSetupSecretOverrideDraft,
) -> ExternalImportSetupApiKeyOverridePayload {
    ExternalImportSetupApiKeyOverridePayload {
        dedup_key: override_entry.dedup_key,
        api_key: override_entry.secret,
    }
}

pub(crate) fn password_override_payload_query(
    override_entry: ExternalImportSetupSecretOverrideDraft,
) -> ExternalImportSetupPasswordOverridePayload {
    ExternalImportSetupPasswordOverridePayload {
        dedup_key: override_entry.dedup_key,
        password: override_entry.secret,
    }
}

pub(crate) fn external_import_setup_secret_draft_payload_query(
    draft: AppExternalImportSetupSecretDraft,
) -> ExternalImportSetupSecretDraftPayload {
    let secrets = draft.secrets;
    ExternalImportSetupSecretDraftPayload {
        instance_api_keys: secrets
            .instance_api_keys
            .into_iter()
            .map(|entry| ExternalImportSetupInstanceApiKeyPayload {
                instance_id: ID::from(entry.instance_id),
                kind: gql_secret_instance_kind_query(entry.kind),
                api_key: entry.api_key,
            })
            .collect(),
        download_client_api_key_overrides: secrets
            .download_client_api_key_overrides
            .into_iter()
            .map(api_key_override_payload_query)
            .collect(),
        download_client_password_overrides: secrets
            .download_client_password_overrides
            .into_iter()
            .map(password_override_payload_query)
            .collect(),
        indexer_api_key_overrides: secrets
            .indexer_api_key_overrides
            .into_iter()
            .map(api_key_override_payload_query)
            .collect(),
        updated_at: draft.updated_at,
    }
}

pub(crate) fn external_import_setup_secret_status_payload_query(
    status: ExternalImportSetupSecretDraftStatus,
) -> ExternalImportSetupSecretDraftStatusPayload {
    ExternalImportSetupSecretDraftStatusPayload {
        has_draft: status.has_draft,
        owned_by_current_user: status.owned_by_current_user,
        updated_at: status.updated_at,
    }
}

pub(crate) fn media_issue_status(
    status: scryer_interface_media::types::MediaIssueStatusValue,
) -> scryer_domain::MediaIssueStatus {
    use scryer_domain::MediaIssueStatus as Status;
    use scryer_interface_media::types::MediaIssueStatusValue as Value;
    match status {
        Value::Pending => Status::Pending,
        Value::Approved => Status::Approved,
        Value::Rejected => Status::Rejected,
        Value::Canceled => Status::Canceled,
    }
}

/// Narrows the items a rename plan returns without touching what it reports.
///
/// `total`, `renamable`, `noop`, `conflicts`, `errors`, and the fingerprint
/// keep describing every file in the plan, so apply still validates the whole
/// plan against the fingerprint the caller previewed. `budget`, when set, is
/// consumed across successive calls so one sample can span several plans.

pub(crate) fn scope_rename_plan_items(
    plan: &mut RenamePlan,
    renamable_only: bool,
    budget: &mut Option<i32>,
) {
    if renamable_only {
        plan.items
            .retain(|item| matches!(item.write_action, RenameWriteAction::Move));
    }
    if let Some(remaining) = budget.as_mut() {
        plan.items.truncate((*remaining).max(0) as usize);
        *remaining = remaining.saturating_sub(i32::try_from(plan.items.len()).unwrap_or(i32::MAX));
    }
}

#[cfg(target_os = "android")]
fn storage_kind_value(kind: android_storage::Kind) -> StorageLocationKindValue {
    match kind {
        android_storage::Kind::OwnFolder => StorageLocationKindValue::OwnFolder,
        android_storage::Kind::Internal => StorageLocationKindValue::Internal,
        android_storage::Kind::Attached => StorageLocationKindValue::Attached,
    }
}

/// Where the folder browser starts on Android. An app there can list neither
/// the top of the filesystem nor the folders above a storage volume, so the
/// app names the volumes and the browser shows them in place of those folders.
#[cfg(any(target_os = "android", all(test, unix)))]
mod android_storage {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};

    /// Set by the app: absolute folders joined with `:`.
    #[cfg_attr(test, allow(dead_code))]
    pub(super) const ENVIRONMENT: &str = "SCRYER_ANDROID_STORAGE_ROOTS";

    /// The folder every volume mounts under.
    #[cfg_attr(test, allow(dead_code))]
    pub(super) const MOUNTS: &str = "/storage";

    /// Far more volumes than a device mounts; the rest of a longer list is ignored.
    const MAX_ROOTS: usize = 64;

    /// Mount-folder entries that are the system's own, not volumes.
    const NOT_VOLUMES: [&str; 2] = ["emulated", "self"];

    /// What a starting point is, which decides how a screen describes it.
    #[cfg_attr(test, allow(dead_code))]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum Kind {
        /// A folder inside the built-in storage that the system keeps for one app.
        OwnFolder,
        /// The built-in shared storage of one user of the device.
        Internal,
        /// Any other volume: a drive, a card or a mounted share.
        Attached,
    }

    /// The folder the built-in storage of every user is under.
    const BUILT_IN: &str = "/storage/emulated";

    /// A starting point's kind, read from where it lies: the built-in storage
    /// is `/storage/emulated/<user>`, and an app's own folder is inside it.
    #[cfg_attr(test, allow(dead_code))]
    pub(super) fn kind_of(root: &Path) -> Kind {
        match root.strip_prefix(BUILT_IN) {
            Ok(inside) => match inside.components().count() {
                0 | 1 => Kind::Internal,
                _ => Kind::OwnFolder,
            },
            Err(_) => Kind::Attached,
        }
    }

    pub(super) fn roots_from(value: &OsStr) -> Vec<PathBuf> {
        value
            .as_bytes()
            .split(|byte| *byte == b':')
            .map(|part| PathBuf::from(OsStr::from_bytes(part)))
            .filter(|root| root.is_absolute() && root.parent().is_some())
            .take(MAX_ROOTS)
            .collect()
    }

    /// True for a folder that holds a root and is neither a root nor inside one.
    pub(super) fn is_above_a_root(path: &Path, roots: &[PathBuf]) -> bool {
        !roots.iter().any(|root| path.starts_with(root))
            && roots.iter().any(|root| root.starts_with(path))
    }

    /// The named roots in their order, then each mounted volume not among them.
    pub(super) fn starting_points(roots: Vec<PathBuf>, mounted: Vec<PathBuf>) -> Vec<PathBuf> {
        let mut extra: Vec<PathBuf> = mounted
            .into_iter()
            .filter(|volume| {
                volume.file_name().is_some_and(|name| {
                    !NOT_VOLUMES.iter().any(|system| name == OsStr::new(system))
                }) && !roots.contains(volume)
            })
            .collect();
        extra.sort();
        extra.dedup();
        let mut points = roots;
        points.extend(extra.into_iter().take(MAX_ROOTS));
        points
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn paths(values: &[&str]) -> Vec<PathBuf> {
            values.iter().map(PathBuf::from).collect()
        }

        #[test]
        fn roots_are_the_absolute_folders_in_the_list() {
            let roots = roots_from(OsStr::new(
                "/storage/emulated/0/Android/media/app:/storage/emulated/0::relative:/:/storage/1A2B-3C4D",
            ));
            assert_eq!(
                roots,
                paths(&[
                    "/storage/emulated/0/Android/media/app",
                    "/storage/emulated/0",
                    "/storage/1A2B-3C4D",
                ])
            );
            assert!(roots_from(OsStr::new("")).is_empty());
        }

        #[test]
        fn a_starting_point_is_typed_by_where_it_lies() {
            for (root, kind) in [
                ("/storage/emulated/0", Kind::Internal),
                ("/storage/emulated/10", Kind::Internal),
                ("/storage/emulated/0/Android/media/app", Kind::OwnFolder),
                ("/storage/1A2B-3C4D", Kind::Attached),
                ("/storage/NAS/Media", Kind::Attached),
                ("/mnt/media_rw/1A2B-3C4D", Kind::Attached),
                // A name that only starts like the built-in folder is another volume.
                ("/storage/emulated-card", Kind::Attached),
            ] {
                assert_eq!(kind_of(Path::new(root)), kind, "{root}");
            }
        }

        #[test]
        fn only_folders_above_a_root_are_replaced() {
            let roots = paths(&["/storage/emulated/0", "/storage/1A2B-3C4D"]);
            for above in ["/", "/storage", "/storage/emulated"] {
                assert!(is_above_a_root(Path::new(above), &roots), "{above}");
            }
            for listed in [
                "/storage/emulated/0",
                "/storage/emulated/0/Movies",
                "/storage/1A2B-3C4D",
                "/storage/emul",
                "/data",
            ] {
                assert!(!is_above_a_root(Path::new(listed), &roots), "{listed}");
            }
            assert!(!is_above_a_root(Path::new("/"), &[]));

            // A root inside another root does not hide the outer one's folders.
            let nested = paths(&[
                "/storage/emulated/0/Android/media/app",
                "/storage/emulated/0",
            ]);
            assert!(is_above_a_root(Path::new("/storage/emulated"), &nested));
            for listed in [
                "/storage/emulated/0",
                "/storage/emulated/0/Android",
                "/storage/emulated/0/Android/media",
                "/storage/emulated/0/Android/media/app",
            ] {
                assert!(!is_above_a_root(Path::new(listed), &nested), "{listed}");
            }
        }

        #[test]
        fn mounted_volumes_follow_the_named_roots_once() {
            let points = starting_points(
                paths(&["/storage/emulated/0", "/storage/1A2B-3C4D"]),
                paths(&[
                    "/storage/self",
                    "/storage/NAS",
                    "/storage/emulated",
                    "/storage/1A2B-3C4D",
                    "/storage/5E6F-7081",
                ]),
            );
            assert_eq!(
                points,
                paths(&[
                    "/storage/emulated/0",
                    "/storage/1A2B-3C4D",
                    "/storage/5E6F-7081",
                    "/storage/NAS",
                ])
            );
        }
    }
}
