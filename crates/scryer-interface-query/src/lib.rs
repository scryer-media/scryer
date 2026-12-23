#![recursion_limit = "256"]

use async_graphql::{
    Context, Enum, ID, MaybeUndefined, MergedObject, Object, Result as GqlResult, SimpleObject,
};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};

use chrono::{DateTime, Utc};
use scryer_application::{
    AppError, ExternalImportArrSourceKind as AppArrSourceKind, ExternalImportMonitorWarmupStatus,
    ExternalImportSetupSecretDraft as AppExternalImportSetupSecretDraft,
    ExternalImportSetupSecretDraftStatus, ExternalImportSetupSecretInstanceKind,
    ExternalImportSetupSecretOverrideDraft, ImageProxyKind, ImageProxyOwnerType, JwtSessionScope,
    OAuthAuthorizationSource, RenamePlan, RenameWriteAction, RulePackRegistryEntry,
    RuntimePathStyle, SCRYER_VERSION, SortDirection, TitleCatalogSort, TitleCatalogSortKey,
    TitleHistoryFilter, is_supported_title_history_event_type, supported_title_history_event_types,
};
use scryer_domain::{AppPermission, RulePackInstallation, RuleSet, TitleHistoryEventType};
use scryer_interface_metadata::MetadataQueries;
use scryer_interface_settings::SettingsQueries;
use std::{collections::HashMap, path::Path};

mod lists;
mod overlays;

use scryer_interface_core as context;
use scryer_interface_core::{
    actor_from_ctx, actor_has_app_permission, app_from_ctx,
    application_upgrade_assessment_from_ctx, current_user_from_ctx, mfa_verification_from_ctx,
    require_app_permission, require_config_app_permission, to_gql_error,
};
use scryer_interface_media::mappers;
use scryer_interface_media::mappers::title_catalog_filter::{
    self, normalize_catalog_filter_values, title_catalog_filter_from_input,
};
use scryer_interface_media::mappers::{
    ExplanationSelection, catalog_discovery_query_from_input,
    discovery_home_filter_options_query_from_input, discovery_home_query_from_input,
    discovery_item_detail_query_from_input, discovery_items_query_from_input,
    discovery_neighbors_query_from_input, from_active_import_stream, from_activity_event,
    from_application_upgrade_status, from_backup_info, from_catalog_discovery,
    from_change_title_folder_preview, from_collection, from_dashboard_activity_stats,
    from_delete_episode_files_preview, from_delete_preview, from_delete_titles_preview,
    from_discovery_home, from_discovery_home_cards, from_discovery_home_filter_options,
    from_discovery_item, from_discovery_items_result, from_discovery_neighbors, from_domain_event,
    from_download_queue_item, from_episode, from_external_import_monitor_warmup_progress,
    from_job_definition, from_job_run, from_library, from_library_graph, from_library_scan_session,
    from_library_settings, from_linked_account, from_location_operation,
    from_location_operation_asset_listing, from_location_retry_selection, from_media_rename_plan,
    from_media_request, from_media_request_counts, from_pending_import_connection,
    from_pending_import_counts, from_pending_release, from_provider_type, from_root_move_preview,
    from_root_scope_preview, from_runtime_path_style, from_smg_scryer_update_notice,
    from_smg_version_compatibility_notice, from_storage_root_usage, from_system_health, from_title,
    from_title_acquisition_diagnostics_selecting, from_title_history_page,
    from_title_release_blocklist_entry, from_user_with_auth_factor_status,
    from_wanted_item_selecting, from_wanted_scope_view_selecting, library_graph_query_from_input,
    location_destination_into_application, location_execution_mode_into_application,
    name_history_quality_profiles, root_scope_destination,
};
use scryer_interface_media::types::*;

fn from_metadata_search_item(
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
/// sorted by lowercased name. Links are not followed into. Blocking.
fn browse_path_entries(
    path: &str,
    include_files: bool,
    #[cfg_attr(not(target_os = "android"), allow(unused_variables))] with_space: bool,
) -> Result<Vec<DirectoryEntryPayload>, AppError> {
    use scryer_application::disk::{Disk, EntryKind};
    if !Path::new(path).is_absolute() {
        return Err(AppError::validation_refused(
            scryer_interface_core::refusal::INTERFACE_BROWSE_PATH_NOT_ABSOLUTE,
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
                    available_bytes: space.map(|(available, _)| available),
                    total_bytes: space.map(|(_, total)| total),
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
#[cfg(any(target_os = "android", test))]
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

#[cfg(test)]
// disk-guard: test, example and build-script code may call the filesystem directly.
#[allow(clippy::disallowed_methods)]
mod browse_path_tests {
    use super::browse_path_entries;

    #[tokio::test]
    async fn browse_path_entries_lists_sorted_visible_entries_off_the_runtime() {
        let root = std::env::temp_dir().join(format!(
            "scryer_browse_path_{}",
            chrono::Utc::now().timestamp_micros()
        ));
        for dir in ["Emberfall", "ashgrove", "Cinderwake", ".hidden"] {
            std::fs::create_dir_all(root.join(dir)).expect("create dir");
        }
        std::fs::write(root.join("Notes.txt"), b"x").expect("write file");
        let path = root.to_string_lossy().into_owned();

        let directories = {
            let path = path.clone();
            tokio::task::spawn_blocking(move || browse_path_entries(&path, false, false))
                .await
                .expect("join")
                .expect("list directories")
        };
        let names: Vec<_> = directories
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert_eq!(names, ["ashgrove", "Cinderwake", "Emberfall"]);
        assert!(directories.iter().all(|entry| entry.is_directory));

        let with_files = browse_path_entries(&path, true, false).expect("list with files");
        let names: Vec<_> = with_files.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, ["ashgrove", "Cinderwake", "Emberfall", "Notes.txt"]);
        assert!(!with_files[3].is_directory);

        let file_path = root.join("Notes.txt").to_string_lossy().into_owned();
        assert!(browse_path_entries(&file_path, false, false).is_err());
        assert!(browse_path_entries("relative/path", false, false).is_err());

        let _ = std::fs::remove_dir_all(root);
    }
}

fn browse_path_error(path: &str, error: &scryer_application::disk::DiskError) -> AppError {
    use scryer_application::disk::reason;
    use scryer_interface_core::refusal;
    let (reason, message) = match error.reason() {
        reason::DISK_PATH_MISSING => (
            refusal::INTERFACE_BROWSE_DIRECTORY_MISSING,
            format!("Directory does not exist: {path}"),
        ),
        reason::DISK_PERMISSION_DENIED => (
            refusal::INTERFACE_BROWSE_DIRECTORY_UNREADABLE,
            format!("Directory is not readable: {path}"),
        ),
        reason::DISK_WRONG_KIND => (
            refusal::INTERFACE_BROWSE_PATH_NOT_DIRECTORY,
            format!("Path is not a directory: {path}"),
        ),
        _ => (
            refusal::INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE,
            format!("Directory cannot be opened: {path}"),
        ),
    };
    AppError::validation_refused(reason, message)
}

async fn require_library_settings_permission(ctx: &Context<'_>) -> GqlResult<()> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    app.require_library_settings_read_permission(&actor)
        .await
        .map_err(to_gql_error)
}

fn supported_title_history_values_message() -> String {
    supported_title_history_event_types()
        .iter()
        .map(TitleHistoryEventType::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

fn parse_required_datetime(value: &str, field: &str) -> Result<DateTime<Utc>, AppError> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| {
            AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_TIMESTAMP_INVALID,
                format!("invalid {field} timestamp: {error}"),
            )
        })
}

fn from_tracked_rule_pack(
    installation: RulePackInstallation,
    available: Option<RulePackRegistryEntry>,
    auto_update_available: bool,
    rule_sets: &HashMap<String, RuleSet>,
) -> TrackedRulePackPayload {
    TrackedRulePackPayload {
        pack_id: installation.pack_id,
        name: installation.name,
        version: installation.version,
        digest: installation.digest,
        customizable: installation.customizable,
        revision: installation.revision.into(),
        auto_update: installation.auto_update,
        available_version: available.map(|candidate| candidate.version),
        auto_update_available,
        last_error: installation.last_error,
        last_updated: installation.last_updated,
        members: installation
            .members
            .into_iter()
            .map(|member| {
                let rule_set = rule_sets.get(&member.rule_set_id);
                TrackedRulePackMemberPayload {
                    template_id: member.template_id,
                    rule_set_id: ID::from(member.rule_set_id),
                    removed: member.removed,
                    enabled: rule_set.map(|rule_set| rule_set.enabled),
                    priority: rule_set.map(|rule_set| rule_set.priority),
                    name: rule_set.map(|rule_set| rule_set.name.clone()),
                    description: rule_set.map(|rule_set| rule_set.description.clone()),
                    applied_facets: rule_set.map_or_default(|rule_set| {
                        rule_set
                            .applied_facets
                            .iter()
                            .map(|facet| facet.as_str().to_string())
                            .collect()
                    }),
                    facet_scope: rule_set.map_or_default(|rule_set| {
                        rule_set
                            .facet_scope
                            .iter()
                            .cloned()
                            .map(MediaFacetValue::from_domain)
                            .collect()
                    }),
                    managed_tag_filter: rule_set
                        .and_then(|rule_set| rule_set.managed_tag_filter.clone()),
                    tag_filter_supported: rule_set.is_some_and(|rule_set| {
                        scryer_application::reads_configured_tags(&rule_set.rego_source)
                    }),
                }
            })
            .collect(),
    }
}

fn parse_supported_title_history_event_types(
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
                scryer_interface_core::refusal::INTERFACE_HISTORY_EVENT_TYPE_INVALID,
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

const TITLE_CATALOG_PAGE_SIZE: usize = 300;
const JOB_RUNS_MAX_LIMIT: i32 = 500;
/// Lifecycle candidate and evaluation-run lists, like lifecycle action
/// runs: an omitted or non-positive limit returns 50, and larger requests are
/// capped at 200.
const LIFECYCLE_LIST_DEFAULT_LIMIT: i32 = 50;
const LIFECYCLE_LIST_MAX_LIMIT: i32 = 200;

fn lifecycle_list_limit(limit: Option<i32>) -> usize {
    limit
        .filter(|limit| *limit > 0)
        .unwrap_or(LIFECYCLE_LIST_DEFAULT_LIMIT)
        .min(LIFECYCLE_LIST_MAX_LIMIT) as usize
}

fn title_catalog_page_limit(limit: Option<i32>) -> usize {
    limit
        .unwrap_or(TITLE_CATALOG_PAGE_SIZE as i32)
        .clamp(1, 10_000) as usize
}

#[test]
fn catalog_bulk_page_limit_preserves_default_and_bounds_explicit_requests() {
    assert_eq!(title_catalog_page_limit(None), 300);
    assert_eq!(title_catalog_page_limit(Some(10_000)), 10_000);
    assert_eq!(title_catalog_page_limit(Some(i32::MAX)), 10_000);
    assert_eq!(title_catalog_page_limit(Some(0)), 1);
    assert_eq!(title_catalog_page_limit(Some(-1)), 1);
}

#[test]
fn lifecycle_list_limit_defaults_and_caps_like_action_runs() {
    assert_eq!(lifecycle_list_limit(None), 50);
    assert_eq!(lifecycle_list_limit(Some(0)), 50);
    assert_eq!(lifecycle_list_limit(Some(-3)), 50);
    // The web asks for 25 runs and 200 candidates.
    assert_eq!(lifecycle_list_limit(Some(25)), 25);
    assert_eq!(lifecycle_list_limit(Some(200)), 200);
    assert_eq!(lifecycle_list_limit(Some(i32::MAX)), 200);
}

fn title_catalog_page_offset(offset: Option<i32>) -> usize {
    offset.unwrap_or(0).max(0) as usize
}

fn title_catalog_sort_from_input(sort: Option<TitleCatalogSortInput>) -> TitleCatalogSort {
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

fn wanted_item_types(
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

fn usize_to_i32_saturating(value: usize) -> i32 {
    value.min(i32::MAX as usize) as i32
}

fn optional_ids_to_strings(ids: Option<Vec<ID>>) -> Option<Vec<String>> {
    ids.map(|ids| ids.into_iter().map(String::from).collect())
}

/// Project a page of media requests together with the policy detail that lives
/// in other tables — the decision trace and the lifecycle claim holding the
/// title.
///
/// The facts are loaded for the whole page in one call rather than per row, and
/// a failure to load them degrades to requests without policy detail: a request
/// list that errors because a trace row could not be read is strictly worse than
/// one that shows the requests.
async fn media_requests_with_policy(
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

fn from_download_history_page(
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

fn from_download_queue_page(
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

fn from_download_import_page(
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

fn wanted_kind_to_application(value: WantedKindValue) -> scryer_application::WantedKind {
    match value {
        WantedKindValue::Missing => scryer_application::WantedKind::Missing,
        WantedKindValue::CutoffUpgrade => scryer_application::WantedKind::CutoffUpgrade,
        WantedKindValue::AwaitingAvailability => {
            scryer_application::WantedKind::AwaitingAvailability
        }
    }
}

fn from_acquisition_search_job_view(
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
                result.parsed_release_metadata =
                    Some(scryer_application::parse_release_metadata(&result.title));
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
            unroutable_results: indexer
                .unroutable_results
                .into_iter()
                .map(
                    |(reason, count)| InteractiveReleaseSearchUnroutableResultsPayload {
                        reason: reason.to_string(),
                        count: i32::try_from(count).unwrap_or(i32::MAX),
                    },
                )
                .collect(),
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

fn from_cutoff_unmet_item(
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

fn convergence_state_to_value(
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
struct TitlePayloadSelection {
    include_external_ids: bool,
    row: scryer_application::TitleRowProjection,
}

impl TitlePayloadSelection {
    fn from_ctx(ctx: &Context<'_>) -> Self {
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

#[derive(Default)]
struct CatalogQueries;

#[derive(Default)]
struct ActivityQueries;

#[derive(Default)]
struct JobAndDownloadQueries;

#[derive(Default)]
struct SystemQueries;

#[derive(Default)]
struct AcquisitionQueries;

#[derive(Default)]
struct ExternalImportQueries;

#[derive(Default)]
struct UtilityQueries;

#[derive(Default)]
struct AccountQueries;

#[derive(Default)]
struct IndexerErrorQueries;

/// Identifies the indexer operation that produced a persisted HTTP error.
#[derive(Clone, Copy, Enum, Eq, PartialEq)]
enum IndexerErrorOperationValue {
    /// Connection validation against the configured indexer.
    ConnectionTest,
    /// An operator-initiated release search.
    InteractiveSearch,
    /// A scheduled or automated release search.
    AutomaticSearch,
    /// A periodic RSS synchronization.
    RssSync,
    /// A plugin-defined indexer action.
    IndexerAction,
    /// Synchronization with an indexer management service.
    ManagementSync,
    /// Refreshing a managed indexer's capabilities document.
    CapsRefresh,
}

/// A normalized, safe classification for an indexer HTTP error.
#[derive(Clone, Copy, Enum, Eq, PartialEq)]
enum IndexerErrorClassificationValue {
    /// Newznab reported an invalid API key.
    NewznabInvalidApiKey,
    /// Newznab reported a suspended account.
    NewznabAccountSuspended,
    /// Newznab reported insufficient account privileges.
    NewznabInsufficientPrivileges,
    /// Newznab denied registration.
    NewznabRegistrationDenied,
    /// Newznab has closed registrations.
    NewznabRegistrationsClosed,
    /// Newznab rejected registration data.
    NewznabInvalidRegistration,
    /// Newznab rejected the registration email address.
    NewznabInvalidRegistrationEmail,
    /// Newznab registration failed.
    NewznabRegistrationFailed,
    /// Newznab reported a missing request parameter.
    NewznabMissingParameter,
    /// Newznab reported an incorrect request parameter.
    NewznabIncorrectParameter,
    /// Newznab reported an unsupported function.
    NewznabNoSuchFunction,
    /// Newznab reported a function that is unavailable.
    NewznabFunctionNotAvailable,
    /// Newznab reported that no matching item exists.
    NewznabNoSuchItem,
    /// Newznab reported that the request limit was reached.
    NewznabRequestLimitReached,
    /// Newznab reported that the download limit was reached.
    NewznabDownloadLimitReached,
    /// Newznab reported its generic unknown error.
    NewznabUnknownError,
    /// Newznab reported that its API is disabled.
    NewznabApiDisabled,
    /// The server rejected the request as invalid.
    HttpBadRequest,
    /// The server rejected authentication.
    HttpUnauthorized,
    /// The server forbade access to the resource.
    HttpForbidden,
    /// The requested endpoint was not found.
    HttpNotFound,
    /// The server timed out the request.
    HttpRequestTimeout,
    /// The server rate limited the request.
    HttpRateLimited,
    /// The server returned a 5xx response.
    HttpServerError,
    /// The accepted response did not match a known error shape.
    Unknown,
}

/// List-safe metadata for a persisted indexer error.
#[derive(SimpleObject)]
struct IndexerErrorSummaryPayload {
    /// Stable error-event identifier.
    id: ID,
    /// Configured indexer identifier captured with the event.
    indexer_id: ID,
    /// Indexer name captured when the event occurred.
    indexer_name: String,
    /// Operation that received the failed response.
    operation: IndexerErrorOperationValue,
    /// RFC 3339 time at which the response was accepted.
    occurred_at: String,
    /// HTTP response status code, when the upstream returned a response.
    http_status: Option<i32>,
    /// Safe error classification derived from the response.
    classification: IndexerErrorClassificationValue,
    /// Newznab provider code when a known Newznab error was recognized.
    provider_error_code: Option<i32>,
    /// Canonical safe error message that excludes response-body text.
    message: String,
    /// Response Content-Type header when it was valid UTF-8.
    content_type: Option<String>,
}

/// One raw response header retained for privileged diagnostics.
#[derive(SimpleObject)]
struct IndexerErrorHeaderPayload {
    /// Original response header name.
    name: String,
    /// Raw header value encoded as base64.
    value_base64: String,
    /// Raw header value when it is valid UTF-8.
    value: Option<String>,
}

/// Complete persisted HTTP response retained for privileged diagnostics.
#[derive(SimpleObject)]
struct IndexerErrorResponsePayload {
    /// Original HTTP status code.
    status: i32,
    /// Repeated raw response headers in their retained order.
    headers: Vec<IndexerErrorHeaderPayload>,
    /// Raw response body encoded as base64.
    body_base64: String,
}

/// A persisted error event and, when available, its complete HTTP response.
#[derive(SimpleObject)]
struct IndexerErrorDetailPayload {
    /// List-safe metadata for the error event.
    error: IndexerErrorSummaryPayload,
    /// Complete response data when the upstream returned one.
    response: Option<IndexerErrorResponsePayload>,
}

/// A newest-first page of persisted indexer errors.
#[derive(SimpleObject)]
struct IndexerErrorConnectionPayload {
    /// Error events in newest-first order.
    items: Vec<IndexerErrorSummaryPayload>,
    /// Cursor for the following page, or null at the end of the result set.
    next_cursor: Option<String>,
}

#[derive(MergedObject, Default)]
/// Read-only GraphQL query root for authenticated HTTP requests.
pub struct QueryRoot(
    scryer_interface_system::BackupQueries,
    CatalogQueries,
    ActivityQueries,
    JobAndDownloadQueries,
    SettingsQueries,
    scryer_interface_settings::IndexerClientQueries,
    scryer_interface_settings::WeaverLinkQueries,
    scryer_interface_settings::TranscodeProfileQueries,
    scryer_interface_settings::TranscodeWorkerQueries,
    scryer_interface_settings::TranscodeJobQueries,
    scryer_interface_settings::TranscodeExecutorQueries,
    scryer_interface_settings::NetworkShareQueries,
    scryer_interface_settings::SingleSignOnQueries,
    SystemQueries,
    AcquisitionQueries,
    ExternalImportQueries,
    MetadataQueries,
    UtilityQueries,
    AccountQueries,
    IndexerErrorQueries,
    lists::ListQueries,
    overlays::OverlayQueries,
);

fn indexer_error_operation_value(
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

fn indexer_error_classification_value(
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

fn from_indexer_error_summary(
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

fn from_indexer_error_detail(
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
                    value_base64: BASE64.encode(header.value),
                })
                .collect(),
            body_base64: BASE64.encode(response.body),
        }),
    }
}

#[Object]
impl IndexerErrorQueries {
    /// List persisted indexer HTTP errors; requires system-settings management permission.
    async fn indexer_errors(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Restrict results to one configured indexer.")] indexer_id: Option<ID>,
        #[graphql(
            default = 50,
            desc = "Requested page size from 1 through 100; defaults to 50."
        )]
        first: Option<i32>,
        #[graphql(desc = "Opaque cursor returned by a prior indexerErrors page.")] after: Option<
            String,
        >,
    ) -> GqlResult<IndexerErrorConnectionPayload> {
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let first = first.unwrap_or(50);
        if !(1..=100).contains(&first) {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_INDEXER_ERROR_LIMIT_INVALID,
                "indexerErrors.first must be between 1 and 100",
            )));
        }
        let app = app_from_ctx(ctx)?;
        let indexer_id = indexer_id.map(|id| id.to_string());
        let page = app
            .list_indexer_errors(indexer_id.as_deref(), first as usize, after.as_deref())
            .await
            .map_err(to_gql_error)?;
        Ok(IndexerErrorConnectionPayload {
            items: page
                .items
                .into_iter()
                .map(from_indexer_error_summary)
                .collect(),
            next_cursor: page.next_cursor,
        })
    }

    /// Return one complete persisted indexer HTTP response; requires system-settings management permission.
    async fn indexer_error(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Stable persisted error-event identifier.")] id: ID,
    ) -> GqlResult<Option<IndexerErrorDetailPayload>> {
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        app.indexer_error_detail(id.as_str())
            .await
            .map_err(to_gql_error)
            .map(|detail| detail.map(from_indexer_error_detail))
    }
}

#[cfg(test)]
mod indexer_error_payload_tests {
    use super::*;

    #[test]
    fn detail_payload_base64_encodes_binary_response_and_only_decodes_utf8_headers() {
        let occurred_at = chrono::Utc::now();
        let payload = from_indexer_error_detail(scryer_application::IndexerErrorDetail {
            summary: scryer_application::IndexerErrorSummary {
                id: "error-1".to_string(),
                indexer_id: "indexer-1".to_string(),
                indexer_name: "Test indexer".to_string(),
                operation: scryer_application::IndexerErrorOperation::InteractiveSearch,
                http_status: Some(500),
                classification: scryer_application::IndexerErrorClassification::HttpServerError,
                provider_error_code: None,
                message: "Indexer server error".to_string(),
                content_type: Some("application/octet-stream".to_string()),
                occurred_at,
            },
            response: Some(scryer_application::CapturedIndexerHttpResponse {
                status: 500,
                headers: vec![
                    scryer_application::CapturedIndexerHttpHeader {
                        name: "x-text".to_string(),
                        value: b"visible".to_vec(),
                    },
                    scryer_application::CapturedIndexerHttpHeader {
                        name: "x-binary".to_string(),
                        value: vec![255],
                    },
                ],
                body: vec![255, 0],
            }),
        });

        assert_eq!(payload.error.id.as_str(), "error-1");
        let response = payload.response.expect("captured response");
        assert_eq!(response.status, 500);
        assert_eq!(response.body_base64, "/wA=");
        assert_eq!(response.headers[0].value.as_deref(), Some("visible"));
        assert_eq!(response.headers[0].value_base64, "dmlzaWJsZQ==");
        assert_eq!(response.headers[1].value, None);
        assert_eq!(response.headers[1].value_base64, "/w==");
    }

    #[test]
    fn detail_payload_preserves_transport_errors_without_an_http_response() {
        let payload = from_indexer_error_detail(scryer_application::IndexerErrorDetail {
            summary: scryer_application::IndexerErrorSummary {
                id: "error-transport".to_string(),
                indexer_id: "indexer-1".to_string(),
                indexer_name: "Test indexer".to_string(),
                operation: scryer_application::IndexerErrorOperation::AutomaticSearch,
                http_status: None,
                classification: scryer_application::IndexerErrorClassification::HttpRequestTimeout,
                provider_error_code: None,
                message: "Indexer search timed out".to_string(),
                content_type: None,
                occurred_at: chrono::Utc::now(),
            },
            response: None,
        });

        assert_eq!(payload.error.http_status, None);
        assert!(payload.response.is_none());
    }
}

fn gql_secret_instance_kind_query(
    kind: ExternalImportSetupSecretInstanceKind,
) -> ExternalImportConnectionKind {
    match kind {
        ExternalImportSetupSecretInstanceKind::Sonarr => ExternalImportConnectionKind::Sonarr,
        ExternalImportSetupSecretInstanceKind::Radarr => ExternalImportConnectionKind::Radarr,
        ExternalImportSetupSecretInstanceKind::Prowlarr => ExternalImportConnectionKind::Prowlarr,
    }
}

fn api_key_override_payload_query(
    override_entry: ExternalImportSetupSecretOverrideDraft,
) -> ExternalImportSetupApiKeyOverridePayload {
    ExternalImportSetupApiKeyOverridePayload {
        dedup_key: override_entry.dedup_key,
        api_key: override_entry.secret,
    }
}

fn password_override_payload_query(
    override_entry: ExternalImportSetupSecretOverrideDraft,
) -> ExternalImportSetupPasswordOverridePayload {
    ExternalImportSetupPasswordOverridePayload {
        dedup_key: override_entry.dedup_key,
        password: override_entry.secret,
    }
}

fn external_import_setup_secret_draft_payload_query(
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

fn external_import_setup_secret_status_payload_query(
    status: ExternalImportSetupSecretDraftStatus,
) -> ExternalImportSetupSecretDraftStatusPayload {
    ExternalImportSetupSecretDraftStatusPayload {
        has_draft: status.has_draft,
        owned_by_current_user: status.owned_by_current_user,
        updated_at: status.updated_at,
    }
}

#[Object]
impl ExternalImportQueries {
    /// Read the caller-visible external import setup secret draft; requires system-settings management permission.
    async fn external_import_setup_secret_draft(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<ExternalImportSetupSecretDraftPayload>> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        app.get_external_import_setup_secret_draft(&actor)
            .await
            .map(|draft| draft.map(external_import_setup_secret_draft_payload_query))
            .map_err(to_gql_error)
    }

    /// Read one of the caller's external rule imports and its per-item report; requires the permission its source needs to start, catalog-settings management for Sonarr or Radarr and system-settings management for Maintainerr.
    async fn external_rule_import_status(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Rule import job run identity.")] run_id: ID,
    ) -> GqlResult<ExternalRuleImportStatusPayload> {
        // The run's source decides the permission; the application checks it
        // once the run is read.
        let permission =
            if actor_has_app_permission(ctx, AppPermission::ManageCatalogSettings).await? {
                AppPermission::ManageCatalogSettings
            } else {
                AppPermission::ManageSystemSettings
            };
        let actor = require_config_app_permission(ctx, permission).await?;
        let app = app_from_ctx(ctx)?;
        app.rule_import_status(&actor, run_id.as_str())
            .await
            .map(|(run, progress)| {
                scryer_interface_media::mappers::from_rule_import_status(run, progress)
            })
            .map_err(to_gql_error)
    }

    /// Report whether an external import setup secret draft exists and whether the caller owns it.
    async fn external_import_setup_secret_draft_status(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<ExternalImportSetupSecretDraftStatusPayload> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        app.external_import_setup_secret_draft_status(&actor)
            .await
            .map(external_import_setup_secret_status_payload_query)
            .map_err(to_gql_error)
    }
}

#[Object]
impl AccountQueries {
    /// List linked external accounts visible to the caller, optionally restricted to a user ID.
    async fn linked_accounts(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "User ID filter; omitted lists accounts visible to the caller."
        )]
        user_id: Option<ID>,
    ) -> GqlResult<Vec<LinkedAccountPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let user_id = user_id.map(String::from);
        app.list_linked_accounts(&actor, user_id.as_deref())
            .await
            .map(|accounts| accounts.into_iter().map(from_linked_account).collect())
            .map_err(to_gql_error)
    }

    /// List external account invitations visible to the caller.
    async fn external_account_invites(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<LinkedAccountPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_external_account_invites(&actor)
            .await
            .map(|accounts| accounts.into_iter().map(from_linked_account).collect())
            .map_err(to_gql_error)
    }
}

#[allow(clippy::too_many_arguments)]
#[Object]
impl CatalogQueries {
    /// List a permission-filtered title catalog page with optional facet, filter, search, sort, and pagination controls.
    async fn titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Restrict results to one media facet; omitted includes all facets visible to the caller."
        )]
        facet: Option<MediaFacetValue>,
        #[graphql(
            desc = "Restrict results to these library IDs; omitted or empty uses all libraries visible to the caller."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(desc = "Optional title search text; omitted applies no text filter.")]
        query: Option<String>,
        #[graphql(
            desc = "Optional catalog filters for monitoring, content status, roots, tags, year, and rating."
        )]
        filter: Option<TitleCatalogFilterInput>,
        #[graphql(desc = "Optional sort key and direction; omitted uses the application default.")]
        sort: Option<TitleCatalogSortInput>,
        #[graphql(
            desc = "Requested page size; defaults to 300 and is clamped to 1 through 10000."
        )]
        limit: Option<i32>,
        #[graphql(
            desc = "Zero-based page offset; defaults to 0 and negative values are treated as 0."
        )]
        offset: Option<i32>,
    ) -> GqlResult<TitleCatalogPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selection = TitlePayloadSelection::from_ctx(ctx);
        let lookahead = ctx.look_ahead();
        let catalog_filter = title_catalog_filter_from_input(
            filter,
            scryer_interface_core::refusal::INTERFACE_CATALOG_FILTER_BLANK,
        )
        .map_err(to_gql_error)?;
        let filter_counts_lookahead = lookahead.field("filterCounts");
        let aggregates = scryer_application::TitleCatalogAggregates {
            total_count: lookahead.field("totalCount").exists(),
            filter_counts: filter_counts_lookahead.exists(),
            file_state_counts: ["missing", "partial", "complete", "needsAttention"]
                .iter()
                .any(|field| filter_counts_lookahead.field(field).exists()),
            managed_bytes: lookahead.field("managedBytes").exists(),
        };
        let page_limit = if lookahead.field("items").exists() || lookahead.field("hasMore").exists()
        {
            title_catalog_page_limit(limit)
        } else {
            0
        };
        let page = app
            .list_titles(
                &actor,
                facet.map(MediaFacetValue::into_domain),
                optional_ids_to_strings(library_ids),
                query,
                catalog_filter,
                title_catalog_sort_from_input(sort),
                page_limit,
                title_catalog_page_offset(offset),
                scryer_application::TitleListProjection {
                    include_external_ids: selection.include_external_ids,
                    row: selection.row,
                    include_canonical_tags: lookahead
                        .field("items")
                        .field("canonicalTags")
                        .exists(),
                },
                aggregates,
            )
            .await
            .map_err(to_gql_error)?;
        let has_more = page.has_more;
        let total_count = page.total_count;
        let filter_counts = page.filter_counts.clone();
        let managed_bytes = page.managed_bytes;
        let items = page
            .items
            .into_iter()
            .map(|title| {
                scryer_interface_media::mappers::from_title_projected(&app, title, selection.row)
            })
            .collect();

        Ok(TitleCatalogPayload {
            items,
            has_more,
            total_count: usize_to_i32_saturating(total_count),
            filter_counts: TitleCatalogFilterCountsPayload {
                all: usize_to_i32_saturating(filter_counts.all),
                monitored: usize_to_i32_saturating(filter_counts.monitored),
                unmonitored: usize_to_i32_saturating(filter_counts.unmonitored),
                continuing: usize_to_i32_saturating(filter_counts.continuing),
                ended: usize_to_i32_saturating(filter_counts.ended),
                missing: usize_to_i32_saturating(filter_counts.missing),
                partial: usize_to_i32_saturating(filter_counts.partial),
                complete: usize_to_i32_saturating(filter_counts.complete),
                needs_attention: usize_to_i32_saturating(filter_counts.needs_attention),
            },
            managed_bytes: Long::from(managed_bytes),
        })
    }

    /// Return available catalog filter values for the requested facet and library scope.
    async fn title_catalog_filter_options(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Restrict options to one media facet; omitted includes all facets visible to the caller."
        )]
        facet: Option<MediaFacetValue>,
        #[graphql(
            desc = "Restrict options to these library IDs; omitted or empty uses all libraries visible to the caller."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(
            desc = "Restrict options to these root-folder IDs; omitted or empty uses all roots, and blank or duplicate values are ignored."
        )]
        root_folder_ids: Option<Vec<ID>>,
    ) -> GqlResult<TitleCatalogFilterOptionsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let options = app
            .title_catalog_filter_options(
                &actor,
                facet.map(MediaFacetValue::into_domain),
                optional_ids_to_strings(library_ids),
                normalize_catalog_filter_values(
                    root_folder_ids
                        .unwrap_or_default()
                        .into_iter()
                        .map(String::from),
                ),
            )
            .await
            .map_err(to_gql_error)?;
        let map_options = |values: Vec<scryer_application::TitleCatalogTagFilterOption>| {
            values
                .into_iter()
                .map(|option| CanonicalTagFilterOptionPayload {
                    key: option.key,
                    name: option.name,
                })
                .collect()
        };

        Ok(TitleCatalogFilterOptionsPayload {
            genres: map_options(options.genres),
            themes: map_options(options.tags),
            minimum_year: options.minimum_year,
            maximum_year: options.maximum_year,
        })
    }

    /// Return the distinct stored values of one catalog value field in scope, for a filter picker, sorted and capped at 2000. Quality profiles are listed with their names by `titleCatalogQualityProfileOptions`; this field returns none for them.
    async fn title_catalog_value_options(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The value field to list.")] field: TitleCatalogValueFieldValue,
        #[graphql(
            desc = "Restrict values to one media facet; omitted includes all facets visible to the caller."
        )]
        facet: Option<MediaFacetValue>,
        #[graphql(
            desc = "Restrict values to these library IDs; omitted or empty uses all libraries visible to the caller."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(
            desc = "Restrict values to these root-folder IDs; omitted or empty uses all roots."
        )]
        root_folder_ids: Option<Vec<ID>>,
    ) -> GqlResult<Vec<String>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.title_catalog_value_options(
            &actor,
            facet.map(MediaFacetValue::into_domain),
            optional_ids_to_strings(library_ids),
            normalize_catalog_filter_values(
                root_folder_ids
                    .unwrap_or_default()
                    .into_iter()
                    .map(String::from),
            ),
            title_catalog_filter::value_field(field),
        )
        .await
        .map_err(to_gql_error)
    }

    /// List the quality profiles the titles in scope can resolve to (title choice, library, facet or global default), sorted by name, for the catalog quality profile filter. Needs only view access to a library.
    async fn title_catalog_quality_profile_options(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Restrict profiles to one media facet; omitted includes all facets visible to the caller."
        )]
        facet: Option<MediaFacetValue>,
        #[graphql(
            desc = "Restrict profiles to these library IDs; omitted or empty uses all libraries visible to the caller."
        )]
        library_ids: Option<Vec<ID>>,
    ) -> GqlResult<Vec<TitleCatalogQualityProfileOptionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let profiles = app
            .title_catalog_quality_profile_options(
                &actor,
                facet.map(MediaFacetValue::into_domain),
                optional_ids_to_strings(library_ids),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(profiles
            .into_iter()
            .map(|(id, name)| TitleCatalogQualityProfileOptionPayload {
                id: ID::from(id),
                name,
            })
            .collect())
    }

    /// The quality profiles a library adds to every title it holds, beside
    /// each title's main quality profile. Requires permission to manage the
    /// library.
    async fn library_added_quality_profiles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library whose added quality profiles are listed.")] library_id: ID,
    ) -> GqlResult<Vec<LibraryQualityProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .list_library_profile_slot_views(&actor, library_id.as_str())
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// List libraries visible to the caller that grant at least the requested permission; root folders are empty unless the caller has management access to the library.
    async fn libraries(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Restrict results to one media facet; omitted includes all facets.")]
        facet: Option<MediaFacetValue>,
        #[graphql(desc = "Minimum library permission required; defaults to View.")]
        permission: Option<LibraryPermissionValue>,
    ) -> GqlResult<Vec<LibraryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let libraries = app
            .list_libraries_for_permission(
                &actor,
                facet.map(MediaFacetValue::into_domain),
                permission
                    .map(LibraryPermissionValue::into_domain)
                    .unwrap_or(scryer_domain::LibraryPermission::View),
            )
            .await
            .map_err(to_gql_error)?;
        // Root paths say where media lives on disk; only callers with
        // privileged access to a library see its roots.
        let privileged: std::collections::HashSet<String> = app
            .privileged_library_ids(&actor, None)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .collect();
        // Counting titles per root scans the catalog, so it runs only when a
        // root's title count was asked for and some root will be shown.
        let wants_title_counts = ctx.look_ahead().field("roots").field("titleCount").exists();
        let root_title_counts = if wants_title_counts
            && libraries
                .iter()
                .any(|library| privileged.contains(&library.id))
        {
            app.library_root_title_counts()
                .await
                .map_err(to_gql_error)?
        } else {
            std::collections::HashMap::new()
        };
        Ok(libraries
            .into_iter()
            .map(|mut library| {
                if !privileged.contains(&library.id) {
                    library.roots.clear();
                }
                from_library(library, &root_title_counts)
            })
            .collect())
    }

    /// List root folders of libraries the caller has management access to, with the disk usage of each backing filesystem and, when selected, each owning library's own size and its size in each root folder; refuses callers with no such library.
    async fn storage_roots(&self, ctx: &Context<'_>) -> GqlResult<Vec<StorageRootUsagePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let roots = app.storage_root_usage(&actor).await.map_err(to_gql_error)?;
        let mut payloads = roots
            .into_iter()
            .map(from_storage_root_usage)
            .collect::<Vec<_>>();
        let wants_library_bytes = ctx.look_ahead().field("libraryBytes").exists();
        if ctx.look_ahead().field("rootBytes").exists() && !payloads.is_empty() {
            // One grouped read answers both sizes.
            let roots = payloads
                .iter()
                .map(|root| (root.library_id.to_string(), root.root_id.clone()))
                .collect::<Vec<_>>();
            let sizes = app
                .storage_root_managed_bytes(&actor, &roots)
                .await
                .map_err(to_gql_error)?;
            for (root, (root_bytes, library_bytes)) in payloads.iter_mut().zip(sizes) {
                root.root_bytes = Some(Long::from(root_bytes));
                if wants_library_bytes {
                    root.library_bytes = Some(Long::from(library_bytes));
                }
            }
        } else if wants_library_bytes && !payloads.is_empty() {
            let library_ids = payloads
                .iter()
                .map(|root| root.library_id.to_string())
                .collect::<Vec<_>>();
            let managed_bytes = app
                .library_managed_bytes(&actor, &library_ids)
                .await
                .map_err(to_gql_error)?
                .into_iter()
                .map(|library| (library.library_id, library.managed_bytes))
                .collect::<std::collections::HashMap<_, _>>();
            for root in &mut payloads {
                // A library with no tracked media file holds no bytes.
                let bytes = managed_bytes
                    .get(root.library_id.as_str())
                    .copied()
                    .unwrap_or(0);
                root.library_bytes = Some(Long::from(bytes));
            }
        }
        Ok(payloads)
    }

    /// List media requests visible to the caller, optionally filtered by facet, libraries, and status.
    async fn media_requests(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Restrict requests to one media facet; omitted includes all facets.")]
        facet: Option<MediaFacetValue>,
        #[graphql(
            desc = "Restrict requests to these library IDs; omitted uses all permitted libraries and an empty list returns no rows."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(desc = "Restrict requests to one status; omitted includes all statuses.")]
        status: Option<MediaRequestStatusValue>,
        #[graphql(
            desc = "Restrict requests to those this user is a requester on; omitted includes every requester."
        )]
        requester_user_id: Option<ID>,
        #[graphql(
            desc = "Maximum requests to return in the list order; omitted returns 200, values below 1 become 1, and values above 1000 become 1000."
        )]
        limit: Option<i32>,
        #[graphql(
            desc = "Requests to skip in the list order; omitted or negative starts at the first."
        )]
        offset: Option<i32>,
        #[graphql(desc = "List order; omitted is most recently changed first.")] order: Option<
            MediaRequestOrderValue,
        >,
    ) -> GqlResult<Vec<MediaRequestPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let requests = app
            .list_media_requests(
                &actor,
                scryer_application::ListMediaRequestsInput {
                    facet: facet.map(MediaFacetValue::into_domain),
                    library_ids: optional_ids_to_strings(library_ids),
                    status: status.map(MediaRequestStatusValue::into_domain),
                    requester_user_id: requester_user_id.map(String::from),
                    limit: limit.map(|limit| limit.max(1) as usize),
                    offset: offset.unwrap_or(0).max(0) as usize,
                    order: order.map_or_default(MediaRequestOrderValue::into_application),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(media_requests_with_policy(ctx, &app, &actor, requests).await)
    }

    /// List only the caller's media requests, optionally filtered by facet, libraries, and status.
    async fn my_media_requests(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Restrict requests to one media facet; omitted includes all facets.")]
        facet: Option<MediaFacetValue>,
        #[graphql(
            desc = "Restrict requests to these library IDs; omitted uses all permitted libraries and an empty list returns no rows."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(desc = "Restrict requests to one status; omitted includes all statuses.")]
        status: Option<MediaRequestStatusValue>,
        #[graphql(
            desc = "Maximum requests to return, newest first; omitted returns 200, values below 1 become 1, and values above 1000 become 1000."
        )]
        limit: Option<i32>,
        #[graphql(
            desc = "Requests to skip, newest first; omitted or negative starts at the first."
        )]
        offset: Option<i32>,
    ) -> GqlResult<Vec<MediaRequestPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let requests = app
            .list_my_media_requests(
                &actor,
                scryer_application::ListMediaRequestsInput {
                    facet: facet.map(MediaFacetValue::into_domain),
                    library_ids: optional_ids_to_strings(library_ids),
                    status: status.map(MediaRequestStatusValue::into_domain),
                    requester_user_id: None,
                    limit: limit.map(|limit| limit.max(1) as usize),
                    offset: offset.unwrap_or(0).max(0) as usize,
                    order: scryer_application::MediaRequestOrder::RecentlyUpdated,
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(media_requests_with_policy(ctx, &app, &actor, requests).await)
    }

    /// Read settings for a library by ID, subject to the caller's library-settings permission.
    async fn library_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library ID whose settings are returned.")] library_id: ID,
    ) -> GqlResult<LibrarySettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let library_id = String::from(library_id);
        let settings = app
            .get_library_settings(&actor, &library_id)
            .await
            .map_err(to_gql_error)?;
        Ok(from_library_settings(settings))
    }

    /// Find visible titles by external IDs from a named metadata source.
    async fn titles_by_external_ids(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Metadata-provider namespace used to interpret the external IDs.")]
        source: String,
        #[graphql(desc = "External ID values to match; an empty list returns no titles.")]
        values: Vec<String>,
    ) -> GqlResult<Vec<TitlePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let titles = app
            .list_titles_by_external_ids(&actor, &source, &values)
            .await
            .map_err(to_gql_error)?;

        Ok(titles
            .into_iter()
            .map(|title| from_title(&app, title))
            .collect())
    }

    /// Fetch a visible title by ID, returning null when it does not exist or is not accessible.
    async fn title(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title ID to fetch.")] id: ID,
    ) -> GqlResult<Option<TitlePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selection = TitlePayloadSelection::from_ctx(ctx);
        let title = if selection.include_external_ids {
            app.get_title(&actor, id.as_ref()).await
        } else {
            app.get_title_without_external_ids(&actor, id.as_ref())
                .await
        }
        .map_err(to_gql_error)?;
        Ok(title.map(|title| from_title(&app, title)))
    }

    /// A title's poster or background artworks to choose from, and whether
    /// one is chosen. Requires permission to view the title. The artworks are
    /// read only when `options` is selected.
    async fn title_artwork(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title whose artworks are listed.")] title_id: ID,
        #[graphql(desc = "Poster or background.")] kind: TitleArtworkKindValue,
    ) -> GqlResult<TitleArtworkPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let with_options = ctx.look_ahead().field("options").exists();
        let view = app
            .title_artwork(
                &actor,
                title_id.as_str(),
                kind.into_application(),
                with_options,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(TitleArtworkPayload {
            kind: TitleArtworkKindValue::from_application(view.kind),
            has_choice: view.has_choice,
            options: view
                .options
                .unwrap_or_default()
                .into_iter()
                .map(|option| TitleArtworkOption {
                    id: option.id.into(),
                    thumbnail_url: option.thumbnail_url,
                    source: option.source,
                    language: option.language,
                    width: option.width,
                    height: option.height,
                    automatic: option.automatic,
                    chosen: option.chosen,
                    unavailable: option.unavailable,
                    listed: option.listed,
                })
                .collect(),
        })
    }

    /// Series movies a movie about to be added under `rootPath` of
    /// `libraryId` could share its film file with, and whether each sits on
    /// that root's volume.
    async fn film_link_add_candidates(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "TMDB movie id of the film.")] tmdb_id: String,
        #[graphql(desc = "Movie library the title is added to.")] library_id: ID,
        #[graphql(desc = "Root of that library the title is added under.")] root_path: String,
    ) -> GqlResult<Vec<FilmLinkAddCandidatePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let candidates = app
            .film_link_add_candidates(&actor, &tmdb_id, library_id.as_str(), &root_path)
            .await
            .map_err(to_gql_error)?;
        Ok(candidates
            .into_iter()
            .map(|candidate| FilmLinkAddCandidatePayload {
                series_movie_link_id: candidate.series_movie_link_id.into(),
                series_title_id: candidate.series_title_id.into(),
                series_title_name: candidate.series_title_name,
                series_facet: MediaFacetValue::from_domain(candidate.series_facet),
                shares_volume: candidate.shares_volume,
            })
            .collect())
    }

    /// Series movies of visible shows that already track the film with this
    /// TMDB movie id, for a movie that is about to be added.
    async fn series_movies_tracking_film(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "TMDB movie id of the film.")] tmdb_id: String,
    ) -> GqlResult<Vec<SameFilmPairingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pairings = app
            .series_movies_tracking_tmdb_movie(&actor, &tmdb_id)
            .await
            .map_err(to_gql_error)?;
        let with_file_links = ctx.look_ahead().field("fileLink").exists();
        scryer_interface_media::same_film_pairing_payloads(&app, &actor, pairings, with_file_links)
            .await
    }

    /// Fetch locally cached movie metadata through a visible title relationship.
    async fn movie_entity(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title used to authorize access to the movie.")] title_id: ID,
        #[graphql(desc = "Movie entity ID to fetch.")] id: ID,
    ) -> GqlResult<Option<MovieEntityPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_movie_entity(&actor, title_id.as_ref(), id.as_ref())
            .await
            .map(|movie| {
                movie.map(|movie| mappers::from_movie_entity(&app, title_id.to_string(), movie))
            })
            .map_err(to_gql_error)
    }

    /// Fetch an episode by ID while verifying that it belongs to the supplied parent title.
    async fn episode(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Parent title ID used to verify the episode belongs to that title.")]
        title_id: ID,
        #[graphql(desc = "Episode ID to fetch and verify against title_id.")] episode_id: ID,
    ) -> GqlResult<Option<EpisodePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let episode = app
            .get_episode(&actor, episode_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(episode
            .filter(|episode| episode.title_id == title_id.as_ref())
            .map(|episode| from_episode(&app, episode)))
    }

    /// Fetch an episode by globally unique ID without requiring a parent title ID.
    async fn episode_by_id(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Episode ID to fetch.")] id: ID,
    ) -> GqlResult<Option<EpisodePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let episode = app
            .get_episode(&actor, id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(episode.map(|episode| from_episode(&app, episode)))
    }

    /// Fetch a collection by globally unique ID, returning null when it is absent or inaccessible.
    async fn collection_by_id(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Collection ID to fetch.")] id: ID,
    ) -> GqlResult<Option<CollectionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let collection = app
            .get_collection(&actor, id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(collection.map(from_collection))
    }

    /// Fetch a visible title by facet, optional library slug, and title slug.
    async fn title_by_slug(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media facet used to scope the slug lookup.")] facet: MediaFacetValue,
        #[graphql(desc = "Optional library slug used to disambiguate the title.")]
        library_slug: Option<String>,
        #[graphql(desc = "Title slug to look up within the facet and optional library.")]
        slug: String,
    ) -> GqlResult<Option<TitlePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let Some(title) = app
            .get_title_by_slug(&actor, facet.into_domain(), None, library_slug, &slug)
            .await
            .map_err(to_gql_error)?
        else {
            return Ok(None);
        };
        Ok(Some(from_title(&app, title)))
    }

    /// Preview the rename plan for a title or an entire facet without changing files.
    async fn media_rename_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title or facet whose rename plan is returned; no files are changed.")]
        input: MediaRenamePreviewInput,
    ) -> GqlResult<MediaRenamePlanPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let _ = input.dry_run;
        let facet = input.facet.into_domain();
        let mut plan = if let Some(title_id) = input.title_id {
            let title_id = title_id.to_string();
            app.preview_rename_for_title(&actor, &title_id, facet)
                .await
                .map_err(to_gql_error)?
        } else {
            app.preview_rename_for_facet(&actor, facet)
                .await
                .map_err(to_gql_error)?
        };

        let mut budget = input.max_items;
        scope_rename_plan_items(
            &mut plan,
            input.renamable_only.unwrap_or(false),
            &mut budget,
        );

        Ok(from_media_rename_plan(plan))
    }

    /// Preview the rename a Library numbering switch would apply, planned
    /// against the layout that numbering would leave. Nothing is saved and no
    /// files are changed; pass the returned fingerprint to
    /// `switchLibraryNumbering`.
    async fn library_numbering_switch_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title and the Library numbering to preview.")]
        input: LibraryNumberingSwitchPreviewInput,
    ) -> GqlResult<MediaRenamePlanPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let facet = input.facet.into_domain();
        if facet == scryer_domain::MediaFacet::Movie {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED,
                "libraryNumbering is only valid for series and anime titles",
            )));
        }
        let numbering = scryer_domain::LibraryNumbering::from_str_or_default(
            input.library_numbering.as_app_str(),
        );
        let mut plan = app
            .preview_library_numbering_switch(&actor, input.title_id.as_str(), facet, numbering)
            .await
            .map_err(to_gql_error)?;
        let mut budget = input.max_items;
        scope_rename_plan_items(
            &mut plan,
            input.renamable_only.unwrap_or(false),
            &mut budget,
        );
        Ok(from_media_rename_plan(plan))
    }

    /// Preview rename plans for several titles of one facet without changing files.
    async fn media_rename_preview_bulk(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Titles whose rename plans are returned, in the order supplied; no files are changed."
        )]
        input: MediaRenamePreviewBulkInput,
    ) -> GqlResult<Vec<MediaRenamePlanPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let facet = input.facet.into_domain();
        let title_ids = input
            .title_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let plans = app
            .preview_rename_for_titles(&actor, &title_ids, facet)
            .await
            .map_err(to_gql_error)?;

        // One sampling budget spans the whole batch, so a caller asking for 50
        // items gets 50 across every plan rather than 50 per title.
        let renamable_only = input.renamable_only.unwrap_or(false);
        let mut budget = input.max_items;
        Ok(plans
            .into_iter()
            .map(|mut plan| {
                scope_rename_plan_items(&mut plan, renamable_only, &mut budget);
                from_media_rename_plan(plan)
            })
            .collect())
    }

    /// Preview correcting which existing folder a title owns; no files are moved.
    async fn change_title_folder_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title and candidate folder whose ownership change is described; nothing is changed."
        )]
        input: ChangeTitleFolderPreviewInput,
    ) -> GqlResult<ChangeTitleFolderPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let preview = app
            .change_title_folder_preview(&actor, input.title_id.as_str(), &input.folder_path)
            .await
            .map_err(to_gql_error)?;
        Ok(from_change_title_folder_preview(preview))
    }

    /// Preview moving selected titles to another library or root; nothing is moved.
    ///
    /// The returned fingerprint is what `startLocationOperation` confirms. A
    /// changed filesystem, catalog, selection, destination, or mode produces a
    /// different fingerprint and voids the confirmation.
    ///
    /// The mode picks which preview runs: the managed move plans the copy, and
    /// `USER_MOVED_FILES` re-points the catalog at a move the user already made
    /// themselves. The reported mode can still come back as `CATALOG_ONLY` when
    /// the selection has no files on disk (FR-076).
    async fn location_operation_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Titles to move, the destination library or root they would move to, and how the files get there."
        )]
        input: LocationOperationPreviewInput,
    ) -> GqlResult<LocationOperationPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let mode = location_execution_mode_into_application(input.mode);
        let request = scryer_application::location::operations::RootMovePreviewRequest {
            title_ids: input
                .title_ids
                .into_iter()
                .map(|id| id.to_string())
                .collect(),
            destination: location_destination_into_application(input.destination),
        };
        let preview = match mode {
            scryer_application::location::model::LocationExecutionMode::UserMovedFiles => {
                app.preview_manual_move(&actor, request).await
            }
            _ => app.preview_root_move(&actor, request).await,
        }
        .map_err(to_gql_error)?;
        Ok(from_root_move_preview(&preview))
    }

    /// Preview a **Change root** (US4 + US5): moving one root's content to a
    /// new path, or folding it into another root of the same library.
    ///
    /// FR-020 is one settings action with two destinations, so it is one query
    /// with two destinations. Name `destinationPath` for a new location, or
    /// `destinationRootId` for a root that already exists; a `destinationPath`
    /// that resolves to a configured root of this library is the same request
    /// as naming that root, and is planned as a fold either way. Naming both,
    /// or neither, is refused.
    ///
    /// Root scoped, so there is no selection: every title assigned to the root
    /// goes, and the ledger says so rather than offering a way to exclude one
    /// (FR-023). The returned fingerprint is what `startLocationOperation`
    /// confirms with its `rootScope` target.
    async fn location_root_scope_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "The root being moved, the destination it moves to, and how the files get there."
        )]
        input: LocationRootScopePreviewInput,
    ) -> GqlResult<LocationRootScopePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let call = scryer_application::location::root_scope_execution::RootScopeCall {
            library_id: input.library_id.to_string(),
            root_id: input.root_id.to_string(),
            destination: root_scope_destination(input.destination_path, input.destination_root_id)
                .map_err(to_gql_error)?,
            // The planner refuses an unsupported mode itself, by name
            // (`root_change_mode_not_supported`), so the request travels
            // through the shared mapper and the refusal is a routable code
            // rather than an interface sentence the client cannot translate.
            mode: location_execution_mode_into_application(input.mode),
        };
        let preview = app
            .preview_root_scope(&actor, &call)
            .await
            .map_err(to_gql_error)?;
        Ok(from_root_scope_preview(&preview))
    }

    /// Aggregate progress of one transfer with no title rows; poll this for
    /// the operation header.
    async fn location_transfer_summary(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Location-operation identity.")] id: ID,
    ) -> GqlResult<Option<scryer_interface_media::types::LocationTransferSnapshotPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .location_transfer_snapshot(&actor, id.as_str(), None, 50)
            .await
            .map_err(to_gql_error)?
            .map(scryer_interface_media::mappers::from_location_transfer))
    }

    /// One page of up to 50 title rows of a transfer, exceptions first.
    async fn location_transfer_page(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Location-operation identity.")] id: ID,
        #[graphql(
            default = 0,
            desc = "Zero-based index of the first title row to return."
        )]
        offset: i32,
    ) -> GqlResult<Option<scryer_interface_media::types::LocationTransferSnapshotPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .location_transfer_snapshot(&actor, id.as_str(), Some(i64::from(offset.max(0))), 50)
            .await
            .map_err(to_gql_error)?
            .map(scryer_interface_media::mappers::from_location_transfer))
    }

    /// One page of up to 50 file rows for one title of a transfer.
    async fn location_transfer_files(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Location-operation identity.")] id: ID,
        #[graphql(desc = "Identity of the title whose files to page.")] title_id: ID,
        #[graphql(
            default = 0,
            desc = "Zero-based index of the first file row to return."
        )]
        offset: i32,
    ) -> GqlResult<Option<scryer_interface_media::types::LocationTransferSnapshotPayload>> {
        app_from_ctx(ctx)?
            .location_transfer_files_snapshot(
                &actor_from_ctx(ctx)?,
                id.as_str(),
                title_id.as_str(),
                i64::from(offset.max(0)),
            )
            .await
            .map_err(to_gql_error)
            .map(|snapshot| snapshot.map(scryer_interface_media::mappers::from_location_transfer))
    }

    /// The operator-facing detail behind a title's exception, or null when it
    /// has none.
    async fn location_transfer_title_detail(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Location-operation identity.")] id: ID,
        #[graphql(desc = "Identity of the title whose detail to read.")] title_id: ID,
    ) -> GqlResult<Option<String>> {
        app_from_ctx(ctx)?
            .location_transfer_title_detail(&actor_from_ctx(ctx)?, id.as_str(), title_id.as_str())
            .await
            .map_err(to_gql_error)
            .map(|detail| {
                detail
                    .as_deref()
                    .map(scryer_interface_media::mappers::transfer_message)
            })
    }

    /// Why a title did not simply finish: its detail sentence, and the stable
    /// reason code and facts of the error that failed it. Null when the
    /// operation has no row for the title.
    async fn location_transfer_title_outcome(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Location-operation identity.")] id: ID,
        #[graphql(desc = "Identity of the title whose outcome to read.")] title_id: ID,
    ) -> GqlResult<Option<scryer_interface_media::types::LocationTransferTitleOutcomePayload>> {
        app_from_ctx(ctx)?
            .location_transfer_title_outcome(&actor_from_ctx(ctx)?, id.as_str(), title_id.as_str())
            .await
            .map_err(to_gql_error)
            .map(|outcome| {
                outcome.map(scryer_interface_media::mappers::from_location_transfer_title_outcome)
            })
    }

    /// Read progress while a background task settles a selected set of folder conflicts.
    async fn pending_import_conflict_task(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Background job identity returned when conflicts were accepted.")]
        job_run_id: ID,
    ) -> GqlResult<Option<PendingImportConflictTaskPayload>> {
        app_from_ctx(ctx)?
            .pending_import_conflict_task(&actor_from_ctx(ctx)?, job_run_id.as_str())
            .await
            .map_err(to_gql_error)
            .map(|task| task.map(mappers::from_pending_import_conflict_task))
    }

    /// Read one location operation with its per-title checkpoints.
    async fn location_operation(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Location-operation identity.")] id: ID,
    ) -> GqlResult<Option<LocationOperationPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let operation_id = id.to_string();
        let Some(operation) = app
            .location_operation(&operation_id)
            .await
            .map_err(to_gql_error)?
        else {
            return Ok(None);
        };
        // The same source-and-destination gate the operation was started under
        // (FR-083); reading an operation is reading both libraries' state.
        app.require_location_operation_permission(&actor, &operation)
            .await
            .map_err(to_gql_error)?;
        let checkpoints = app
            .location_operation_checkpoints(&operation_id)
            .await
            .map_err(to_gql_error)?;
        Ok(Some(from_location_operation(&operation, &checkpoints)))
    }

    /// What planning a location operation's unfinished work again would
    /// select: the same destination and mode, and the titles it did not finish.
    ///
    /// Read on demand for a stopped operation, since it joins the stored plan
    /// with the checkpoints. Null for an unknown operation, one stored without
    /// a readable plan, and for the root-scoped operation types, which are
    /// planned again from the root rather than from titles.
    async fn location_operation_retry_selection(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Location-operation identity.")] id: ID,
    ) -> GqlResult<Option<LocationRetrySelectionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let operation_id = id.to_string();
        let Some(operation) = app
            .location_operation(&operation_id)
            .await
            .map_err(to_gql_error)?
        else {
            return Ok(None);
        };
        app.require_location_operation_permission(&actor, &operation)
            .await
            .map_err(to_gql_error)?;
        Ok(app
            .location_operation_retry_selection(&operation_id)
            .await
            .map_err(to_gql_error)?
            .as_ref()
            .map(from_location_retry_selection))
    }

    /// Which files one location operation renames and deduplicates, per title.
    ///
    /// Activity's counters say how many; this says which ones, and whether each
    /// has happened yet or is still only what the confirmed plan intends
    /// (FR-091). It is a separate read from `locationOperation` because the
    /// per-file identities live in the operation's stored plan, which a
    /// progress poll has no reason to load.
    async fn location_operation_assets(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Location-operation identity.")] id: ID,
    ) -> GqlResult<Option<LocationOperationAssetListingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let operation_id = id.to_string();
        let Some(operation) = app
            .location_operation(&operation_id)
            .await
            .map_err(to_gql_error)?
        else {
            return Ok(None);
        };
        // The same source-and-destination gate reading the operation itself
        // applies (FR-083); this reads the same two libraries' paths.
        app.require_location_operation_permission(&actor, &operation)
            .await
            .map_err(to_gql_error)?;
        let listing = app
            .location_operation_asset_listing(&operation_id)
            .await
            .map_err(to_gql_error)?;
        Ok(Some(from_location_operation_asset_listing(&listing)))
    }

    /// Preview deleting all media files for one title without changing files.
    async fn delete_title_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title ID whose associated media files would be deleted.")] title_id: ID,
    ) -> GqlResult<DeletePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_id = String::from(title_id);
        let linked_film = ctx.look_ahead().field("linkedFilm");
        let preview = if linked_film.exists() {
            app.preview_delete_title_files_with(
                &actor,
                &title_id,
                linked_film_other_previews_selected(&linked_film),
            )
            .await
        } else {
            app.preview_delete_title_files_unpaired(&actor, &title_id)
                .await
        }
        .map_err(to_gql_error)?;
        Ok(from_delete_preview(preview))
    }

    /// Preview deleting media files for the supplied title IDs without changing files.
    async fn delete_titles_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title IDs whose associated media files would be deleted; no files are changed."
        )]
        input: DeleteTitlesPreviewInput,
    ) -> GqlResult<DeleteTitlesPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_ids = input
            .title_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let look_ahead = ctx.look_ahead();
        let linked_film_others = look_ahead.field("linkedFilmOthers").exists()
            || look_ahead
                .field("bothNamesRequiresTypedConfirmation")
                .exists();
        let preview = app
            .preview_delete_titles_files_with(&actor, &title_ids, linked_film_others)
            .await
            .map_err(to_gql_error)?;
        Ok(from_delete_titles_preview(preview))
    }

    /// Preview deleting the media files of the supplied episodes without changing files.
    async fn delete_episode_files_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title and episode IDs whose linked media files would be deleted; no files are changed."
        )]
        input: DeleteEpisodeFilesPreviewInput,
    ) -> GqlResult<DeleteEpisodeFilesPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_id = String::from(input.title_id);
        let episode_ids = input
            .episode_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let preview = app
            .preview_delete_episode_files(&actor, &title_id, &episode_ids)
            .await
            .map_err(to_gql_error)?;
        let stop_monitoring_default = if ctx.look_ahead().field("stopMonitoringDefault").exists() {
            app.stop_monitoring_default_for_titles(&actor, &[title_id])
                .await
                .map_err(to_gql_error)?
        } else {
            // Not selected, so this value is never served.
            Default::default()
        };
        Ok(from_delete_episode_files_preview(
            preview,
            stop_monitoring_default,
        ))
    }

    /// List a page of the media files of a library facet, or of one title, across the libraries visible to the caller.
    async fn library_media_files_page(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media facet whose files are listed.")] facet: MediaFacetValue,
        #[graphql(
            desc = "Restrict results to these library IDs; omitted or empty uses all libraries of the facet visible to the caller."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(desc = "Restrict results to the files of this title.")] title_id: Option<ID>,
        #[graphql(
            desc = "Restrict results to files covering an episode of this season; needs `titleId`."
        )]
        season_number: Option<i32>,
        #[graphql(
            desc = "Text the title name or the file name contains; omitted applies no text filter."
        )]
        search: Option<String>,
        #[graphql(
            desc = "Quality labels to include, at most 500; omitted or empty includes every file."
        )]
        quality_labels: Option<Vec<String>>,
        #[graphql(
            desc = "Release groups to include, at most 500; omitted or empty includes every file."
        )]
        release_groups: Option<Vec<String>>,
        #[graphql(desc = "File roles to include; omitted or empty includes every file.")]
        roles: Option<Vec<MediaFileRoleValue>>,
        #[graphql(
            default = false,
            desc = "When true, include only series files assigned to no episode; defaults to false."
        )]
        unassigned_only: bool,
        #[graphql(
            default_with = "LibraryMediaFileSortValue::Title",
            desc = "Sort key; defaults to TITLE."
        )]
        sort: LibraryMediaFileSortValue,
        #[graphql(
            default_with = "SortDirectionValue::Asc",
            desc = "Sort direction; defaults to ASC."
        )]
        direction: SortDirectionValue,
        #[graphql(
            default = 100,
            desc = "Requested page size; defaults to 100 and is clamped to 1 through 500."
        )]
        limit: i32,
        #[graphql(
            default = 0,
            desc = "Zero-based page offset; defaults to 0 and negative values are treated as 0."
        )]
        offset: i32,
    ) -> GqlResult<LibraryMediaFileConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selected = ctx.look_ahead();
        let page = app
            .library_media_files_page(
                &actor,
                scryer_application::LibraryMediaFileSelection {
                    facet: facet.into_domain(),
                    library_ids: optional_ids_to_strings(library_ids).unwrap_or_default(),
                    title_id: title_id.map(String::from),
                },
                scryer_application::LibraryMediaFileFilter {
                    season_number,
                    search,
                    quality_labels: quality_labels.unwrap_or_default(),
                    release_groups: release_groups.unwrap_or_default(),
                    roles: roles
                        .unwrap_or_default()
                        .into_iter()
                        .map(MediaFileRoleValue::into_application)
                        .collect(),
                    unassigned_only,
                },
                scryer_application::LibraryMediaFileWindow {
                    sort: sort.into_application(),
                    direction: direction.into_application(),
                    limit: limit.clamp(1, 500) as usize,
                    offset: offset.max(0) as usize,
                },
                scryer_application::LibraryMediaFileProjection {
                    items: selected.field("items").exists(),
                    totals: selected.field("totalCount").exists()
                        || selected.field("totalSizeBytes").exists(),
                    quality_profile_names: selected
                        .field("items")
                        .field("qualityProfileName")
                        .exists(),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(scryer_interface_media::mappers::from_library_media_file_page(page))
    }

    /// Return the quality labels and release groups present among the media files of a library facet, or of one title.
    async fn library_media_file_filter_options(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media facet whose files are read.")] facet: MediaFacetValue,
        #[graphql(
            desc = "Restrict options to these library IDs; omitted or empty uses all libraries of the facet visible to the caller."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(desc = "Restrict options to the files of this title.")] title_id: Option<ID>,
    ) -> GqlResult<LibraryMediaFileFilterOptionsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let options = app
            .library_media_file_filter_options(
                &actor,
                scryer_application::LibraryMediaFileSelection {
                    facet: facet.into_domain(),
                    library_ids: optional_ids_to_strings(library_ids).unwrap_or_default(),
                    title_id: title_id.map(String::from),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(LibraryMediaFileFilterOptionsPayload {
            quality_labels: options.quality_labels,
            release_groups: options.release_groups,
        })
    }

    /// Preview deleting an explicit choice of media files, which may belong to several titles of one facet, without changing files. A file the delete would leave alone is named with its reason.
    async fn delete_media_files_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Media-file IDs whose deletion would be previewed; no files are changed."
        )]
        input: DeleteMediaFilesPreviewInput,
    ) -> GqlResult<DeleteMediaFilesPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let file_ids = input
            .file_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let preview = app
            .preview_delete_media_files(&actor, &file_ids)
            .await
            .map_err(to_gql_error)?;
        let stop_monitoring_default = if ctx.look_ahead().field("stopMonitoringDefault").exists() {
            let title_ids = preview
                .items
                .iter()
                .filter(|item| item.exclusion.is_none())
                .filter_map(|item| item.title_id.clone())
                .collect::<Vec<_>>();
            app.stop_monitoring_default_for_titles(&actor, &title_ids)
                .await
                .map_err(to_gql_error)?
        } else {
            // Not selected, so this value is never served.
            Default::default()
        };
        Ok(
            scryer_interface_media::mappers::from_delete_media_files_preview(
                preview,
                stop_monitoring_default,
            ),
        )
    }

    /// Preview deleting one media file without changing files.
    async fn delete_media_file_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media-file ID whose deletion would be previewed.")] file_id: ID,
    ) -> GqlResult<DeletePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let file_id = String::from(file_id);
        let linked_film = ctx.look_ahead().field("linkedFilm");
        // The fingerprint always records the recycle bin state, which the
        // confirming delete checks, so the bin is read for every preview.
        let preview = app
            .preview_delete_single_media_file(
                &actor,
                &file_id,
                linked_film
                    .exists()
                    .then(|| linked_film_other_previews_selected(&linked_film)),
            )
            .await
            .map_err(to_gql_error)?;
        let mut payload = from_delete_preview(preview);
        if ctx.look_ahead().field("stopMonitoringDefault").exists() {
            payload.stop_monitoring_default = Some(
                app.stop_monitoring_default_for_media_file(&actor, &file_id)
                    .await
                    .map_err(to_gql_error)?
                    .into(),
            );
        }
        Ok(payload)
    }

    /// Preview what approving a bad-file report's delete-and-search would
    /// remove, and whether it goes to the recycle bin or is deleted for good
    /// because the bin is turned off: the reported file, and a copy of the
    /// same content still in the download folder it was imported from. A copy that
    /// is the reported file's other hard-linked name is reported with
    /// `hardLinkReason`. Changes nothing; approval must send this preview's
    /// fingerprint.
    async fn media_issue_recycle_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Bad-file report whose recycle would be previewed.")] issue_id: ID,
    ) -> GqlResult<MediaIssueRecyclePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let preview = app
            .preview_media_issue_recycle(&actor, issue_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(MediaIssueRecyclePreviewPayload {
            preview: from_delete_preview(preview.preview),
            hard_link_reason: preview.hard_link_reason.map(str::to_string),
            permanent: preview.permanent,
        })
    }

    /// Preview the delete a title manager confirms before marking one file
    /// bad and deleting it themselves, as `mediaIssueRecyclePreview` does for
    /// a report. Changes nothing; `submitMediaIssue` must send this
    /// preview's fingerprint.
    async fn media_file_bad_recycle_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library file whose recycle would be previewed.")] media_file_id: ID,
    ) -> GqlResult<MediaIssueRecyclePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let preview = app
            .preview_media_file_bad_recycle(&actor, media_file_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(MediaIssueRecyclePreviewPayload {
            preview: from_delete_preview(preview.preview),
            hard_link_reason: preview.hard_link_reason.map(str::to_string),
            permanent: preview.permanent,
        })
    }

    /// Preview deleting one external subtitle file without changing files.
    async fn delete_external_subtitle_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "External-subtitle ID whose deletion would be previewed.")]
        external_subtitle_id: ID,
    ) -> GqlResult<DeletePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let external_subtitle_id = String::from(external_subtitle_id);
        let preview = app
            .preview_delete_external_subtitle_file(&actor, &external_subtitle_id)
            .await
            .map_err(to_gql_error)?;
        Ok(from_delete_preview(preview))
    }

    /// Whether text subtitles can be made from image subtitles: OCR is
    /// turned on in the subtitle settings and a plugin that does it is
    /// installed.
    async fn subtitle_generation_available(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        actor_from_ctx(ctx)?;
        app.subtitle_generation_available()
            .await
            .map_err(to_gql_error)
    }

    /// The image subtitles (PGS, VobSub) of a media file that text
    /// subtitles can be made from: tracks of a Matroska video, `.sup` files,
    /// and `.idx` and `.sub` pairs. Needs Manage Subtitles on its library.
    async fn image_subtitle_sources(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media file to read.")] media_file_id: ID,
    ) -> GqlResult<Vec<ImageSubtitleSourcePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let options = app
            .image_subtitle_sources(&actor, media_file_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(options
            .into_iter()
            .map(ImageSubtitleSourcePayload::from_app)
            .collect())
    }

    /// Read an external subtitle's text. Needs Manage Subtitles on its library.
    async fn subtitle_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "External subtitle to read.")] external_subtitle_id: ID,
    ) -> GqlResult<SubtitleTextPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let preview = app
            .preview_subtitle(&actor, external_subtitle_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleTextPreviewPayload::from_app(preview))
    }

    /// Work out an external subtitle with every cue moved by an offset,
    /// without changing the file. Needs Manage Subtitles on its library.
    async fn subtitle_shift_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "External subtitle to shift.")] external_subtitle_id: ID,
        #[graphql(
            desc = "Milliseconds to move every cue; negative is earlier. At most ten hours either way."
        )]
        offset_ms: i32,
    ) -> GqlResult<SubtitleTextPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let preview = app
            .preview_subtitle_shift(&actor, external_subtitle_id.as_str(), i64::from(offset_ms))
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleTextPreviewPayload::from_app(preview))
    }

    /// Run an external SRT subtitle through the cleanup rules a plugin has
    /// for its language and return the result, without changing the file.
    /// Needs a cleanup plugin with rules for the language and Manage
    /// Subtitles on the subtitle's library.
    async fn subtitle_cleanup_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "External subtitle to clean.")] external_subtitle_id: ID,
    ) -> GqlResult<SubtitleTextPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let preview = app
            .preview_subtitle_cleanup(&actor, external_subtitle_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleTextPreviewPayload::from_app(preview))
    }

    /// Re-sync an external subtitle against a chosen audio track or subtitle
    /// and return the result, without changing the file. Needs the subtitle
    /// sync plugin and Manage Subtitles on the subtitle's library.
    async fn subtitle_resync_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Subtitle and what to align it against.")] input: SubtitleResyncInput,
    ) -> GqlResult<SubtitleResyncPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let request = input.to_request().map_err(to_gql_error)?;
        let preview = app
            .preview_subtitle_resync(&actor, request)
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleResyncPreviewPayload {
            external_subtitle_id: preview.subtitle_id.into(),
            aligned: preview.aligned,
            offset_ms: i32::try_from(preview.offset_ms).unwrap_or(if preview.offset_ms < 0 {
                i32::MIN
            } else {
                i32::MAX
            }),
            skipped_reason: preview.skipped_reason,
            preview: preview.preview.map(SubtitleTextPreviewPayload::from_app),
        })
    }

    /// Fetch one wanted item by ID, returning null when it is absent or inaccessible.
    async fn wanted_item(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Wanted-item ID to fetch.")] id: ID,
    ) -> GqlResult<Option<WantedItemPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selection = ExplanationSelection::of(ctx.look_ahead().field("latestReleaseDecision"));
        let item = app
            .get_wanted_item(&actor, id.as_ref())
            .await
            .map_err(to_gql_error)?
            .map(|item| from_wanted_item_selecting(item, selection))
            .transpose()
            .map_err(to_gql_error)?;
        Ok(item)
    }

    /// Search indexers for a title, series movie link, or episode and return at most 200 results.
    /// Results are judged for the main quality profile. A free-text `query` is
    /// refused with `INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED`; run it with
    /// `startInteractiveReleaseSearch` instead.
    async fn search_releases(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Search target and optional season, episode, and result limit; season and episode must be supplied together."
        )]
        input: SearchReleasesInput,
    ) -> GqlResult<Vec<IndexerSearchResultPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let SearchReleasesInput {
            title_id,
            series_movie_link_id,
            season,
            episode,
            limit,
            query,
            ..
        } = input;

        // One-shot search is title-anchored only; a query subject is a job
        // (`startInteractiveReleaseSearch`), never a blocking resolver. A
        // query is refused rather than ignored, so a caller never mistakes
        // title results for results of its query.
        if query
            .as_deref()
            .is_some_and(|query| !query.trim().is_empty())
        {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED,
                "searchReleases does not take a query; run a free-text search with startInteractiveReleaseSearch",
            )));
        }
        let Some(title_id) = title_id else {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED,
                "searchReleases requires a title id",
            )));
        };

        let safe_limit = limit.unwrap_or(50).clamp(1, 200) as usize;
        let title_id = title_id.to_string();
        let cancel_token = tokio_util::sync::CancellationToken::new();
        struct CancelOnDrop(tokio_util::sync::CancellationToken);
        impl Drop for CancelOnDrop {
            fn drop(&mut self) {
                self.0.cancel();
            }
        }
        let _cancel_on_drop = CancelOnDrop(cancel_token.clone());
        let results = match (series_movie_link_id, season, episode) {
            (Some(series_movie_link_id), None, None) => app
                .search_indexers_for_series_movie(
                    &actor,
                    title_id,
                    series_movie_link_id.to_string(),
                    cancel_token.clone(),
                )
                .await
                .map_err(to_gql_error)?,
            (None, Some(season), Some(episode)) => app
                .search_indexers_for_episode(
                    &actor,
                    title_id,
                    season,
                    episode,
                    cancel_token.clone(),
                )
                .await
                .map_err(to_gql_error)?,
            (None, None, None) => app
                .search_indexers_for_title(&actor, title_id, cancel_token.clone())
                .await
                .map_err(to_gql_error)?,
            (None, Some(_), None) | (None, None, Some(_)) => {
                return Err(to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE,
                    "episode searches require both season and episode",
                )));
            }
            (Some(_), Some(_), _) | (Some(_), _, Some(_)) => {
                return Err(to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID,
                    "series movie searches cannot include season or episode",
                )));
            }
        };

        Ok(results
            .into_iter()
            .take(safe_limit)
            .map(crate::mappers::from_search_result)
            .collect())
    }

    /// Read the currently eligible grab destinations for an authorized search result.
    async fn indexer_grab_clients(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Interactive search containing the release.")] search_id: ID,
        #[graphql(desc = "Release download URL from that search.")] download_url: String,
        #[graphql(desc = "Optional catalog title used to resolve assignment routing.")]
        title_id: Option<ID>,
    ) -> GqlResult<Vec<IndexerGrabClientPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let clients = app
            .indexer_grab_clients(
                &actor,
                search_id.as_ref(),
                &download_url,
                title_id.as_ref().map(|id| id.as_ref()),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(clients
            .into_iter()
            .map(|client| IndexerGrabClientPayload {
                id: client.id.into(),
                name: client.name,
                category: client.category,
                mapped: client.mapped,
            })
            .collect())
    }

    /// Read native client category names. Unsupported clients retain custom entry.
    async fn download_client_categories(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Enabled download client to query.")] client_id: ID,
    ) -> GqlResult<DownloadClientCategoriesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let categories = app
            .download_client_categories(&actor, client_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(DownloadClientCategoriesPayload {
            supported: categories.is_some(),
            categories: categories.unwrap_or_default(),
        })
    }

    /// Poll an interactive release-search job; null means no visible snapshot exists.
    async fn interactive_release_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Interactive release-search job ID to poll.")] id: ID,
    ) -> GqlResult<Option<InteractiveReleaseSearchPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let snapshot = app
            .interactive_release_search(&actor, id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(snapshot.map(from_interactive_release_search_snapshot))
    }

    /// List title history events with optional identity, event, grouping, and offset filters.
    async fn title_history(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Event, title, library, text, grouping, and pagination filters."
        )]
        filter: TitleHistoryFilterInput,
        #[graphql(
            desc = "Conditions on each event's title, the ones the catalog takes; null keeps every event. Any condition drops events with no catalog title."
        )]
        title_filter: Option<TitleCatalogFilterInput>,
    ) -> GqlResult<TitleHistoryPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let title = title_catalog_filter_from_input(
            title_filter,
            scryer_interface_core::refusal::INTERFACE_FILTER_BLANK,
        )
        .map_err(to_gql_error)?;
        let parsed_types = parse_supported_title_history_event_types(filter.event_types)?;
        let conditions = title_catalog_filter::title_history_conditions_from_input(
            filter.event_time,
            filter.actor_kinds,
            filter.exclude_actor_kinds,
        )
        .map_err(to_gql_error)?;

        let f = TitleHistoryFilter {
            event_types: parsed_types,
            title_ids: filter
                .title_ids
                .map(|ids| ids.into_iter().map(String::from).collect::<Vec<String>>()),
            library_ids: filter
                .library_ids
                .map(|ids| ids.into_iter().map(String::from).collect::<Vec<String>>()),
            title_search: filter.title_search,
            download_id: filter.download_id,
            episode_id: filter.episode_id.map(String::from),
            collection_id: filter.collection_id.map(String::from),
            group_by_event: filter.group_by_event.unwrap_or(false),
            occurred: conditions.occurred,
            actor_kinds: conditions.actor_kinds,
            exclude_actor_kinds: conditions.exclude_actor_kinds,
            title,
            limit: filter.limit.unwrap_or(50).max(1) as usize,
            offset: filter.offset.unwrap_or(0).max(0) as usize,
        };

        let page = app
            .list_title_history(&actor, &f)
            .await
            .map_err(to_gql_error)?;
        let mut page = from_title_history_page(page).map_err(to_gql_error)?;
        if ctx
            .look_ahead()
            .field("items")
            .field("qualityProfile")
            .exists()
        {
            name_history_quality_profiles(&app, &actor, &mut page.items)
                .await
                .map_err(to_gql_error)?;
        }
        Ok(page)
    }

    /// List blocklisted releases for one title; the limit defaults to 100 and values below 1 become 1.
    async fn title_release_blocklist(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title ID whose blocked releases are returned.")] title_id: ID,
        #[graphql(
            desc = "Maximum entries to return; defaults to 100 and is clamped to 1 through 1000."
        )]
        limit: Option<i32>,
    ) -> GqlResult<Vec<TitleReleaseBlocklistEntryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let items = app
            .list_title_release_blocklist(
                &actor,
                title_id.as_ref(),
                limit.unwrap_or(100).clamp(1, 1_000) as usize,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(items
            .into_iter()
            .map(from_title_release_blocklist_entry)
            .collect())
    }

    /// List bounded bad-media reports for a library.
    async fn media_issues(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library identity whose bad-media reports are returned.")] library_id: ID,
        #[graphql(desc = "Optional review status filter.")] status: Option<
            scryer_interface_media::types::MediaIssueStatusValue,
        >,
        #[graphql(
            desc = "Maximum entries to return; defaults to 100 and is clamped to 1 through 1000."
        )]
        limit: Option<i32>,
        #[graphql(desc = "Rows to skip in newest-first report order.")] offset: Option<i32>,
    ) -> GqlResult<Vec<scryer_interface_media::types::MediaIssuePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let issues = app
            .list_media_issues(
                &actor,
                library_id.as_ref(),
                status.map(media_issue_status),
                limit.unwrap_or(100).clamp(1, 1_000) as usize,
                offset.unwrap_or(0).max(0) as usize,
            )
            .await
            .map_err(to_gql_error)?;
        issues
            .into_iter()
            .map(scryer_interface_media::types::MediaIssuePayload::from_domain)
            .collect::<GqlResult<Vec<_>>>()
    }

    /// List one page of bad-media reports from the selected libraries the viewer can manage.
    async fn media_issue_queue(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Selected library identities. Libraries the viewer cannot manage are omitted."
        )]
        library_ids: Vec<ID>,
        #[graphql(desc = "Optional review status filter.")] status: Option<
            scryer_interface_media::types::MediaIssueStatusValue,
        >,
        #[graphql(desc = "Only reports from this user, when supplied.")] reporter_user_id: Option<
            ID,
        >,
        #[graphql(
            desc = "Maximum entries to return; defaults to 25 and is clamped to 1 through 200."
        )]
        limit: Option<i32>,
        #[graphql(desc = "Rows to skip in newest-first report order.")] offset: Option<i32>,
    ) -> GqlResult<Vec<scryer_interface_media::types::MediaIssuePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let library_ids = library_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let issues = app
            .list_media_issue_queue(
                &actor,
                &library_ids,
                status.map(media_issue_status),
                reporter_user_id.as_ref().map(ID::as_ref),
                limit.unwrap_or(25).clamp(1, 200) as usize,
                offset.unwrap_or(0).max(0) as usize,
            )
            .await
            .map_err(to_gql_error)?;
        issues
            .into_iter()
            .map(scryer_interface_media::types::MediaIssuePayload::from_domain)
            .collect::<GqlResult<Vec<_>>>()
    }
}

fn media_issue_status(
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

#[allow(clippy::too_many_arguments)]
#[Object]
impl ActivityQueries {
    /// Return grab, upgrade, import, and failure counts for a trailing window and the window before it.
    async fn dashboard_activity_stats(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            default = 24,
            desc = "Length of each window in hours; defaults to 24 and is clamped to 1 through 168."
        )]
        window_hours: i64,
    ) -> GqlResult<DashboardActivityStatsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let stats = app
            .dashboard_activity_stats(&actor, window_hours)
            .await
            .map_err(to_gql_error)?;
        Ok(from_dashboard_activity_stats(stats))
    }

    /// List recent activity events with zero-based offset pagination.
    async fn activity_events(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Maximum events to return; defaults to 100.")] limit: Option<i32>,
        #[graphql(desc = "Number of events to skip; defaults to 0.")] offset: Option<i32>,
    ) -> GqlResult<Vec<ActivityEventPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let events = app
            .recent_activity(
                &actor,
                limit.unwrap_or(100) as i64,
                offset.unwrap_or(0) as i64,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(events.into_iter().map(from_activity_event).collect())
    }

    /// List audit events visible to the caller, filtered by event type, title, facet, sequence, and limit.
    async fn audit_log(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Optional event types to include; omitted includes all visible types.")]
        event_types: Option<Vec<DomainEventTypeValue>>,
        #[graphql(desc = "Include only events for this title ID.")] title_id: Option<ID>,
        #[graphql(desc = "Include only events for this media facet.")] facet: Option<
            MediaFacetValue,
        >,
        #[graphql(desc = "Return events after this exclusive sequence number.")]
        after_sequence: Option<Long>,
        #[graphql(desc = "Return events before this exclusive sequence number.")]
        before_sequence: Option<Long>,
        #[graphql(
            desc = "Maximum events to return; defaults to 100 and is clamped to 1 through 500."
        )]
        limit: Option<i32>,
    ) -> GqlResult<Vec<DomainEventEnvelopePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let filter = scryer_domain::DomainEventFilter {
            event_types: event_types.map(|types| {
                types
                    .into_iter()
                    .map(DomainEventTypeValue::into_domain)
                    .collect()
            }),
            title_id: title_id.map(String::from),
            facet: facet.map(MediaFacetValue::into_domain),
            stream_id: None,
            media_request_ids: None,
            after_sequence: after_sequence.map(|value| value.0),
            before_sequence: before_sequence.map(|value| value.0),
            limit: limit.unwrap_or(100).clamp(1, 500) as usize,
        };
        let events = app.audit_log(&actor, &filter).await.map_err(to_gql_error)?;
        Ok(events.into_iter().map(from_domain_event).collect())
    }

    /// List active library scan sessions visible to the caller.
    async fn active_library_scans(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<LibraryScanProgressPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let sessions = app
            .active_library_scans(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(sessions
            .into_iter()
            .map(from_library_scan_session)
            .collect())
    }

    /// Recover an active or completed scan snapshot visible to the caller.
    async fn library_scan_session(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the active or completed library scan to recover.")] session_id: ID,
    ) -> GqlResult<Option<LibraryScanProgressPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .library_scan_session(&actor, session_id.as_str())
            .await
            .map_err(to_gql_error)?
            .map(from_library_scan_session))
    }

    /// Poll deprecated external movie or series source warmup status for one session.
    #[graphql(deprecation = "use externalImportWarmupStatus")]
    async fn external_import_arr_source_warmup_status(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "External movie or series source warmup session ID to poll.")] session_id: ID,
    ) -> GqlResult<ExternalImportMonitorWarmupProgressPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.maintain_external_import_arr_source_sessions(&actor)
            .await
            .map_err(to_gql_error)?;
        let session_id = String::from(session_id);
        let snapshot = app
            .get_external_import_monitor_warmup_status(&actor, &session_id)
            .await
            .map_err(to_gql_error)?;
        Ok(from_external_import_monitor_warmup_progress(snapshot))
    }

    /// Poll warmup status for one external movie, series, or indexer discovery session.
    async fn external_import_warmup_status(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Warmup session ID to poll.")] session_id: ID,
    ) -> GqlResult<ExternalImportMonitorWarmupProgressPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.maintain_external_import_arr_source_sessions(&actor)
            .await
            .map_err(to_gql_error)?;
        let session_id = String::from(session_id);
        let snapshot = app
            .get_external_import_monitor_warmup_status(&actor, &session_id)
            .await
            .map_err(to_gql_error)?;
        Ok(from_external_import_monitor_warmup_progress(snapshot))
    }

    /// Aggregate Arr-source warmup progress; an empty list returns completed status with zero totals.
    async fn external_import_aggregate_warmup_progress(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "External movie or series source warmup session IDs to aggregate; an empty list returns COMPLETED with zero totals."
        )]
        input: ExternalImportAggregateWarmupProgressInput,
    ) -> GqlResult<ExternalImportAggregateWarmupProgressPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.maintain_external_import_arr_source_sessions(&actor)
            .await
            .map_err(to_gql_error)?;
        if input.source_warmup_session_ids.is_empty() {
            return Ok(ExternalImportAggregateWarmupProgressPayload {
                status: ExternalImportMonitorWarmupStatusValue::Completed,
                titles_total_known: true,
                titles_fetched: 0,
                titles_total: 0,
                error_message: None,
            });
        }

        let mut status = ExternalImportMonitorWarmupStatusValue::Completed;
        let mut titles_total_known = true;
        let mut titles_fetched = 0i32;
        let mut titles_total = 0i32;
        let mut error_message = None;

        for session_id in input.source_warmup_session_ids {
            let session_id_string = session_id.to_string();
            let snapshot = app
                .get_external_import_monitor_warmup_status(&actor, &session_id_string)
                .await
                .map_err(to_gql_error)?;
            let source = app
                .external_import_arr_source_warmup_result(&actor, &session_id_string)
                .await
                .map_err(to_gql_error)?;
            let (known, fetched, total) = match source.kind {
                AppArrSourceKind::Radarr => (
                    snapshot.movies_total_known,
                    snapshot.movies_progress.completed,
                    snapshot.movies_progress.total,
                ),
                AppArrSourceKind::Sonarr => (
                    snapshot.series_total_known,
                    snapshot.series_progress.completed,
                    snapshot.series_progress.total,
                ),
            };
            titles_total_known &= known;
            titles_fetched = titles_fetched.saturating_add(fetched);
            titles_total = titles_total.saturating_add(total);

            match snapshot.status {
                ExternalImportMonitorWarmupStatus::Failed => {
                    status = ExternalImportMonitorWarmupStatusValue::Failed;
                    error_message = snapshot.error_message;
                }
                ExternalImportMonitorWarmupStatus::Canceled
                    if status != ExternalImportMonitorWarmupStatusValue::Failed =>
                {
                    status = ExternalImportMonitorWarmupStatusValue::Canceled;
                    error_message = snapshot.error_message;
                }
                ExternalImportMonitorWarmupStatus::Queued
                | ExternalImportMonitorWarmupStatus::Running
                    if matches!(status, ExternalImportMonitorWarmupStatusValue::Completed) =>
                {
                    status = ExternalImportMonitorWarmupStatusValue::Running;
                }
                _ => {}
            }
        }

        Ok(ExternalImportAggregateWarmupProgressPayload {
            status,
            titles_total_known,
            titles_fetched,
            titles_total,
            error_message,
        })
    }

    /// Return pending-import counts visible to the caller.
    async fn pending_import_counts(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<PendingImportCountsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let counts = app
            .pending_import_counts(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_pending_import_counts(counts))
    }

    /// Return navigation counts while omitting categories the caller is not authorized to view.
    async fn navigation_badge_counts(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<NavigationBadgeCountsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        // Every open tab polls this every 30 seconds. It is answered from the
        // cached badge facts, filtered to the actor in memory; the counting
        // itself happens off this path.
        let counts = app
            .navigation_badge_counts(&actor)
            .await
            .map_err(to_gql_error)?;

        Ok(NavigationBadgeCountsPayload {
            pending_import_counts: from_pending_import_counts(counts.pending_imports),
            pending_media_request_counts: from_media_request_counts(counts.pending_media_requests),
            activity_import_count: counts.activity_import_count as i32,
            plugin_update_count: counts.plugin_update_count as i32,
            plugin_blocked_count: counts.plugin_blocked_count as i32,
        })
    }

    /// List pending imports by facet, library scope, status, and offset pagination.
    async fn pending_imports(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media facet whose pending imports are returned.")] facet: MediaFacetValue,
        #[graphql(
            desc = "Library IDs to restrict the result; omitted or empty includes all permitted libraries."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(desc = "Pending-import status to include.")] status: PendingImportStatusValue,
        #[graphql(
            default = 50,
            desc = "Maximum items to return; defaults to 50 and is clamped to 0 through 500."
        )]
        limit: i64,
        #[graphql(default = 0, desc = "Number of matching items to skip; defaults to 0.")]
        offset: i64,
    ) -> GqlResult<PendingImportConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let connection = app
            .pending_imports(
                &actor,
                facet.into_domain(),
                optional_ids_to_strings(library_ids),
                status.into_application(),
                limit,
                offset,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_pending_import_connection(connection, offset).map_err(to_gql_error)?)
    }

    /// Search metadata candidates for one pending import.
    async fn pending_import_title_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending-import ID whose title candidates are searched.")]
        pending_import_id: ID,
        #[graphql(desc = "Text used to search metadata candidates.")] query: String,
        #[graphql(default = 8, desc = "Maximum candidates to return; defaults to 8.")] limit: i32,
        #[graphql(
            default_with = "\"eng\".to_string()",
            desc = "Metadata language code; defaults to \"eng\"."
        )]
        language: String,
        #[graphql(desc = "Release year filter, when supplied.")] year: Option<i32>,
    ) -> GqlResult<Vec<MetadataSearchItemPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pending_import_id = String::from(pending_import_id);
        let results = app
            .pending_import_title_search(&actor, &pending_import_id, &query, limit, &language, year)
            .await
            .map_err(to_gql_error)?;
        Ok(results
            .into_iter()
            .map(|candidate| {
                let mut payload = from_metadata_search_item(&app, candidate.item);
                payload.existing_title_id = candidate.existing_title_id.map(ID::from);
                payload
            })
            .collect())
    }

    /// Preview the title binding for one pending import without applying it.
    async fn pending_import_binding_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending-import ID whose title binding is previewed.")] pending_import_id: ID,
    ) -> GqlResult<PendingImportBindingPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pending_import_id = String::from(pending_import_id);
        let preview = app
            .preview_title_bound_pending_import(&actor, &pending_import_id)
            .await
            .map_err(to_gql_error)?;
        Ok(PendingImportBindingPreviewPayload {
            title: from_title(&app, preview.title),
            file: PendingImportBindingFilePreviewPayload {
                file_path: preview.file.file_path,
                file_name: preview.file.file_name,
                size_bytes: Long::from(preview.file.size_bytes),
                parsed_season: preview.file.parsed_season.map(|value| value as i32),
                parsed_episodes: preview
                    .file
                    .parsed_episodes
                    .into_iter()
                    .map(|value| value as i32)
                    .collect(),
                parsed_absolute_numbers: preview
                    .file
                    .parsed_absolute_numbers
                    .into_iter()
                    .map(|value| value as i32)
                    .collect(),
                suggested_episode_ids: preview
                    .file
                    .suggested_episode_ids
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            },
            available_episodes: preview
                .available_episodes
                .into_iter()
                .map(|episode| from_episode(&app, episode))
                .collect(),
        })
    }
}

#[allow(clippy::too_many_arguments)]
#[Object]
impl JobAndDownloadQueries {
    /// List job definitions visible to the caller.
    async fn jobs(&self, ctx: &Context<'_>) -> GqlResult<Vec<JobDefinitionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let jobs = app.list_jobs(&actor).await.map_err(to_gql_error)?;
        Ok(jobs.into_iter().map(from_job_definition).collect())
    }

    /// List currently active job runs visible to the caller.
    async fn active_job_runs(&self, ctx: &Context<'_>) -> GqlResult<Vec<JobRunPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let runs = app.active_job_runs(&actor).await.map_err(to_gql_error)?;
        Ok(runs.into_iter().map(from_job_run).collect())
    }

    /// The background services of this process and what each is doing. Empty
    /// for callers without the system-settings permission.
    async fn services(&self, ctx: &Context<'_>) -> GqlResult<Vec<ServiceStatusPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let services = app.list_services(&actor).await.map_err(to_gql_error)?;
        Ok(services
            .into_iter()
            .map(ServiceStatusPayload::from_application)
            .collect())
    }

    /// List recent runs for one job key, or for one scheduled script when the key is
    /// `CUSTOM_JOB`; the limit defaults to 10 and is clamped to 1 through 500.
    async fn job_runs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Job key whose runs should be listed.")] job_key: JobKeyValue,
        #[graphql(
            desc = "Scheduled script whose runs should be listed; required with `CUSTOM_JOB` and rejected with any other key."
        )]
        custom_job_id: Option<ID>,
        #[graphql(
            desc = "Maximum runs to return; defaults to 10 and is clamped to 1 through 500."
        )]
        limit: Option<i32>,
    ) -> GqlResult<Vec<JobRunPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let limit = limit.unwrap_or(10).clamp(1, JOB_RUNS_MAX_LIMIT) as usize;
        let runs = match (job_key, custom_job_id) {
            (JobKeyValue::CustomJob, Some(custom_job_id)) => {
                app.list_custom_job_runs(&actor, custom_job_id.as_str(), limit)
                    .await
            }
            (JobKeyValue::CustomJob, None) => Err(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_CUSTOM_JOB_ID_REQUIRED,
                "customJobId is required for CUSTOM_JOB",
            )),
            (_, Some(_)) => Err(AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_CUSTOM_JOB_ID_UNEXPECTED,
                "customJobId is only accepted with CUSTOM_JOB",
            )),
            (job_key, None) => {
                app.list_job_runs(&actor, job_key.into_application(), limit)
                    .await
            }
        }
        .map_err(to_gql_error)?;
        Ok(runs.into_iter().map(from_job_run).collect())
    }

    /// List recent job runs, newest first; the limit defaults to 50 and is
    /// clamped to 1 through 500.
    async fn recent_job_runs(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Maximum runs to return; defaults to 50 and is clamped to 1 through 500."
        )]
        limit: Option<i32>,
        #[graphql(desc = "Which runs to keep; omitted keeps every run.")] filter: Option<
            JobRunHistoryFilterInput,
        >,
        #[graphql(desc = "The last run of the previous page; omitted starts at the newest run.")]
        before: Option<JobRunCursorInput>,
    ) -> GqlResult<Vec<JobRunPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let filter = filter.unwrap_or_default();
        let mut statuses = filter
            .statuses
            .unwrap_or_default()
            .into_iter()
            .map(IntoApplication::into_application)
            .collect::<Vec<scryer_application::JobRunStatus>>();
        statuses.sort_by_key(|status| status.as_str());
        statuses.dedup();
        let mut trigger_sources = filter
            .trigger_sources
            .unwrap_or_default()
            .into_iter()
            .map(IntoApplication::into_application)
            .collect::<Vec<scryer_application::JobTriggerSource>>();
        trigger_sources.sort_by_key(|source| source.as_str());
        trigger_sources.dedup();
        let filter = scryer_application::JobRunHistoryFilter {
            job_key: filter.job_key.map(IntoApplication::into_application),
            statuses,
            trigger_sources,
            exclude_service_passes: filter.exclude_service_passes.unwrap_or(false),
        };
        let before = before.map(|cursor| (cursor.started_at, cursor.id.to_string()));
        let runs = app
            .list_job_run_history(
                &actor,
                &filter,
                before,
                limit.unwrap_or(50).clamp(1, JOB_RUNS_MAX_LIMIT) as usize,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(runs.into_iter().map(from_job_run).collect())
    }

    /// List failed runs of long-running jobs nobody dismissed, newest first. A
    /// system settings manager sees every one, anyone else their own.
    async fn failed_job_runs(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Maximum runs to return; defaults to 50 and is clamped to 1 through 500."
        )]
        limit: Option<i32>,
    ) -> GqlResult<Vec<JobRunPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let runs = app
            .list_failed_long_running_job_runs(
                &actor,
                limit.unwrap_or(50).clamp(1, JOB_RUNS_MAX_LIMIT) as usize,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(runs.into_iter().map(from_job_run).collect())
    }

    /// List the most recent run of each scheduled job; jobs that have never run are absent.
    async fn latest_job_runs(&self, ctx: &Context<'_>) -> GqlResult<Vec<JobRunPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let runs = app
            .list_latest_job_runs(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(runs.into_iter().map(from_job_run).collect())
    }

    /// Return discovery home results using optional facet, filter, and pagination input.
    async fn discovery_home(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Facet, filters, and pagination; omitted uses service defaults.")]
        input: Option<DiscoveryHomeInput>,
    ) -> GqlResult<DiscoveryHomePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let query = discovery_home_query_from_input(input).map_err(to_gql_error)?;
        let result = app
            .discovery_home_projected(
                &actor,
                query,
                scryer_application::DiscoveryHomeProjection {
                    full_cards: [
                        "publicSections",
                        "personalizedSections",
                        "completeCollection",
                        "heroItem",
                    ]
                    .iter()
                    .any(|field| ctx.look_ahead().field(field).exists()),
                    hero: ctx.look_ahead().field("heroItem").exists(),
                    browse_labels: ctx.look_ahead().field("browseLabels").exists(),
                    facets: ctx.look_ahead().field("facets").exists(),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_discovery_home(&app, result))
    }

    /// Return discovery home cards using optional facet, filter, and pagination input.
    async fn discovery_home_cards(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Facet, filters, and pagination; omitted uses service defaults.")]
        input: Option<DiscoveryHomeInput>,
    ) -> GqlResult<DiscoveryHomeCardsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let query = discovery_home_query_from_input(input).map_err(to_gql_error)?;
        let result = app
            .discovery_home_projected(
                &actor,
                query,
                scryer_application::DiscoveryHomeProjection {
                    full_cards: false,
                    hero: ctx.look_ahead().field("heroItem").exists(),
                    browse_labels: ctx.look_ahead().field("browseLabels").exists(),
                    facets: false,
                },
            )
            .await
            .map_err(to_gql_error)?;
        from_discovery_home_cards(&app, result).map_err(to_gql_error)
    }

    /// Return discovery home filter options for an optional facet and library scope.
    async fn discovery_home_filter_options(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Facet and library scope for filter options; omitted uses service defaults."
        )]
        input: Option<DiscoveryHomeFilterOptionsInput>,
    ) -> GqlResult<DiscoveryHomeFilterOptionsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let options = app
            .discovery_home_filter_options(
                &actor,
                discovery_home_filter_options_query_from_input(input),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_discovery_home_filter_options(options))
    }

    /// Return the distinct stored values of one discovery value field over the titles the caller's discovery shows, for a filter picker, sorted and capped at 2000.
    async fn discovery_value_options(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The value field to list.")] field: DiscoveryValueFieldValue,
        #[graphql(desc = "Public, personalized and unresolved scope; omitted uses defaults.")]
        input: Option<DiscoveryHomeFilterOptionsInput>,
    ) -> GqlResult<Vec<String>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.discovery_value_options(
            &actor,
            discovery_home_filter_options_query_from_input(input),
            mappers::discovery_value_field(field),
        )
        .await
        .map_err(to_gql_error)
    }

    /// List discovery items using optional filters, sorting, and pagination.
    async fn discovery_items(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Discovery filters, sorting, and pagination; omitted uses service defaults."
        )]
        input: Option<DiscoveryItemsInput>,
    ) -> GqlResult<DiscoveryItemsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let query = discovery_items_query_from_input(input).map_err(to_gql_error)?;
        let result = app
            .discovery_items(&actor, query)
            .await
            .map_err(to_gql_error)?;
        from_discovery_items_result(&app, result).map_err(to_gql_error)
    }

    /// Fetch one discovery item by identity and scope, returning null when unavailable.
    async fn discovery_item_detail(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Discovery item identity and scope used for the lookup.")]
        input: DiscoveryItemDetailInput,
    ) -> GqlResult<Option<DiscoveryItemPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let item = app
            .discovery_item_detail(&actor, discovery_item_detail_query_from_input(input))
            .await
            .map_err(to_gql_error)?;
        Ok(item.map(|item| from_discovery_item(&app, item)))
    }

    /// Return catalog discovery results for the requested target and filters.
    async fn catalog_discovery(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Catalog target, filters, sorting, and pagination.")]
        input: CatalogDiscoveryInput,
    ) -> GqlResult<CatalogDiscoveryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let result = app
            .catalog_discovery(&actor, catalog_discovery_query_from_input(input))
            .await
            .map_err(to_gql_error)?;
        Ok(from_catalog_discovery(&app, result))
    }

    /// Titles related to one anchor, owned or not, and the neighbourhoods they fall into. Owned results carry resolvedTitleId; nothing is filtered out for being in the library.
    async fn discovery_neighbors(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Anchor whose related titles are returned.")]
        input: DiscoveryNeighborsInput,
    ) -> GqlResult<DiscoveryNeighborsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let neighbors = app
            .discovery_neighbors(&actor, discovery_neighbors_query_from_input(input))
            .await
            .map_err(to_gql_error)?;
        Ok(from_discovery_neighbors(&app, neighbors))
    }

    /// Return a facet's library graph: how the viewer's owned titles relate,
    /// limited to titles the viewer can see. Null when personalized discovery
    /// is off, the viewer can see none of the requested libraries, or no graph
    /// has been built yet.
    async fn library_graph(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Facet and optional library scope of the graph.")]
        input: LibraryGraphInput,
    ) -> GqlResult<Option<LibraryGraph>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let graph = app
            .library_graph(&actor, library_graph_query_from_input(input))
            .await
            .map_err(to_gql_error)?;
        Ok(graph.map(from_library_graph))
    }

    /// Estimate whether each manual-import candidate would upgrade the episodes it is mapped to; requires the selection's owner with import resolution on its library. Read-only: nothing is queued or imported.
    async fn manual_import_verdicts(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Selection ID from beginManualImportSelection.")] selection_id: ID,
        #[graphql(
            desc = "Candidates and the episodes each is mapped to; at most 2000 candidates and 500 episodes per candidate."
        )]
        files: Vec<ManualImportVerdictRequestInput>,
    ) -> GqlResult<Vec<ManualImportVerdictPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let rows = scryer_application::manual_import_verdicts(
            &app,
            &actor,
            selection_id.as_str(),
            files
                .into_iter()
                .map(|file| {
                    Ok(scryer_application::ManualImportVerdictRequest {
                        candidate_id: file.candidate_id.to_string(),
                        episode_ids: file.episode_ids.into_iter().map(String::from).collect(),
                        profile_slot: file
                            .quality_profile_key
                            .as_deref()
                            .map(scryer_application::parse_quality_profile_key)
                            .transpose()
                            .map_err(to_gql_error)?,
                    })
                })
                .collect::<GqlResult<Vec<_>>>()?,
        )
        .await
        .map_err(to_gql_error)?;
        Ok(rows
            .into_iter()
            .map(|row| ManualImportVerdictPayload {
                candidate_id: row.candidate_id.into(),
                episode_ids: row.episode_ids.into_iter().map(Into::into).collect(),
                verdict: row.verdict.map(|verdict| match verdict {
                    scryer_application::ManualImportVerdict::Upgrade => {
                        ManualImportVerdictValue::Upgrade
                    }
                    scryer_application::ManualImportVerdict::Equal => {
                        ManualImportVerdictValue::Equal
                    }
                    scryer_application::ManualImportVerdict::Downgrade => {
                        ManualImportVerdictValue::Downgrade
                    }
                    scryer_application::ManualImportVerdict::NoCurrentFile => {
                        ManualImportVerdictValue::NoCurrentFile
                    }
                }),
                estimated_score: row.estimated_score,
                current_file: row.current_file.map(|file| ManualImportCurrentFilePayload {
                    quality: file.quality,
                    release_group: file.release_group,
                    score: file.score,
                }),
            })
            .collect())
    }

    /// Return a bounded download queue page with readiness, revision, staleness, filters, and stable sorting metadata.
    async fn download_queue_page(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            default = 50,
            desc = "Number of queue items to return; defaults to 50 and is clamped to 1 through 200."
        )]
        limit: i32,
        #[graphql(
            default = 0,
            desc = "Number of matching queue items to skip; defaults to 0 and negative values become 0."
        )]
        offset: i32,
        #[graphql(
            desc = "Activity states to include; omitted includes all states and an empty list returns no rows."
        )]
        filters: Option<Vec<DownloadActivityFilterValue>>,
        #[graphql(
            desc = "Download-client IDs to include; omitted includes all clients and an empty list returns no rows."
        )]
        client_ids: Option<Vec<ID>>,
        #[graphql(
            default = true,
            desc = "When true, include only downloads submitted by Scryer; defaults to true."
        )]
        scryer_submitted_only: bool,
        #[graphql(desc = "Include only queue items for this title ID.")] title_id: Option<ID>,
        #[graphql(
            default_with = "DownloadQueueSortKeyValue::Status",
            desc = "Queue sort key; defaults to Status."
        )]
        sort_key: DownloadQueueSortKeyValue,
        #[graphql(
            default_with = "SortDirectionValue::Asc",
            desc = "Queue sort direction; defaults to Asc."
        )]
        sort_direction: SortDirectionValue,
    ) -> GqlResult<DownloadQueuePagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let page = app
            .list_download_queue_page(
                &actor,
                limit.clamp(1, 200) as usize,
                offset.max(0) as usize,
                filters.map(|filters| {
                    filters
                        .into_iter()
                        .map(DownloadActivityFilterValue::into_application)
                        .collect()
                }),
                client_ids.map(|ids| ids.into_iter().map(String::from).collect()),
                scryer_submitted_only,
                title_id.as_ref().map(|id| id.as_ref()),
                scryer_application::DownloadHistorySort {
                    key: sort_key.into_application(),
                    direction: sort_direction.into_application(),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_download_queue_page(page))
    }

    /// Return queued and active filesystem import operations. Idle worker capacity is never included.
    async fn active_import_streams(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<ActiveImportStreamPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let streams = app
            .list_active_import_streams(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(streams.into_iter().map(from_active_import_stream).collect())
    }

    /// What removing one download from its client may do with its files.
    async fn download_removal_options(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Download client identity of the download being removed.")]
        input: DownloadRemovalOptionsInput,
    ) -> GqlResult<DownloadRemovalOptionsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let options = app
            .download_removal_options(
                &actor,
                input.client_id.as_deref().map(String::as_str),
                &input.client_type,
                &input.download_client_item_id,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(DownloadRemovalOptionsPayload {
            delete_files_available: options.delete_files_available,
            delete_files_unavailable_reason: options
                .delete_files_unavailable_reason
                .map(str::to_string),
            delete_files_by_default: options.delete_files_by_default,
        })
    }

    /// Deprecated download activity listing without pagination or queue readiness metadata.
    #[graphql(deprecation = "use downloadQueuePage")]
    async fn download_queue(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Include all activity types instead of the default active subset; defaults to false."
        )]
        include_all_activity: Option<bool>,
        #[graphql(desc = "Include history-only activity; defaults to false.")]
        include_history_only: Option<bool>,
        #[graphql(desc = "Include import activity; defaults to false.")]
        include_import_activity: Option<bool>,
        #[graphql(desc = "Include only activity for this title ID.")] title_id: Option<ID>,
        #[graphql(desc = "Activity state filter; defaults to All.")] activity_filter: Option<
            DownloadActivityFilterValue,
        >,
    ) -> GqlResult<Vec<DownloadQueueItemPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let items = match title_id {
            Some(title_id) => {
                app.list_download_queue_for_title(
                    &actor,
                    title_id.as_ref(),
                    include_all_activity.unwrap_or(false),
                    include_history_only.unwrap_or(false),
                    include_import_activity.unwrap_or(false),
                    activity_filter
                        .unwrap_or(DownloadActivityFilterValue::All)
                        .into_application(),
                )
                .await
            }
            None => {
                app.list_download_queue(
                    &actor,
                    include_all_activity.unwrap_or(false),
                    include_history_only.unwrap_or(false),
                    include_import_activity.unwrap_or(false),
                    activity_filter
                        .unwrap_or(DownloadActivityFilterValue::All)
                        .into_application(),
                )
                .await
            }
        }
        .map_err(to_gql_error)?;
        Ok(items.into_iter().map(from_download_queue_item).collect())
    }

    /// List a bounded page of download-import activity; the limit defaults to 50 and is clamped to 1 through 100.
    async fn download_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Number of import records to return; defaults to 50 and is clamped to 1 through 100."
        )]
        limit: Option<i32>,
        #[graphql(
            desc = "Number of matching import records to skip; defaults to 0 and negative values become 0."
        )]
        offset: Option<i32>,
        #[graphql(desc = "Import activity filter; defaults to All.")] filter: Option<
            DownloadImportFilterValue,
        >,
    ) -> GqlResult<DownloadImportPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let limit = limit.unwrap_or(50).clamp(1, 100) as usize;
        let offset = offset.unwrap_or(0).max(0) as usize;
        let page = app
            .list_download_import_page(
                &actor,
                limit,
                offset,
                filter
                    .unwrap_or(DownloadImportFilterValue::All)
                    .into_application(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_download_import_page(page))
    }

    /// List a bounded page of download history with optional client, activity, and sort filters.
    async fn download_history(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Number of history records to return; defaults to 50 and is clamped to 1 through 50."
        )]
        limit: Option<i32>,
        #[graphql(
            desc = "Number of matching history records to skip; defaults to 0 and negative values become 0."
        )]
        offset: Option<i32>,
        #[graphql(
            desc = "History activity filters; omitted includes all states and an empty list returns no rows."
        )]
        filters: Option<Vec<DownloadHistoryFilterValue>>,
        #[graphql(
            desc = "Download-client IDs to include; omitted includes all clients and an empty list returns no rows."
        )]
        client_ids: Option<Vec<ID>>,
        #[graphql(
            desc = "When true, include only downloads submitted by Scryer; defaults to false."
        )]
        scryer_submitted_only: Option<bool>,
        #[graphql(desc = "History sort key; omitted uses the service default.")] sort_key: Option<
            DownloadHistorySortKeyValue,
        >,
        #[graphql(desc = "Sort direction when a sort key is supplied; defaults to Asc.")]
        sort_direction: Option<SortDirectionValue>,
    ) -> GqlResult<DownloadHistoryPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let limit = limit.unwrap_or(50).clamp(1, 50) as usize;
        let offset = offset.unwrap_or(0).max(0) as usize;
        let sort = sort_key.map(|key| scryer_application::DownloadHistorySort {
            key: key.into_application(),
            direction: sort_direction
                .unwrap_or(SortDirectionValue::Asc)
                .into_application(),
        });
        let page = app
            .list_download_history_page(
                &actor,
                limit,
                offset,
                filters.map(|filters| {
                    filters
                        .into_iter()
                        .map(DownloadHistoryFilterValue::into_application)
                        .collect()
                }),
                client_ids.map(|ids| ids.into_iter().map(String::from).collect()),
                scryer_submitted_only.unwrap_or(false),
                sort,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_download_history_page(page))
    }
}

/// Title counts and indexer activity shown on the dashboard.
#[derive(SimpleObject)]
struct DashboardSummaryPayload {
    /// Number of movie titles.
    titles_movie: i32,
    /// Number of series titles.
    titles_series: i32,
    /// Number of anime titles.
    titles_anime: i32,
    /// Recent activity and reported API usage for each indexer.
    indexer_stats: Vec<DashboardIndexerStatsPayload>,
}

/// Recent activity and API usage for one indexer.
#[derive(SimpleObject)]
struct DashboardIndexerStatsPayload {
    /// Indexer configuration identifier.
    indexer_id: ID,
    /// Indexer display name.
    indexer_name: String,
    /// Number of queries in the last 24 hours.
    #[graphql(name = "queriesLast24H")]
    queries_last_24h: i32,
    /// Number of failed queries in the last 24 hours.
    #[graphql(name = "failedLast24H")]
    failed_last_24h: i32,
    /// Number of grabs in the last 24 hours.
    #[graphql(name = "grabsLast24H")]
    grabs_last_24h: i32,
    /// Current API usage reported by the indexer, when available.
    api_current: Option<i32>,
    /// API usage limit reported by the indexer, when available.
    api_max: Option<i32>,
}

/// Classification of a completed dashboard import.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
enum DashboardImportKindValue {
    /// Completed import without a more specific classification.
    Imported,
    /// A newly imported media file.
    NewImport,
    /// An import that upgraded existing media.
    Upgrade,
}

/// One recent completed import shown on the dashboard.
#[derive(SimpleObject)]
struct DashboardRecentImportPayload {
    /// Import history identifier.
    id: ID,
    /// Associated title identifier, when available.
    title_id: Option<ID>,
    /// Associated title display name, when available.
    title_name: Option<String>,
    /// Associated library identifier, when available.
    library_id: Option<ID>,
    /// Media facet of the associated title.
    facet: Option<MediaFacetValue>,
    /// Poster image URL for the associated title.
    poster_url: Option<String>,
    /// Associated episode details, when available.
    episode: Option<EpisodePayload>,
    /// Classification of this import.
    kind: DashboardImportKindValue,
    /// Imported media quality label, when available.
    quality: Option<String>,
    /// Imported media size in bytes, when available.
    size_bytes: Option<Long>,
    /// Time the import was recorded.
    occurred_at: DateTime<Utc>,
}

#[allow(clippy::too_many_arguments)]
#[Object]
impl SystemQueries {
    /// Read title counts and indexer activity for the dashboard.
    async fn dashboard_summary(&self, ctx: &Context<'_>) -> GqlResult<DashboardSummaryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let (counts, stats) = app.dashboard_summary(&actor).await.map_err(to_gql_error)?;
        Ok(DashboardSummaryPayload {
            titles_movie: counts.movie as i32,
            titles_series: counts.series as i32,
            titles_anime: counts.anime as i32,
            indexer_stats: stats
                .into_iter()
                .map(|s| DashboardIndexerStatsPayload {
                    indexer_id: s.indexer_id.into(),
                    indexer_name: s.indexer_name,
                    queries_last_24h: s.queries_last_24h as i32,
                    failed_last_24h: s.failed_last_24h as i32,
                    grabs_last_24h: s.grabs_last_24h as i32,
                    api_current: s.api_current.map(|v| v as i32),
                    api_max: s.api_max.map(|v| v as i32),
                })
                .collect(),
        })
    }

    /// List recent completed imports for the dashboard.
    async fn dashboard_recent_imports(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Maximum number of imports to return; defaults to 15 and is limited to 1 through 50."
        )]
        limit: Option<i32>,
    ) -> GqlResult<Vec<DashboardRecentImportPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let items = app
            .dashboard_recent_imports(&actor, limit.unwrap_or(15).clamp(1, 50) as usize)
            .await
            .map_err(to_gql_error)?;
        items
            .into_iter()
            .map(|item| {
                let r = item.record;
                Ok(DashboardRecentImportPayload {
                    id: r.id.into(),
                    title_id: r.title_id.map(Into::into),
                    title_name: r.title_name,
                    library_id: r.library_id.map(Into::into),
                    facet: r.facet.map(MediaFacetValue::from_domain),
                    poster_url: r.poster_url,
                    episode: item.episode.map(|episode| from_episode(&app, episode)),
                    kind: match item.kind {
                        scryer_application::DashboardImportKind::Imported => {
                            DashboardImportKindValue::Imported
                        }
                        scryer_application::DashboardImportKind::NewImport => {
                            DashboardImportKindValue::NewImport
                        }
                        scryer_application::DashboardImportKind::Upgrade => {
                            DashboardImportKindValue::Upgrade
                        }
                    },
                    quality: r.quality,
                    size_bytes: r.size_bytes.map(Long::from),
                    occurred_at: DateTime::parse_from_rfc3339(&r.occurred_at)
                        .map_err(|_| {
                            to_gql_error(scryer_application::AppError::Repository(
                                "Invalid import event timestamp".into(),
                            ))
                        })?
                        .with_timezone(&Utc),
                })
            })
            .collect()
    }

    /// Return the path style supported by the running service.
    async fn runtime_info(&self, ctx: &Context<'_>) -> GqlResult<RuntimeInfoPayload> {
        let _actor = actor_from_ctx(ctx)?;
        Ok(RuntimeInfoPayload {
            runtime_path_style: from_runtime_path_style(RuntimePathStyle::current()),
        })
    }

    /// Return system health details visible to the authenticated caller.
    async fn system_health(&self, ctx: &Context<'_>) -> GqlResult<SystemHealthPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let health = app.system_health(&actor).await.map_err(to_gql_error)?;
        Ok(from_system_health(health))
    }

    /// Return the running Scryer version.
    async fn scryer_version(&self, ctx: &Context<'_>) -> GqlResult<String> {
        let _actor = actor_from_ctx(ctx)?;
        Ok(SCRYER_VERSION.to_string())
    }

    /// Instance-wide feature switches readable by any signed-in user.
    async fn instance_features(&self, ctx: &Context<'_>) -> GqlResult<InstanceFeaturesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let features = app.instance_features(&actor).await.map_err(to_gql_error)?;
        let viewable_facets = if ctx.look_ahead().field("viewableFacets").exists() {
            app.viewable_facets(&actor)
                .await
                .map_err(to_gql_error)?
                .into_iter()
                .map(MediaFacetValue::from_domain)
                .collect()
        } else {
            Vec::new()
        };
        Ok(InstanceFeaturesPayload {
            viewable_facets,
            api_explorer_enabled: features.api_explorer_enabled,
            experimental_features_enabled: features.experimental_features_enabled,
            personalized_discovery_enabled: features.personalized_discovery_enabled,
            transcoding_disabled_by_environment: features.transcoding_disabled_by_environment,
            disabled_facets: features
                .disabled_facets
                .into_iter()
                .map(MediaFacetValue::from_domain)
                .collect(),
            hidden_subsystems: features
                .hidden_subsystems
                .into_iter()
                .map(SubsystemValue::from_domain)
                .collect(),
        })
    }

    /// Return an SMG compatibility notice when the connected SMG version requires attention.
    async fn smg_version_compatibility_notice(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<SmgVersionCompatibilityNoticePayload>> {
        let app = app_from_ctx(ctx)?;
        let _actor = actor_from_ctx(ctx)?;
        let notice = app
            .smg_version_compatibility_notice()
            .await
            .map_err(to_gql_error)?;
        Ok(notice.map(from_smg_version_compatibility_notice))
    }

    /// Return an available Scryer update notice from SMG, if one exists.
    async fn smg_scryer_update_notice(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<SmgScryerUpdateNoticePayload>> {
        let app = app_from_ctx(ctx)?;
        let _actor = actor_from_ctx(ctx)?;
        let notice = app.smg_scryer_update_notice().await.map_err(to_gql_error)?;
        Ok(notice.map(from_smg_scryer_update_notice))
    }

    /// Return application update availability and installation eligibility; requires system-settings management permission.
    async fn application_upgrade_status(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<ApplicationUpgradeStatusPayload> {
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let assessment = application_upgrade_assessment_from_ctx(ctx);
        let app = app_from_ctx(ctx)?;
        let update_notice = app.smg_scryer_update_notice().await.map_err(to_gql_error)?;
        let (active_run, latest_run) = app
            .application_upgrade_job_runs()
            .await
            .map_err(to_gql_error)?;

        Ok(from_application_upgrade_status(
            assessment,
            scryer_application::SCRYER_VERSION.to_string(),
            update_notice,
            active_run,
            latest_run,
        ))
    }

    /// List recycled media items in a bounded page, optionally restricted to library IDs.
    async fn recycled_items(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            default = 500,
            desc = "Number of recycled items to return; defaults to 500 and is clamped to 1 through 500."
        )]
        limit: i32,
        #[graphql(
            default = 0,
            desc = "Number of matching recycled items to skip; defaults to 0 and negative values become 0."
        )]
        offset: i32,
        #[graphql(
            desc = "Library IDs to include; omitted or empty includes all permitted libraries."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(
            desc = "Only files scheduled for automatic deletion within this many hours, including overdue files; clamped to 1 through 72 and sorted soonest first before pagination. Omit for all entries, newest first."
        )]
        deletion_within_hours: Option<i32>,
    ) -> GqlResult<RecycledItemsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let library_ids = library_ids.map(|ids| ids.into_iter().map(|id| id.to_string()).collect());
        let all = match deletion_within_hours {
            Some(hours) => {
                app.list_recycled_items_deleting_within(&actor, library_ids, hours)
                    .await
            }
            None => app.list_recycled_items(&actor, library_ids).await,
        }
        .map_err(to_gql_error)?;
        let total_count = all.len() as i32;
        let limit = limit.clamp(1, 500) as usize;
        let offset = offset.max(0) as usize;
        let mut page = all.into_iter().skip(offset).take(limit).collect::<Vec<_>>();
        if ctx.look_ahead().field("items").field("episodeId").exists() {
            app.populate_recycled_item_episode_ids(&actor, &mut page)
                .await
                .map_err(to_gql_error)?;
        }
        let items = page
            .into_iter()
            .map(|item| {
                Ok(RecycledItemPayload {
                    id: ID::from(item.id),
                    original_path: item.original_path,
                    file_name: item.file_name,
                    size_bytes: Long::from_u64_saturating(item.size_bytes),
                    title_id: item.title_id.map(ID::from),
                    title_name: item.title_name,
                    title_facet: item.title_facet.map(|facet| facet.as_str().to_string()),
                    episode_id: item.episode_id.map(ID::from),
                    reason: item.reason,
                    recycled_at: parse_required_datetime(
                        &item.recycled_at,
                        "recycled item recycled_at",
                    )
                    .map_err(to_gql_error)?,
                    scheduled_deletion_at: parse_required_datetime(
                        &item.scheduled_deletion_at,
                        "recycled item scheduled_deletion_at",
                    )
                    .map_err(to_gql_error)?,
                    media_root: item.media_root,
                    library_id: ID::from(item.library_id),
                    library_name: item.library_name,
                })
            })
            .collect::<GqlResult<Vec<_>>>()?;
        Ok(RecycledItemsPayload { items, total_count })
    }

    /// Read the file-correlated grab, import, upgrade and deletion history for a recycle entry.
    async fn recycled_item_history(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Recycle-bin entry whose history is requested; requires title-management access to its library."
        )]
        id: ID,
    ) -> GqlResult<RecycledItemHistoryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let summary = app
            .recycled_item_history(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        let mut page = from_title_history_page(scryer_application::TitleHistoryPage {
            records: summary.records,
            has_more: false,
        })
        .map_err(to_gql_error)?;
        if ctx
            .look_ahead()
            .field("items")
            .field("qualityProfile")
            .exists()
        {
            name_history_quality_profiles(&app, &actor, &mut page.items)
                .await
                .map_err(to_gql_error)?;
        }
        Ok(RecycledItemHistoryPayload {
            items: page.items,
            truncated: summary.truncated,
        })
    }

    /// Preview restoring recycled items by ID without changing their files.
    async fn preview_restore_recycled_items(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Recycled-item IDs whose restore destinations are previewed; an empty list returns an empty preview."
        )]
        ids: Vec<ID>,
    ) -> GqlResult<RecycleRestorePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let preview = app
            .preview_restore_recycled_items(
                &actor,
                ids.iter().map(|id| id.as_str().to_string()).collect(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(RecycleRestorePreviewPayload {
            fingerprint: preview.fingerprint,
            items: preview
                .items
                .into_iter()
                .map(|item| RecycleRestorePreviewItemPayload {
                    id: ID::from(item.id),
                    original_path: item.original_path,
                    destination_path: item.destination_path,
                    destination_occupied: item.destination_occupied,
                    bad_file_entry_id: item.bad_file_entry_id.map(ID::from),
                })
                .collect(),
        })
    }

    /// List available backups; requires system-settings management permission.
    async fn backups(&self, ctx: &Context<'_>) -> GqlResult<Vec<BackupInfoPayload>> {
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let backups = app.list_backups(&actor).await.map_err(to_gql_error)?;
        backups
            .into_iter()
            .map(from_backup_info)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| to_gql_error(AppError::Repository(error)))
    }

    /// List a bounded page of pending releases with optional title, wanted-item, and status filters.
    async fn pending_releases(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Optional title, wanted-item, and release-status filters; omitted applies no filters."
        )]
        filter: Option<PendingReleaseFilterInput>,
        #[graphql(
            default = 50,
            desc = "Number of pending releases to return; defaults to 50 and is clamped to 1 through 500."
        )]
        limit: i32,
        #[graphql(
            default = 0,
            desc = "Number of matching pending releases to skip; defaults to 0 and negative values become 0."
        )]
        offset: i32,
    ) -> GqlResult<PendingReleasesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let (title_id, wanted_item_id, statuses) = match filter {
            Some(filter) => (
                filter.title_id.map(String::from),
                filter.wanted_item_id.map(String::from),
                filter
                    .statuses
                    .unwrap_or_default()
                    .into_iter()
                    .map(PendingReleaseStatusValue::into_application)
                    .collect::<Vec<_>>(),
            ),
            None => (None, None, Vec::new()),
        };
        let limit = limit.clamp(1, 500);
        let offset = offset.max(0);
        let (releases, total_count) = app
            .list_pending_releases_page(
                &actor,
                title_id,
                wanted_item_id,
                statuses,
                i64::from(limit),
                i64::from(offset),
            )
            .await
            .map_err(to_gql_error)?;
        let items = releases
            .into_iter()
            .map(from_pending_release)
            .collect::<Vec<_>>();
        let has_more = i64::from(offset).saturating_add(items.len() as i64) < total_count;
        Ok(PendingReleasesPayload {
            items,
            has_more,
            total_count: total_count.min(i64::from(i32::MAX)) as i32,
        })
    }

    /// List recent import records; the limit defaults to 50 and is capped at 500.
    async fn import_history(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Number of import records to return; defaults to 50 and is clamped to 1 through 500."
        )]
        limit: Option<i32>,
    ) -> GqlResult<Vec<ImportRecordPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let limit = limit.unwrap_or(50).clamp(1, 500) as usize;
        let records = app
            .list_import_history(&actor, limit)
            .await
            .map_err(to_gql_error)?;
        Ok(records
            .into_iter()
            .map(crate::mappers::from_import_record)
            .collect())
    }

    /// Return the authenticated user payload, or null for an anonymous session; restricted enrollment and password-replacement sessions are rejected.
    async fn me(&self, ctx: &Context<'_>) -> GqlResult<Option<UserPayload>> {
        let auth_context = mfa_verification_from_ctx(ctx);
        if auth_context.session_scope == JwtSessionScope::MfaEnrollment {
            return Err(to_gql_error(AppError::MfaEnrollmentRequired(
                "MFA enrollment must be completed before accessing Scryer".into(),
            )));
        }
        if auth_context.session_scope == JwtSessionScope::PasswordChangeRequired {
            return Err(to_gql_error(AppError::PasswordChangeRequired(
                "password replacement must be completed before accessing Scryer".into(),
            )));
        }

        match current_user_from_ctx(ctx) {
            Some(user) => {
                let app = app_from_ctx(ctx)?;
                let effective_authorization = user.authorization.clone();
                let mut user = app
                    .load_user_for_auth_payload(&user)
                    .await
                    .map_err(to_gql_error)?;
                if auth_context.oauth_authorization_source == OAuthAuthorizationSource::Authless {
                    user.username = "Anonymous".to_string();
                }
                user.authorization = effective_authorization;
                let auth_factor_status = app
                    .user_auth_factor_status(&user.id)
                    .await
                    .map_err(to_gql_error)?;
                Ok(Some(from_user_with_auth_factor_status(
                    user,
                    auth_factor_status,
                )))
            }
            None => Ok(None),
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[Object]
impl AcquisitionQueries {
    /// Return Missing or Cutoff Upgrade targets with activity state and per-scope convergence progress, or the movies awaiting availability.
    async fn wanted_items(
        &self,
        ctx: &Context<'_>,
        #[graphql(default, desc = "Wanted target set to list; defaults to Missing.")]
        wanted_kind: WantedKindValue,
        #[graphql(desc = "Media facet filter, when supplied.")] facet: Option<MediaFacetValue>,
        #[graphql(
            desc = "Library IDs to include; omitted or empty includes all permitted libraries."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(desc = "Title search text, when supplied.")] title_search: Option<String>,
        #[graphql(
            desc = "Conditions on each item's title, the ones the catalog takes; null keeps every item. Narrows the list only, never what is searched."
        )]
        title_filter: Option<TitleCatalogFilterInput>,
        #[graphql(desc = "Keep items of any of these types; null or empty keeps every type.")]
        item_types: Option<Vec<WantedItemTypeValue>>,
        #[graphql(desc = "Drop items of any of these types.")] exclude_item_types: Option<
            Vec<WantedItemTypeValue>,
        >,
        #[graphql(default = 50, desc = "Number of targets to return; defaults to 50.")] limit: i64,
        #[graphql(
            default = 0,
            desc = "Number of matching targets to skip; defaults to 0."
        )]
        offset: i64,
    ) -> GqlResult<WantedItemsListPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let filter = scryer_application::WantedViewFilter {
            title: title_catalog_filter_from_input(
                title_filter,
                scryer_interface_core::refusal::INTERFACE_FILTER_BLANK,
            )
            .map_err(to_gql_error)?,
            item_types: wanted_item_types(item_types),
            exclude_item_types: wanted_item_types(exclude_item_types),
        };
        let (views, total) = app
            .list_wanted_scope_views(
                &actor,
                wanted_kind_to_application(wanted_kind),
                facet.map(MediaFacetValue::into_domain),
                optional_ids_to_strings(library_ids).unwrap_or_default(),
                title_search,
                filter,
                limit,
                offset,
            )
            .await
            .map_err(to_gql_error)?;
        let selection = ExplanationSelection::of(
            ctx.look_ahead()
                .field("items")
                .field("latestReleaseDecision"),
        );
        let items = views
            .into_iter()
            .map(|view| from_wanted_scope_view_selecting(view, selection))
            .collect::<scryer_application::AppResult<Vec<_>>>()
            .map_err(to_gql_error)?;
        let has_more = offset.saturating_add(items.len() as i64) < total;
        Ok(WantedItemsListPayload {
            items,
            total_count: total,
            has_more,
        })
    }

    /// Return one page of cutoff-unmet targets with the full match count and per-item convergence progress.
    async fn cutoff_unmet_titles_page(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media facet filter, when supplied.")] facet: Option<MediaFacetValue>,
        #[graphql(
            desc = "Library IDs to include; omitted or empty includes all permitted libraries."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(desc = "Number of targets to return; negative values become 0.")] limit: i32,
        #[graphql(desc = "Number of matching targets to skip; negative values become 0.")]
        offset: i32,
    ) -> GqlResult<CutoffUnmetTitlesPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let (items, total) = app
            .list_cutoff_unmet_titles_page_with_convergence(
                &actor,
                facet.map(MediaFacetValue::into_domain),
                optional_ids_to_strings(library_ids),
                limit.max(0) as usize,
                offset.max(0) as usize,
            )
            .await
            .map_err(to_gql_error)?;
        // One read of the page's titles' quality profiles, only when selected.
        let quality_profiles = if ctx
            .look_ahead()
            .field("items")
            .field("qualityProfile")
            .exists()
        {
            let title_ids = items
                .iter()
                .map(|(item, _)| item.title_id.clone())
                .collect::<Vec<_>>();
            Some(
                app.title_quality_profiles(&actor, &title_ids)
                    .await
                    .map_err(to_gql_error)?,
            )
        } else {
            None
        };
        let items: Vec<_> = items
            .into_iter()
            .map(|(item, convergence)| {
                from_cutoff_unmet_item(item, convergence, quality_profiles.as_ref())
            })
            .collect();
        let has_more = (offset.max(0) as usize).saturating_add(items.len()) < total;
        Ok(CutoffUnmetTitlesPagePayload {
            items,
            total_count: total as i64,
            has_more,
        })
    }

    /// Return acquisition diagnostics for one title ID.
    async fn title_acquisition_diagnostics(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title ID whose acquisition diagnostics are returned.")] title_id: ID,
    ) -> GqlResult<TitleAcquisitionDiagnosticsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let diagnostics = app
            .title_acquisition_diagnostics(&actor, title_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        let selection = ExplanationSelection::of(ctx.look_ahead().field("recentDecisions"));
        Ok(
            from_title_acquisition_diagnostics_selecting(diagnostics, selection)
                .map_err(to_gql_error)?,
        )
    }

    /// Return the outcome of a finished background grab started with `startGrab`.
    /// The payload is what the matching synchronous mutation would have returned,
    /// and a grab that was refused or failed raises that mutation's error here.
    /// Null while the grab is still running, when the caller did not start it,
    /// and once the outcome is no longer held; outcomes are kept in memory and a
    /// restart drops them, while the job run keeps how the grab ended.
    async fn grab_job_result(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Job run ID returned by `startGrab`.")] id: ID,
    ) -> GqlResult<Option<GrabJobResultPayload>> {
        let actor = actor_from_ctx(ctx)?;
        scryer_interface_media::grab_results::grab_result_for(id.as_ref(), &actor.id).transpose()
    }

    /// Return progress for an interactive acquisition-search job, or null when no such job exists.
    async fn acquisition_search_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Acquisition-search job ID to poll.")] id: ID,
    ) -> GqlResult<Option<AcquisitionSearchJobPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let view = app
            .acquisition_search_job(&actor, id.as_ref())
            .await
            .map_err(to_gql_error)?;
        view.map(from_acquisition_search_job_view)
            .transpose()
            .map_err(to_gql_error)
    }

    // ── Rule Sets ──────────────────────────────────────────────────────

    /// List rule sets visible to the caller.
    async fn rule_sets(&self, ctx: &Context<'_>) -> GqlResult<Vec<RuleSetPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let rule_sets = app.list_rule_sets(&actor).await.map_err(to_gql_error)?;
        Ok(rule_sets
            .into_iter()
            .map(crate::mappers::from_rule_set)
            .collect())
    }

    /// Return one rule set, including its source, when it is visible to the caller.
    async fn rule_set(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Rule-set identity to load.")] id: ID,
    ) -> GqlResult<Option<RuleSetPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let Some(rule_set) = app
            .get_rule_set(&actor, id.as_ref())
            .await
            .map_err(to_gql_error)?
        else {
            return Ok(None);
        };
        let mut payload = crate::mappers::from_rule_set(rule_set);
        if ctx.look_ahead().field("builderModel").exists() {
            payload.builder_model = app
                .get_rule_set_builder_model(&actor, id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(async_graphql::Json);
        }
        Ok(Some(payload))
    }

    /// What the rule builder offers for one rule family (`lifecycle` or
    /// `scoring`): its outputs, how each value is entered and bounded, and
    /// which outputs exclude each other. A family with no schema is refused
    /// with `RULE_BUILDER_FAMILY_UNKNOWN`.
    async fn rule_builder_schema(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Rule family whose builder schema to return.")] family: String,
    ) -> GqlResult<RuleBuilderSchema> {
        actor_from_ctx(ctx)?;
        scryer_application::rule_builder_schema(&family)
            .map(RuleBuilderSchema::from)
            .map_err(to_gql_error)
    }

    // ── Lifecycle Rule Sets ────────────────────────────────────────────

    /// List lifecycle rule sets; requires system-settings management permission.
    async fn lifecycle_rule_sets(&self, ctx: &Context<'_>) -> GqlResult<Vec<LifecycleRuleSet>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        // Details, not bare rows: the payload carries the action and grace
        // period of the revision in force so a list view never has to fetch
        // each rule set again to render them.
        let details = app
            .list_lifecycle_rule_set_details(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(details
            .iter()
            .map(|detail| {
                crate::mappers::from_lifecycle_rule_set(
                    detail,
                    app.lifecycle_rule_next_run_at(&detail.rule_set.id),
                )
            })
            .collect())
    }

    /// Return one lifecycle rule set with the revision currently in force, or null when no such rule set exists.
    async fn lifecycle_rule_set(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Lifecycle rule-set ID to load.")] id: ID,
    ) -> GqlResult<Option<LifecycleRuleSetDetail>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let detail = app
            .get_lifecycle_rule_set(&actor, id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(detail.map(|detail| {
            let next_run_at = app.lifecycle_rule_next_run_at(&detail.rule_set.id);
            crate::mappers::from_lifecycle_rule_set_detail(detail, next_run_at)
        }))
    }

    /// List every stored revision of one lifecycle rule set, newest first.
    async fn lifecycle_rule_revisions(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Lifecycle rule-set ID whose revisions are returned.")] rule_set_id: ID,
    ) -> GqlResult<Vec<LifecycleRuleRevision>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let revisions = app
            .list_lifecycle_rule_revisions(&actor, rule_set_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(revisions
            .into_iter()
            .map(crate::mappers::from_lifecycle_rule_revision)
            .collect())
    }

    /// List lifecycle candidates the lifecycle evaluator has recorded; requires system-settings management permission.
    ///
    /// Candidates are ordered by due time across rules, soonest first, and
    /// none are returned while lifecycle is switched off for the instance.
    async fn lifecycle_candidates(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Return candidates of this rule set only.")] rule_set_id: Option<ID>,
        #[graphql(desc = "Return candidates in these lifecycle states only.")] states: Option<
            Vec<LifecycleCandidateState>,
        >,
        #[graphql(desc = "Return candidates whose subject belongs to this library only.")]
        library_id: Option<ID>,
        #[graphql(
            desc = "Return candidates whose decided actions include at least one of these heads, as their `actions.heads` reports them; a season or episode head matches only a season or episode subject that decided the title head it narrows. A candidate recorded without decided actions matches none. Null or empty applies no action filter."
        )]
        actions: Option<Vec<LifecycleActionHead>>,
        #[graphql(
            desc = "Return candidates of rules currently in one of these states, as the rule list reports them. Null or empty applies no rule-state filter."
        )]
        rule_states: Option<Vec<LifecycleRuleState>>,

        #[graphql(desc = "Maximum number of candidates to return; defaults to 50, at most 200.")]
        limit: Option<i32>,
    ) -> GqlResult<Vec<LifecycleCandidate>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let look_ahead = ctx.look_ahead();
        let skip_sequence_projection = !look_ahead.field("actionSequence").exists()
            && !look_ahead.field("sequenceSteps").exists();

        let candidates = app
            .list_lifecycle_candidates(
                &actor,
                scryer_application::lifecycle_rules::LifecycleCandidateFilter {
                    rule_set_id: rule_set_id.map(String::from),
                    states: states
                        .unwrap_or_default()
                        .into_iter()
                        .map(crate::mappers::lifecycle_candidate_state_into_application)
                        .collect(),
                    library_id: library_id.map(String::from),
                    action_heads: actions
                        .unwrap_or_default()
                        .into_iter()
                        .map(crate::mappers::lifecycle_action_head_into_application)
                        .collect(),
                    rule_states: rule_states
                        .unwrap_or_default()
                        .into_iter()
                        .map(crate::mappers::lifecycle_rule_state_into_application)
                        .collect(),
                    skip_sequence_projection,

                    limit: Some(lifecycle_list_limit(limit)),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(candidates
            .into_iter()
            .map(crate::mappers::from_lifecycle_candidate)
            .collect())
    }

    /// List recorded lifecycle evaluation runs, newest first.
    ///
    /// Runs carry counts and timing rather than subjects, so the result-display
    /// gate does not hide them: they are how an operator sees that dark
    /// evaluation is working at all.
    async fn lifecycle_evaluation_runs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Return runs of this rule set only.")] rule_set_id: Option<ID>,
        #[graphql(desc = "Maximum number of runs to return; defaults to 50, at most 200.")]
        limit: Option<i32>,
    ) -> GqlResult<Vec<LifecycleEvaluationRun>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let runs = app
            .list_lifecycle_evaluation_runs(
                &actor,
                rule_set_id.as_ref().map(|id| id.as_str()),
                Some(lifecycle_list_limit(limit)),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(runs
            .into_iter()
            .map(crate::mappers::from_lifecycle_evaluation_run)
            .collect())
    }

    /// Read the two instance-wide lifecycle switches; requires system-settings management permission.
    async fn lifecycle_instance_gates(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<LifecycleInstanceGates> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let gates = app
            .lifecycle_instance_gates(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_lifecycle_instance_gates(gates))
    }

    /// List lifecycle exclusions, newest first.
    ///
    /// Narrowing by rule returns that rule's own exclusions together with every
    /// global one, because both are what actually stop it acting.
    async fn lifecycle_exclusions(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Return the exclusions that apply to this rule set.")] rule_set_id: Option<
            ID,
        >,
    ) -> GqlResult<Vec<LifecycleExclusion>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let exclusions = app
            .list_lifecycle_exclusions(&actor, rule_set_id.as_ref().map(|id| id.as_str()))
            .await
            .map_err(to_gql_error)?;
        Ok(exclusions
            .into_iter()
            .map(crate::mappers::from_lifecycle_exclusion)
            .collect())
    }

    /// List recorded lifecycle action-handler attempts, newest first.
    async fn lifecycle_action_runs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Return only attempts for this rule set.")] rule_set_id: Option<ID>,
        #[graphql(desc = "Return only attempts for this candidate.")] candidate_id: Option<ID>,
        #[graphql(desc = "Maximum rows to return; defaults to fifty.")] limit: Option<i32>,
    ) -> GqlResult<Vec<LifecycleActionRun>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let runs = app
            .list_lifecycle_action_runs(
                &actor,
                rule_set_id.as_ref().map(|id| id.as_str()),
                candidate_id.as_ref().map(|id| id.as_str()),
                limit.and_then(|limit| usize::try_from(limit).ok()),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(runs
            .into_iter()
            .filter_map(crate::mappers::from_lifecycle_action_run)
            .collect())
    }

    // ── Request Rule Sets ────────────────────────────────────────────────

    /// List request rule sets; requires catalog-settings management permission.
    async fn request_rule_sets(&self, ctx: &Context<'_>) -> GqlResult<Vec<RequestRuleSet>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let details = app
            .list_request_rule_set_details(&actor)
            .await
            .map_err(to_gql_error)?;
        let ids: Vec<String> = details
            .iter()
            .map(|detail| detail.rule_set.id.clone())
            .collect();
        // The counts are read only when the selection asks for them: one
        // grouped read for every listed rule.
        let counts = if ctx.look_ahead().field("decisionCount").exists() {
            app.request_rule_decision_counts(&actor, &ids)
                .await
                .map_err(to_gql_error)?
        } else {
            std::collections::HashMap::new()
        };
        // The scan parses each source, so it runs only when the selection asks
        // for it; the revisions are already in hand from the one batched read.
        let with_declared_actions = ctx.look_ahead().field("declaredActions").exists();
        Ok(details
            .iter()
            .map(|detail| {
                crate::mappers::from_request_rule_set(
                    &detail.rule_set,
                    counts.get(&detail.rule_set.id).copied().unwrap_or_default(),
                    with_declared_actions
                        .then(|| detail.declared_actions())
                        .flatten()
                        .map(crate::mappers::from_request_declared_actions),
                )
            })
            .collect())
    }

    /// Return one request rule set with the revision currently in force, or null when no such rule set exists.
    async fn request_rule_set(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Request rule-set ID to load.")] id: ID,
    ) -> GqlResult<Option<RequestRuleSetDetail>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let look_ahead = ctx.look_ahead();
        let with_builder_model = look_ahead.field("builderModel").exists();
        let with_declared_actions = look_ahead
            .field("ruleSet")
            .field("declaredActions")
            .exists();
        let Some(detail) = app
            .get_request_rule_set(&actor, id.as_ref(), with_builder_model)
            .await
            .map_err(to_gql_error)?
        else {
            return Ok(None);
        };
        let count = if look_ahead.field("ruleSet").field("decisionCount").exists() {
            let counts = app
                .request_rule_decision_counts(&actor, std::slice::from_ref(&detail.rule_set.id))
                .await
                .map_err(to_gql_error)?;
            counts.get(&detail.rule_set.id).copied().unwrap_or_default()
        } else {
            0
        };
        Ok(Some(crate::mappers::from_request_rule_set_detail(
            detail,
            count,
            with_declared_actions,
        )))
    }

    /// List every stored revision of one request rule set, newest first.
    async fn request_rule_revisions(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Request rule-set ID whose revisions are returned.")] rule_set_id: ID,
    ) -> GqlResult<Vec<RequestRuleRevision>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let revisions = app
            .list_request_rule_revisions(&actor, rule_set_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(revisions
            .into_iter()
            .map(crate::mappers::from_request_rule_revision)
            .collect())
    }

    /// Read the decision recorded for one media request, or null when it was never evaluated.
    ///
    /// Two audiences reach this. A manager of the request's library sees the
    /// whole trace. The **requester** sees the outcome, the fallback reason, the
    /// reasons, and the tags, with `votes` emptied, which is the same redaction
    /// the pre-flight enforces by construction.
    async fn request_rule_decision(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media request whose decision is returned.")] request_id: ID,
    ) -> GqlResult<Option<RequestRuleDecision>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let view = app
            .request_rule_decision_for_request(&actor, request_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(view.map(crate::mappers::from_request_rule_decision_view))
    }

    /// List recorded request decisions, newest first; requires catalog-settings management permission.
    async fn request_rule_decisions(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Maximum decisions to return; defaults to 50 and is clamped to 1 through 500."
        )]
        limit: Option<i32>,
        #[graphql(desc = "Return only decisions whose effective outcome was this.")]
        outcome: Option<RequestDecisionOutcomeValue>,
    ) -> GqlResult<Vec<RequestRuleDecision>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let decisions = app
            .list_request_rule_decisions(
                &actor,
                limit.and_then(|limit| usize::try_from(limit).ok()),
                outcome.map(crate::mappers::request_decision_outcome_into_application),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(decisions
            .into_iter()
            // The catalog administrator who reaches this query is the audience
            // the vote table exists for.
            .map(|record| crate::mappers::from_request_rule_decision(record, false))
            .collect())
    }

    /// The request family's Rules Context Reference: every fact a request rule may read.
    async fn request_rule_input_reference(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<crate::mappers::RequestRuleInputReference> {
        // The contract is a static document, so no service call enforces the
        // permission the rest of this surface requires; the gate happens here.
        require_app_permission(ctx, AppPermission::ManageCatalogSettings).await?;
        Ok(crate::mappers::request_rule_input_reference())
    }

    /// Evaluate a draft request without submitting it; requires request permission on the target library.
    ///
    /// Takes the submit mutation's own input type, deliberately: the pre-flight
    /// and the submit share one input, one metadata read, and one evaluation
    /// function, which is what makes "identical drafts yield identical
    /// decisions" a property of the code rather than a promise.
    async fn preview_my_request_decision(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The draft request to evaluate, exactly as it would be submitted.")]
        input: SubmitMediaRequestInput,
    ) -> GqlResult<RequestPreflightPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let preflight = app
            .preview_my_request_decision(
                &actor,
                crate::mappers::submit_media_request_input_into_application(input),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_request_preflight(preflight))
    }

    /// List every lifecycle claim on one title, live and historical; requires title management on the title's library.
    async fn title_claims(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title whose claims are returned.")] title_id: ID,
    ) -> GqlResult<Vec<TitleClaim>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let claims = app
            .list_title_claims(&actor, title_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(claims
            .into_iter()
            .map(crate::mappers::from_title_claim)
            .collect())
    }

    // ── Post-Processing Scripts ──────────────────────────────────────────

    /// List post-processing scripts visible to the caller, optionally only those with one trigger.
    async fn post_processing_scripts(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Only return scripts started by this trigger; null returns every script."
        )]
        trigger: Option<ScriptTriggerValue>,
    ) -> GqlResult<Vec<PostProcessingScriptPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;

        let scripts = match trigger {
            Some(trigger) => {
                app.list_post_processing_scripts_by_trigger(&actor, trigger.into())
                    .await
            }
            None => app.list_post_processing_scripts(&actor).await,
        }
        .map_err(to_gql_error)?;
        Ok(scripts
            .into_iter()
            .map(crate::mappers::from_pp_script)
            .collect())
    }

    /// Check a script schedule before saving it and preview its next three fire times.
    async fn validate_script_schedule(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Schedule to check.")] schedule: ScriptScheduleInput,
    ) -> GqlResult<ScriptScheduleValidationPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        // Refuse before looking at the input so an unauthorized caller learns
        // nothing about the schedule it sent.
        require_app_permission(ctx, AppPermission::ManageCatalogSettings).await?;
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;

        let schedule = match schedule.into_domain() {
            Ok(schedule) => schedule,
            Err(field) => {
                return Ok(ScriptScheduleValidationPayload {
                    valid: false,
                    error: Some(format!("schedule is missing {field} for its kind")),
                    description: None,
                    next_runs: Vec::new(),
                });
            }
        };
        let validation = app
            .validate_script_schedule(&actor, &schedule)
            .await
            .map_err(to_gql_error)?;
        Ok(ScriptScheduleValidationPayload {
            valid: validation.valid,
            error: validation.error,
            description: validation.description,
            next_runs: validation.next_runs,
        })
    }

    /// List runs for one post-processing script; the limit defaults to 50 and is clamped to 1 through 500.
    async fn post_processing_script_runs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Post-processing script ID whose runs are returned.")] script_id: ID,
        #[graphql(
            desc = "Maximum runs to return; defaults to 50 and is clamped to 1 through 500."
        )]
        limit: Option<i32>,
    ) -> GqlResult<Vec<PostProcessingScriptRunPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let script_id = String::from(script_id);

        let limit = limit.unwrap_or(50).clamp(1, 500) as usize;
        let runs = app
            .list_post_processing_script_runs(&actor, &script_id, limit)
            .await
            .map_err(to_gql_error)?;
        Ok(runs
            .into_iter()
            .map(crate::mappers::from_pp_script_run)
            .collect())
    }

    /// Interpreters operator scripts are launched with; null fields use the default command.
    async fn script_interpreter_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<ScriptInterpreterSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_script_interpreter_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_script_interpreter_config(settings))
    }

    /// Which script languages this host can run, and whether Scryer runs from its container image.
    async fn script_interpreter_availability(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<ScriptInterpreterAvailabilityPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let report = app
            .script_interpreter_availability(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_script_interpreter_report(report))
    }

    // ── Plugins ──────────────────────────────────────────────────────────

    /// Read the installed plugin's settings declaration and redacted values.
    async fn installed_plugin_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Installed plugin ID whose settings are returned.")] plugin_id: ID,
    ) -> GqlResult<async_graphql::Json<async_graphql::Value>> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let settings = app_from_ctx(ctx)?
            .installed_plugin_settings(&actor, plugin_id.as_str())
            .await
            .map_err(to_gql_error)?;
        async_graphql::Value::from_json(settings)
            .map(async_graphql::Json)
            .map_err(|_| {
                to_gql_error(scryer_application::AppError::Repository(
                    "unable to serialize plugin settings".into(),
                ))
            })
    }

    /// List available registry plugins visible to the caller.
    async fn plugins(&self, ctx: &Context<'_>) -> GqlResult<Vec<RegistryPluginPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let plugins = app
            .list_available_plugins(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(plugins
            .into_iter()
            .map(crate::mappers::from_registry_plugin)
            .collect())
    }

    /// Return plugin catalog readiness and update status visible to the caller.
    async fn plugin_catalog_status(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<PluginCatalogStatusPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let status = app
            .plugin_catalog_status(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_plugin_catalog_status(status))
    }

    /// List community rule packs from the plugin registry.
    async fn rule_pack_registry(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<RulePackRegistryEntryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let packs = app
            .list_rule_pack_registry(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(packs
            .into_iter()
            .map(|p| RulePackRegistryEntryPayload {
                id: p.id,
                name: p.name,
                description: p.description,
                author: p.author,
                version: p.version,
                customizable: p.customizable,
            })
            .collect())
    }

    /// Fetch templates from a community rule pack by registry ID.
    async fn rule_pack_templates(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Registry ID of the community rule pack.")] pack_id: String,
    ) -> GqlResult<Vec<RulePackTemplatePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let templates = app
            .fetch_rule_pack_templates(&actor, &pack_id)
            .await
            .map_err(to_gql_error)?;
        Ok(templates
            .into_iter()
            .map(|t| RulePackTemplatePayload {
                id: t.id,
                title: t.title,
                description: t.description,
                category: t.category,
                rego_source: t.rego_source,
                applied_facets: t.applied_facets,
                default_enabled: t.default_enabled,
            })
            .collect())
    }

    /// List tracked community rule packs and their local rule bindings.
    async fn tracked_rule_packs(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TrackedRulePackPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let installations = app
            .list_tracked_rule_packs(&actor)
            .await
            .map_err(to_gql_error)?;
        let rule_sets = app.list_rule_sets(&actor).await.map_err(to_gql_error)?;
        let rule_sets = rule_sets
            .into_iter()
            .map(|rule_set| (rule_set.id.clone(), rule_set))
            .collect::<HashMap<_, _>>();

        let mut payloads = Vec::with_capacity(installations.len());
        for installation in installations {
            let available = app
                .rule_pack_update_candidate(
                    &actor,
                    &installation.pack_id,
                    &installation.version,
                    false,
                )
                .await
                .unwrap_or(None);
            let auto_update_available = if installation.auto_update {
                app.rule_pack_update_candidate(
                    &actor,
                    &installation.pack_id,
                    &installation.version,
                    true,
                )
                .await
                .unwrap_or(None)
                .is_some()
            } else {
                false
            };
            payloads.push(from_tracked_rule_pack(
                installation,
                available,
                auto_update_available,
                &rule_sets,
            ));
        }
        Ok(payloads)
    }

    /// Return available indexer provider types and their configuration fields; requires system-settings permission.
    async fn indexer_provider_types(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<ProviderTypePayload>> {
        let app = app_from_ctx(ctx)?;
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let provider_types = app.available_indexer_provider_types();
        Ok(provider_types
            .into_iter()
            .map(|(pt, name, fields, default_base_url)| {
                let trigger_keys = app.indexer_dynamic_config_trigger_keys(&pt);
                let mut payload = from_provider_type(
                    pt,
                    name,
                    fields,
                    default_base_url,
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    false,
                );
                payload.dynamic_config_trigger_keys = trigger_keys;
                payload
            })
            .collect())
    }

    /// Return the extra config fields an indexer plugin adds for the values
    /// entered so far, and the static fields it hides; requires
    /// system-settings permission. Only the provider's trigger-key values are
    /// sent to the plugin for fields. Empty when the provider adds no fields.
    /// Selecting `loginChallenge` also runs the whole draft, the way a
    /// connection test does, to fetch the sign-in challenge it asks for.
    async fn plugin_config_fields(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Indexer provider type whose plugin is asked.")] provider_type: String,
        #[graphql(
            desc = "Current form values. Fields use only the provider's trigger keys; a login challenge uses them all."
        )]
        values: Vec<ProviderConfigValueInput>,
        #[graphql(
            desc = "Existing indexer whose stored secrets fill the draft's blank ones for a login challenge."
        )]
        indexer_id: Option<ID>,
        #[graphql(
            desc = "Proxy for a login challenge: omission keeps the stored association, null clears it, and a value replaces it."
        )]
        proxy_config_id: MaybeUndefined<ID>,
    ) -> GqlResult<PluginDynamicConfigFieldsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let wants_challenge = ctx.look_ahead().field("loginChallenge").exists();
        let draft_json = if wants_challenge {
            Some(mappers::provider_config_values_to_json(values.clone()).map_err(to_gql_error)?)
        } else {
            None
        };
        let values = mappers::provider_config_values_to_string_map(values).map_err(to_gql_error)?;
        let dynamic = app
            .indexer_dynamic_config_fields(&actor, &provider_type, &values)
            .await
            .map_err(to_gql_error)?;
        let mut payload = mappers::from_plugin_dynamic_config_fields(dynamic);
        if let Some(draft_json) = draft_json {
            payload.login_challenge = app
                .indexer_login_challenge(
                    &actor,
                    &provider_type,
                    Some(&draft_json),
                    indexer_id.as_ref().map(|id| id.as_str()),
                    match &proxy_config_id {
                        MaybeUndefined::Undefined => None,
                        MaybeUndefined::Null => Some(None),
                        MaybeUndefined::Value(id) => Some(Some(id.as_str())),
                    },
                )
                .await
                .map_err(to_gql_error)?
                .map(mappers::from_indexer_login_challenge);
        }
        Ok(payload)
    }

    /// Return available download-client provider types and their configuration fields; requires system-settings permission.
    async fn download_client_provider_types(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<ProviderTypePayload>> {
        let app = app_from_ctx(ctx)?;
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let provider_types = app.available_download_client_provider_types();
        Ok(provider_types
            .into_iter()
            .map(|(pt, name, fields, default_base_url)| {
                let host_fs_required = app.download_client_provider_requires_host_fs(&pt);
                ProviderTypePayload {
                    host_fs_required,
                    ..from_provider_type(
                        pt,
                        name,
                        fields,
                        default_base_url,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        false,
                    )
                }
            })
            .collect())
    }

    /// Return available subtitle-provider types, host bindings, and recommended facets; requires catalog-settings permission.
    async fn subtitle_provider_types(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<ProviderTypePayload>> {
        let app = app_from_ctx(ctx)?;
        require_app_permission(ctx, AppPermission::ManageCatalogSettings).await?;
        let available_host_bindings = app
            .subtitle_host_bindings()
            .await
            .map_err(to_gql_error)?
            .into_keys()
            .map(|binding| binding.as_str().to_string())
            .collect::<Vec<_>>();
        let provider_types = app.available_subtitle_provider_types();
        Ok(provider_types
            .into_iter()
            .map(|provider_type| {
                let name = app
                    .subtitle_provider_name(&provider_type)
                    .unwrap_or_else(|| provider_type.clone());
                let fields = app.subtitle_provider_config_fields(&provider_type);
                let recommended_facets = app.subtitle_provider_recommended_facets(&provider_type);
                from_provider_type(
                    provider_type,
                    name,
                    fields,
                    None,
                    available_host_bindings.clone(),
                    recommended_facets,
                    Vec::new(),
                    false,
                )
            })
            .collect())
    }
}

#[allow(clippy::too_many_arguments)]
#[Object]
impl UtilityQueries {
    // ── Notifications ────────────────────────────────────────────────────

    /// List notification channels visible to the caller, including provider configuration metadata.
    async fn notification_channels(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<NotificationChannelPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let channels = app
            .list_notification_channels(&actor)
            .await
            .map_err(to_gql_error)?;
        let mut payloads = Vec::with_capacity(channels.len());
        for channel in channels {
            let fields = app.notification_provider_config_fields(channel.channel_type.as_str());
            payloads.push(crate::mappers::from_notification_channel_with_fields(
                channel, &fields,
            ));
        }
        // A blocked plugin leaves the stored row enabled and healthy-looking;
        // the row is where the operator looks first, so say it there.
        let provider_types: Vec<&str> = payloads
            .iter()
            .map(|payload| payload.channel_type.as_str())
            .collect();
        let reasons = app
            .plugin_component_blockers_for_providers(&provider_types)
            .await;
        for (payload, reason) in payloads.iter_mut().zip(reasons) {
            payload.blocked_reason = reason;
        }
        Ok(payloads)
    }

    /// List notification targets visible to the caller.
    async fn notification_targets(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<NotificationTargetPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let targets = app
            .list_notification_targets(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(targets
            .into_iter()
            .map(crate::mappers::from_notification_target)
            .collect())
    }

    /// List notification subscriptions visible to the caller.
    async fn notification_subscriptions(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<NotificationSubscriptionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let subs = app
            .list_notification_subscriptions(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(subs
            .into_iter()
            .map(crate::mappers::from_notification_subscription)
            .collect())
    }

    /// Return available notification provider types and their configuration fields; requires system-settings permission.
    async fn notification_provider_types(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<ProviderTypePayload>> {
        let app = app_from_ctx(ctx)?;
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let provider_types = app.available_notification_provider_types();
        Ok(provider_types
            .into_iter()
            .map(|pt| {
                let name = app
                    .notification_provider_name(&pt)
                    .unwrap_or_else(|| pt.clone());
                let fields = app.notification_provider_config_fields(&pt);
                let supported_events = app
                    .notification_provider_supported_events(&pt)
                    .into_iter()
                    .map(|event| event.as_str().to_string())
                    .collect();
                let supports_test = app.notification_provider_supports_test(&pt);
                from_provider_type(
                    pt,
                    name,
                    fields,
                    None,
                    Vec::new(),
                    Vec::new(),
                    supported_events,
                    supports_test,
                )
            })
            .collect())
    }

    /// Return notification event types that can be subscribed to; requires system-settings permission.
    async fn notification_event_types(&self, ctx: &Context<'_>) -> GqlResult<Vec<String>> {
        let app = app_from_ctx(ctx)?;
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        Ok(app
            .subscribable_notification_event_types()
            .iter()
            .map(|e| e.as_str().to_string())
            .collect())
    }

    // ── Service Logs ────────────────────────────────────────────────────

    /// Return whether setup is complete and whether download clients and indexers are configured.
    async fn setup_status(&self, ctx: &Context<'_>) -> GqlResult<SetupStatusPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let setup_complete = app.setup_complete().await.map_err(to_gql_error)?;

        let selection = ctx.look_ahead();
        let (has_download_clients, has_indexers) = app
            .setup_integration_presence(
                &actor,
                selection.field("hasDownloadClients").exists(),
                selection.field("hasIndexers").exists(),
            )
            .await
            .map_err(to_gql_error)?;

        Ok(SetupStatusPayload {
            setup_complete,
            has_download_clients,
            has_indexers,
        })
    }

    /// List non-hidden entries under an absolute directory path; requires library-settings read permission.
    async fn browse_path(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            default_with = "String::from(\"/\")",
            desc = "Absolute directory path to list; defaults to \"/\"."
        )]
        path: String,
        #[graphql(
            desc = "Include regular files as well as directories; defaults to false; hidden names are excluded."
        )]
        include_files: Option<bool>,
    ) -> GqlResult<Vec<DirectoryEntryPayload>> {
        require_library_settings_permission(ctx).await?;
        let include_files = include_files.unwrap_or(false);
        // Directory reads block, so they run off the async runtime.
        // The figures cost a capacity call per volume, so they are read only
        // when the request selects them.
        let look_ahead = ctx.look_ahead();
        let with_space =
            look_ahead.field("availableBytes").exists() || look_ahead.field("totalBytes").exists();
        match tokio::task::spawn_blocking(move || {
            browse_path_entries(&path, include_files, with_space)
        })
        .await
        {
            Ok(entries) => entries.map_err(to_gql_error),
            Err(error) => std::panic::resume_unwind(error.into_panic()),
        }
    }

    /// Return the most recent buffered service log lines; requires system-settings permission.
    async fn service_logs(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            default = 250,
            desc = "Maximum log lines; defaults to 250 and is clamped to 1 through 2000."
        )]
        limit: i32,
    ) -> GqlResult<ServiceLogsPayload> {
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let safe_limit = (limit.clamp(1, 2000)) as usize;
        let lines = match ctx.data_opt::<crate::context::LogBuffer>() {
            Some(buf) => buf.snapshot(safe_limit),
            None => vec![],
        };
        let count = lines.len() as i32;
        Ok(ServiceLogsPayload {
            generated_at: Utc::now(),
            lines,
            count,
        })
    }

    /// List external subtitles associated with a title ID.
    async fn external_subtitles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title ID whose external subtitles are returned.")] title_id: ID,
    ) -> GqlResult<Vec<ExternalSubtitlePayload>> {
        let actor = actor_from_ctx(ctx)?;
        let app = app_from_ctx(ctx)?;
        let downloads = app
            .list_external_subtitles_for_title(&actor, title_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        downloads
            .into_iter()
            .map(|listing| {
                let score_percent = listing.score_percent;
                let d = listing.download;
                Ok(ExternalSubtitlePayload {
                    id: d.id.into(),
                    media_file_id: d.media_file_id.into(),
                    title_id: d.title_id.into(),
                    episode_id: d.episode_id.map(Into::into),
                    source_kind: d.source_kind.as_str().to_string(),
                    language: d.language,
                    provider: d.provider,
                    provider_file_id: d.provider_file_id,
                    file_path: d.file_path,
                    score: d.score,
                    score_percent,
                    hearing_impaired: d.hearing_impaired,
                    forced: d.forced,
                    ai_translated: d.ai_translated,
                    machine_translated: d.machine_translated,
                    uploader: d.uploader,
                    release_info: d.release_info,
                    synced: d.synced,
                    downloaded_at: parse_required_datetime(
                        &d.downloaded_at,
                        "external subtitle downloaded_at",
                    )
                    .map_err(to_gql_error)?,
                })
            })
            .collect::<GqlResult<Vec<_>>>()
    }

    /// List external subtitle blocklist entries for one media file ID.
    async fn external_subtitle_blocklist_entries(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media-file ID whose subtitle blocklist entries are returned.")]
        media_file_id: ID,
    ) -> GqlResult<Vec<ExternalSubtitleBlocklistEntryPayload>> {
        let actor = actor_from_ctx(ctx)?;
        let app = app_from_ctx(ctx)?;
        let media_file_id = String::from(media_file_id);
        let entries = app
            .list_external_subtitle_blocklist_for_media_file(&actor, &media_file_id)
            .await
            .map_err(to_gql_error)?;
        entries
            .into_iter()
            .map(|entry| {
                Ok(ExternalSubtitleBlocklistEntryPayload {
                    id: entry.id.into(),
                    media_file_id: entry.media_file_id.into(),
                    provider: entry.provider,
                    provider_file_id: entry.provider_file_id,
                    language: entry.language,
                    reason: entry.reason,
                    created_at: parse_required_datetime(
                        &entry.created_at,
                        "external subtitle blocklist created_at",
                    )?,
                })
            })
            .collect::<Result<Vec<_>, AppError>>()
            .map_err(to_gql_error)
    }
}

/// Narrows the items a rename plan returns without touching what it reports.
///
/// `total`, `renamable`, `noop`, `conflicts`, `errors`, and the fingerprint
/// keep describing every file in the plan, so apply still validates the whole
/// plan against the fingerprint the caller previewed. `budget`, when set, is
/// consumed across successive calls so one sample can span several plans.
fn scope_rename_plan_items(plan: &mut RenamePlan, renamable_only: bool, budget: &mut Option<i32>) {
    if renamable_only {
        plan.items
            .retain(|item| matches!(item.write_action, RenameWriteAction::Move));
    }
    if let Some(remaining) = budget.as_mut() {
        plan.items.truncate((*remaining).max(0) as usize);
        *remaining = remaining.saturating_sub(i32::try_from(plan.items.len()).unwrap_or(i32::MAX));
    }
}

/// Whether a delete preview's `linkedFilm` selection needs the other side's
/// own delete preview: its fingerprint, or what the both-names choice removes.
fn linked_film_other_previews_selected(linked_film: &async_graphql::Lookahead<'_>) -> bool {
    linked_film
        .field("others")
        .field("previewFingerprint")
        .exists()
        || linked_film.field("bothNames").exists()
}
