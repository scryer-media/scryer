// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
#![cfg_attr(not(feature = "resolvers"), allow(unused))]

pub(crate) use resolve::*;
use std::collections::{BTreeMap, HashMap};

use graphql_turbo::{Context, ID, Object, Result as GqlResult};

use scryer_interface_media::types::*;

#[derive(Default)]
pub struct ExternalImportMutations;

const SONARR_EPISODE_FETCH_CONCURRENCY_PER_INSTANCE: usize = 16;
const SONARR_ACTIVE_EPISODE_INSTANCE_CONCURRENCY: usize = 2;
const SNAPSHOT_CHUNK_FLUSH_BYTES: usize = 4 * 1024 * 1024;
const SOURCE_CHUNK_READ_BATCH_SIZE: i32 = 4;
/// Entries applied between finalize progress publishes. Whichever of this and
/// [`APPLY_PROGRESS_PUBLISH_INTERVAL`] comes first wins, so a 100k-title apply
/// costs ~100 progress upserts rather than one per 25 entries.
const APPLY_PROGRESS_PUBLISH_ENTRIES: i32 = 1_000;
/// Wall-clock ceiling between finalize progress publishes, so a slow apply still
/// moves the bar.
const APPLY_PROGRESS_PUBLISH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(1);
/// Orchestrator fingerprint the finalize apply session is tracked under. One
/// per actor, so a second finalize joins the running one instead of racing it.
const EXTERNAL_IMPORT_FINALIZE_FINGERPRINT: &str = "external-import-finalize";
/// Marker error the chunk walk raises when the tracked session was canceled.
const EXTERNAL_IMPORT_APPLY_CANCELED_MESSAGE: &str = "external import apply canceled";

fn prowlarr_connection_fingerprint(base_url: &str, api_key: &str) -> String {
    format!(
        "{}|{}",
        base_url.trim().trim_end_matches('/').to_ascii_lowercase(),
        api_key.trim()
    )
}

fn normalize_import_path_key(path: &str) -> String {
    path.trim()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_ascii_lowercase()
}

fn remap_import_path(path: Option<String>, arr_root: &str, scryer_root: &str) -> Option<String> {
    let path = path?;
    let trimmed_path = path.trim();
    let arr_root_trimmed = arr_root.trim().trim_end_matches('/').trim_end_matches('\\');
    let scryer_root_trimmed = scryer_root
        .trim()
        .trim_end_matches('/')
        .trim_end_matches('\\');
    if trimmed_path.is_empty() || arr_root_trimmed.is_empty() || scryer_root_trimmed.is_empty() {
        return Some(path);
    }
    let path_key = normalize_import_path_key(trimmed_path);
    let root_key = normalize_import_path_key(arr_root_trimmed);
    if path_key == root_key {
        return Some(scryer_root_trimmed.to_string());
    }
    let slash_prefix = format!("{root_key}/");
    let backslash_prefix = format!("{root_key}\\");
    let suffix = if path_key.starts_with(&slash_prefix) || path_key.starts_with(&backslash_prefix) {
        trimmed_path.get(arr_root_trimmed.len() + 1..)
    } else {
        None
    };
    let Some(suffix) = suffix else {
        return Some(path);
    };
    let separator = if scryer_root_trimmed.contains('\\') && !scryer_root_trimmed.contains('/') {
        "\\"
    } else {
        "/"
    };
    Some(format!("{scryer_root_trimmed}{separator}{suffix}"))
}

fn mapping_key(session_id: &str, source_key: &str, arr_root_path: &str) -> String {
    format!(
        "{}|{}|{}",
        session_id,
        source_key,
        normalize_import_path_key(arr_root_path)
    )
}

/// Dedup key for a manually-added root (one no warmup surfaced). Keyed by the
/// target library + normalized Scryer-host path, since manual roots have no
/// source session / source key to disambiguate them.
fn manual_mapping_key(library_id: &str, scryer_root_key: &str) -> String {
    format!("manual|{library_id}|{scryer_root_key}")
}

const EXTERNAL_IMPORT_DERIVED_SETTING_MIN_SAMPLE: i32 = 3;
const EXTERNAL_IMPORT_DERIVED_SETTING_CONFIDENCE_NUMERATOR: i32 = 85;
const EXTERNAL_IMPORT_DERIVED_SETTING_CONFIDENCE_DENOMINATOR: i32 = 100;

fn empty_setting_value() -> ExternalImportLibrarySettingValuePayload {
    ExternalImportLibrarySettingValuePayload {
        bool_value: None,
        string_value: None,
        string_list_value: None,
    }
}

fn bool_setting_value(value: bool) -> ExternalImportLibrarySettingValuePayload {
    ExternalImportLibrarySettingValuePayload {
        bool_value: Some(value),
        string_value: None,
        string_list_value: None,
    }
}

fn string_setting_value(value: String) -> ExternalImportLibrarySettingValuePayload {
    ExternalImportLibrarySettingValuePayload {
        bool_value: None,
        string_value: Some(value),
        string_list_value: None,
    }
}

fn string_list_setting_value(values: Vec<String>) -> ExternalImportLibrarySettingValuePayload {
    ExternalImportLibrarySettingValuePayload {
        bool_value: None,
        string_value: None,
        string_list_value: Some(values),
    }
}

fn meets_dominance_threshold(matching_count: i32, total_count: i32) -> bool {
    matching_count.saturating_mul(EXTERNAL_IMPORT_DERIVED_SETTING_CONFIDENCE_DENOMINATOR)
        >= total_count.saturating_mul(EXTERNAL_IMPORT_DERIVED_SETTING_CONFIDENCE_NUMERATOR)
}

fn normalize_quality_profile_match_key(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn is_external_import_library_auto_apply_setting(setting: ExternalImportLibrarySettingKey) -> bool {
    matches!(
        setting,
        ExternalImportLibrarySettingKey::NfoWriteOnImport
            | ExternalImportLibrarySettingKey::PlexmatchWriteOnImport
            | ExternalImportLibrarySettingKey::SetPermissionsLinux
            | ExternalImportLibrarySettingKey::FolderChmod
            | ExternalImportLibrarySettingKey::ChownGroup
            | ExternalImportLibrarySettingKey::QualityProfileId
            | ExternalImportLibrarySettingKey::RequestQualityProfileIds
            | ExternalImportLibrarySettingKey::MonitorSpecials
    )
}

#[derive(Debug, Clone)]
struct ProwlarrImportGroup {
    base_url: String,
    sources: Vec<String>,
    child_names: Vec<String>,
    api_key: Option<String>,
    api_key_conflict: bool,
    /// The key came from an operator-verified direct connection (Connect step
    /// or warmup session), not from an arr-reported field. Direct keys are
    /// authoritative: arr-side keys can neither replace nor conflict them,
    /// regardless of merge order.
    has_direct_api_key: bool,
}

fn merge_direct_prowlarr_group(
    groups: &mut HashMap<String, ProwlarrImportGroup>,
    base_url: &str,
    api_key: &str,
    child_names: &[String],
) {
    let normalized_base_url = base_url.trim().trim_end_matches('/').to_string();
    let dedup_key = prowlarr_dedup_key(&normalized_base_url);
    let group = groups
        .entry(dedup_key)
        .or_insert_with(|| ProwlarrImportGroup {
            base_url: normalized_base_url.clone(),
            sources: Vec::new(),
            child_names: Vec::new(),
            api_key: None,
            api_key_conflict: false,
            has_direct_api_key: false,
        });

    push_unique(&mut group.sources, "prowlarr");
    for child_name in child_names {
        push_unique(&mut group.child_names, child_name);
    }
    group.api_key_conflict = false;
    group.api_key = Some(api_key.trim().to_string());
    group.has_direct_api_key = true;
}

/// Appends `value` when it is not already present. The vectors this guards hold
/// distinct root folders and source names -- a handful of entries -- so the scan
/// stays cheap; taking `&str` keeps a per-title caller from allocating a string
/// it usually throws away.
fn push_unique(values: &mut Vec<String>, value: &str) {
    if !values.iter().any(|existing| existing == value) {
        values.push(value.to_string());
    }
}

fn prowlarr_dedup_key(base_url: &str) -> String {
    format!("prowlarr:{}", base_url.trim().trim_end_matches('/'))
}

fn prowlarr_parent_config_json(base_url: &str, api_key: &str) -> String {
    serde_json::json!({
        "base_url": base_url.trim().trim_end_matches('/'),
        "api_key": api_key.trim(),
    })
    .to_string()
}

#[cfg(test)]
use scryer_application::source_import::imported_indexer_config_json;

#[Object]
impl ExternalImportMutations {
    /// Save the caller's external-import secret draft and report whether another draft was replaced.
    async fn save_external_import_setup_secret_draft(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Instance secrets and masked provider credentials keyed by their import deduplication keys."
        )]
        input: SaveExternalImportSetupSecretDraftInput,
    ) -> GqlResult<SaveExternalImportSetupSecretDraftPayload> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        app.save_external_import_setup_secret_draft(
            &actor,
            external_import_setup_secret_draft_input_from_gql(input),
        )
        .await
        .map(save_external_import_setup_secret_draft_payload)
        .map_err(to_gql_error)
    }

    /// Clear the caller's external-import secret draft; clearing an absent draft is harmless.
    async fn clear_external_import_setup_secret_draft(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<ClearExternalImportSetupSecretDraftPayload> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        app.clear_external_import_setup_secret_draft(&actor)
            .await
            .map(|cleared| ClearExternalImportSetupSecretDraftPayload { cleared })
            .map_err(to_gql_error)
    }

    /// Start or reuse a background Sonarr or Radarr warmup and return its current progress snapshot.
    async fn start_external_import_arr_source_warmup(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Arr source kind and connection credentials used to identify the warmup session."
        )]
        input: StartExternalImportArrSourceWarmupInput,
    ) -> GqlResult<ExternalImportMonitorWarmupProgressPayload> {
        require_app_permission(ctx, AppPermission::ManageCatalogSettings).await?;
        let actor = actor_from_ctx(ctx)?;
        let app = app_from_ctx(ctx)?;
        maintain_external_import_source_sessions(&app, &actor).await?;
        let source = source_from_input(input.kind, input.connection).map_err(to_gql_error)?;
        let fingerprint = format!("arr-source={}", source_connection_fingerprint(&source));
        let begin = app
            .begin_external_import_monitor_warmup(&actor, &fingerprint)
            .await?;

        if let Some(replaced_session_id) = begin.replaced_session_id.as_deref() {
            let _ =
                clear_external_import_arr_source_snapshot_chunks(&app, &actor, replaced_session_id)
                    .await;
        }

        if begin.created {
            let session_id = begin.snapshot.session_id.clone();
            app.set_external_import_arr_source_warmup_result(
                &session_id,
                ExternalImportArrSourceWarmupResult {
                    source_key: source.source_key.clone(),
                    kind: source.kind,
                    base_url: source.base_url.clone(),
                    version: None,
                    root_folders: Vec::new(),
                    title_root_paths: Vec::new(),
                    naming_config: None,
                    media_management_config: None,
                    metadata_providers: Vec::new(),
                    quality_profiles: Vec::new(),
                    signal_warnings: Vec::new(),
                    file_evidence_direct: 0,
                    file_evidence_from_history: 0,
                    file_evidence_partial: false,
                    download_clients: Vec::new(),
                    indexers: Vec::new(),
                },
            )
            .await;
            let app_for_task = app.clone();
            let actor_for_task = actor.clone();
            let snapshot_for_task = begin.snapshot.clone();
            app.restore_coordinator().spawn_task(async move {
                run_external_import_arr_source_warmup_job(
                    app_for_task,
                    actor_for_task,
                    session_id,
                    source,
                    begin.cancel_token,
                    snapshot_for_task,
                )
                .await;
            });
        }

        Ok(from_external_import_monitor_warmup_progress(begin.snapshot))
    }

    /// Start or reuse a background Prowlarr warmup and return its current progress snapshot.
    async fn start_external_import_prowlarr_warmup(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Prowlarr connection credentials used to identify the warmup session.")]
        input: StartExternalImportProwlarrWarmupInput,
    ) -> GqlResult<ExternalImportMonitorWarmupProgressPayload> {
        require_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let actor = actor_from_ctx(ctx)?;
        let app = app_from_ctx(ctx)?;
        maintain_external_import_source_sessions(&app, &actor).await?;

        let base_url = input
            .connection
            .base_url
            .trim()
            .trim_end_matches('/')
            .to_string();
        let api_key = input.connection.api_key.trim().to_string();
        let fingerprint = format!(
            "prowlarr-source={}",
            prowlarr_connection_fingerprint(&base_url, &api_key)
        );
        let mut begin = app
            .begin_external_import_monitor_warmup(&actor, &fingerprint)
            .await?;

        if begin.created {
            begin.snapshot.phase = ExternalImportMonitorWarmupPhase::LoadingIndexers;
            let session_id = begin.snapshot.session_id.clone();
            publish_warmup_progress(&app, &session_id, &mut begin.snapshot).await;
            let app_for_task = app.clone();
            let actor_for_task = actor.clone();
            let snapshot_for_task = begin.snapshot.clone();
            let cancel_token = begin.cancel_token.clone();
            app.restore_coordinator().spawn_task(async move {
                run_external_import_prowlarr_warmup_job(
                    app_for_task,
                    actor_for_task,
                    session_id,
                    base_url,
                    api_key,
                    cancel_token,
                    snapshot_for_task,
                )
                .await;
            });
        }

        Ok(from_external_import_monitor_warmup_progress(begin.snapshot))
    }

    /// Request cancellation of an Arr source warmup and report whether cancellation was accepted.
    async fn cancel_external_import_arr_source_warmup(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Warmup session identity to cancel.")] session_id: ID,
    ) -> GqlResult<CancelExternalImportMonitorWarmupPayload> {
        require_app_permission(ctx, AppPermission::ManageCatalogSettings).await?;
        let actor = actor_from_ctx(ctx)?;
        let app = app_from_ctx(ctx)?;
        maintain_external_import_source_sessions(&app, &actor).await?;
        let session_id_string = session_id.to_string();
        let canceled = app
            .cancel_external_import_monitor_warmup(&actor, &session_id_string)
            .await?;
        if canceled {
            let _ =
                clear_external_import_arr_source_snapshot_chunks(&app, &actor, &session_id_string)
                    .await;
        }
        Ok(CancelExternalImportMonitorWarmupPayload {
            session_id,
            canceled,
        })
    }

    /// Test one Sonarr, Radarr, or Prowlarr connection without starting a full warmup.
    async fn validate_external_import_connection(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "External application kind and connection credentials to validate.")]
        input: ValidateExternalImportConnectionInput,
    ) -> GqlResult<ExternalImportConnectionValidationPayload> {
        let kind = input.kind;
        // Prowlarr validation uses only the provider's lightweight connection
        // check; child discovery belongs to the detached warmup job.
        let required_permission = match kind {
            ExternalImportConnectionKind::Prowlarr => AppPermission::ManageSystemSettings,
            ExternalImportConnectionKind::Sonarr | ExternalImportConnectionKind::Radarr => {
                AppPermission::ManageCatalogSettings
            }
        };
        require_app_permission(ctx, required_permission).await?;
        let actor = actor_from_ctx(ctx)?;
        let app = app_from_ctx(ctx)?;
        let base_url = input.connection.base_url.clone();

        let outcome: scryer_application::AppResult<Option<String>> = match kind {
            ExternalImportConnectionKind::Sonarr | ExternalImportConnectionKind::Radarr => {
                let arr_kind = if matches!(kind, ExternalImportConnectionKind::Radarr) {
                    ExternalArrSourceKind::Radarr
                } else {
                    ExternalArrSourceKind::Sonarr
                };
                match source_from_input(arr_kind, input.connection)
                    .and_then(|source| client_for_arr_source(&source))
                {
                    Ok(client) => client
                        .test_connection()
                        .await
                        .map(|(_app_name, version)| Some(version)),
                    Err(err) => Err(err),
                }
            }
            ExternalImportConnectionKind::Prowlarr => {
                let config_json = prowlarr_parent_config_json(
                    &input.connection.base_url,
                    &input.connection.api_key,
                );
                app.test_indexer_connection(&actor, "prowlarr", Some(&config_json), None, None)
                    .await
                    .map(|()| None)
            }
        };

        Ok(match outcome {
            Ok(version) => ExternalImportConnectionValidationPayload {
                kind,
                base_url,
                connected: true,
                version,
                error: None,
            },
            Err(err) => ExternalImportConnectionValidationPayload {
                kind,
                base_url,
                connected: false,
                version: None,
                error: Some(err.to_string()),
            },
        })
    }

    /// Connect to Sonarr and/or Radarr, fetch their configs, return a preview.
    async fn preview_external_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Completed or running warmup sessions and optional direct Prowlarr credentials."
        )]
        input: PreviewExternalImportInput,
    ) -> GqlResult<ExternalImportPreviewPayload> {
        require_app_permission(ctx, AppPermission::ManageCatalogSettings).await?;
        let actor = actor_from_ctx(ctx)?;
        let app = app_from_ctx(ctx)?;
        maintain_external_import_source_sessions(&app, &actor).await?;

        if input.prowlarr_warmup_session_id.is_some() && input.prowlarr.is_some() {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::ImportProwlarrSourceConflict,
                "prowlarrWarmupSessionId and deprecated prowlarr input cannot both be provided",
            )));
        }

        if input.source_warmup_session_ids.is_empty()
            && input.prowlarr_warmup_session_id.is_none()
            && input.prowlarr.is_none()
        {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::ImportSourceRequired,
                "at least one Arr source warmup session or Prowlarr warmup session must be provided",
            )));
        }

        let mut payload = ExternalImportPreviewPayload {
            prowlarr_connected: false,
            prowlarr_version: None,
            prowlarr_error: None,
            arr_sources: Vec::new(),
            root_folders: Vec::new(),
            download_clients: Vec::new(),
            indexers: Vec::new(),
        };

        // Map from dedup_key → index in payload vecs, so duplicates merge sources.
        let mut dc_key_idx: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        let mut idx_key_idx: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        let mut prowlarr_groups: HashMap<String, ProwlarrImportGroup> = HashMap::new();
        let mut linked_prowlarr_base_url =
            input.prowlarr.as_ref().map(|conn| conn.base_url.clone());

        if let Some(session_id) = &input.prowlarr_warmup_session_id {
            let session_id_string = session_id.to_string();
            let snapshot = app
                .get_external_import_monitor_warmup_status(&actor, &session_id_string)
                .await
                .map_err(to_gql_error)?;
            match snapshot.status {
                ExternalImportMonitorWarmupStatus::Queued
                | ExternalImportMonitorWarmupStatus::Running => {
                    payload.prowlarr_connected = true;
                }
                ExternalImportMonitorWarmupStatus::Completed => {
                    let result = app
                        .external_import_prowlarr_warmup_result(&actor, &session_id_string)
                        .await
                        .map_err(to_gql_error)?;
                    payload.prowlarr_connected = true;
                    payload.prowlarr_version = result.version.clone();
                    linked_prowlarr_base_url = Some(result.base_url.clone());
                    let child_names = result
                        .plan
                        .children
                        .iter()
                        .map(|child| child.name.trim().to_string())
                        .filter(|name| !name.is_empty())
                        .collect::<Vec<_>>();
                    merge_direct_prowlarr_group(
                        &mut prowlarr_groups,
                        &result.base_url,
                        &result.api_key,
                        &child_names,
                    );
                }
                ExternalImportMonitorWarmupStatus::Failed => {
                    payload.prowlarr_error = snapshot
                        .error_message
                        .or_else(|| Some("Prowlarr discovery failed".to_string()));
                }
                ExternalImportMonitorWarmupStatus::Canceled => {
                    payload.prowlarr_error = Some("Prowlarr discovery was canceled".to_string());
                }
            }
        }

        if let Some(conn) = &input.prowlarr {
            let config_json = prowlarr_parent_config_json(&conn.base_url, &conn.api_key);
            match app
                .preview_managed_indexer_children(&actor, "prowlarr", Some(&config_json))
                .await
            {
                Ok((validation, plan)) => {
                    payload.prowlarr_connected = true;
                    payload.prowlarr_version = validation.server_version.clone();
                    let child_names = plan
                        .children
                        .into_iter()
                        .map(|child| child.name.trim().to_string())
                        .filter(|name| !name.is_empty())
                        .collect::<Vec<_>>();
                    merge_direct_prowlarr_group(
                        &mut prowlarr_groups,
                        &conn.base_url,
                        &conn.api_key,
                        &child_names,
                    );
                }
                Err(error) => {
                    payload.prowlarr_error = Some(error.to_string());
                }
            }
        }

        for session_id in input.source_warmup_session_ids {
            let session_id_string = session_id.to_string();
            let snapshot = app
                .get_external_import_monitor_warmup_status(&actor, &session_id_string)
                .await
                .map_err(to_gql_error)?;
            let result = app
                .external_import_arr_source_warmup_result(&actor, &session_id_string)
                .await
                .map_err(to_gql_error)?;
            let kind = gql_arr_source_kind(result.kind);
            payload.arr_sources.push(ExternalImportArrSourcePayload {
                session_id: session_id.clone(),
                source_key: result.source_key.clone(),
                kind,
                base_url: result.base_url.clone(),
                connected: result.version.is_some(),
                version: result.version.clone(),
                status: gql_warmup_status(snapshot.status),
                error: snapshot.error_message.clone(),
                file_evidence_direct: result.file_evidence_direct,
                file_evidence_from_history: result.file_evidence_from_history,
                file_evidence_partial: result.file_evidence_partial,
            });

            for arr_root_path in source_mapping_root_paths(&result) {
                payload.root_folders.push(ExternalImportRootFolderPayload {
                    source_warmup_session_id: session_id.clone(),
                    source_key: result.source_key.clone(),
                    kind,
                    arr_root_path,
                });
            }

            for dc in &result.download_clients {
                let mapped = map_download_client(dc, &result.source_key);
                if let Some(&existing) = dc_key_idx.get(&mapped.dedup_key) {
                    push_unique(
                        &mut payload.download_clients[existing].source_keys,
                        &result.source_key,
                    );
                } else {
                    dc_key_idx.insert(mapped.dedup_key.clone(), payload.download_clients.len());
                    payload.download_clients.push(mapped);
                }
            }

            for idx in &result.indexers {
                if external_import::should_skip_imported_indexer(idx) {
                    continue;
                }
                if let Some(detected) =
                    detect_imported_prowlarr_proxy_indexer(idx, linked_prowlarr_base_url.as_deref())
                {
                    merge_prowlarr_group(&mut prowlarr_groups, detected, &result.source_key);
                    continue;
                }

                let mapped = map_indexer(idx, &result.source_key);
                if let Some(&existing) = idx_key_idx.get(&mapped.dedup_key) {
                    push_unique(
                        &mut payload.indexers[existing].source_keys,
                        &result.source_key,
                    );
                } else {
                    idx_key_idx.insert(mapped.dedup_key.clone(), payload.indexers.len());
                    payload.indexers.push(mapped);
                }
            }
        }

        let mut prowlarr_payloads = prowlarr_groups
            .into_values()
            .map(|group| group.to_payload())
            .collect::<Vec<_>>();
        prowlarr_payloads.sort_by(|left, right| left.dedup_key.cmp(&right.dedup_key));
        payload.indexers.extend(prowlarr_payloads);

        Ok(payload)
    }

    /// Apply selected source mappings, imported monitoring state, scan hints, and safe settings.
    /// The operation consumes completed warmup sessions after successful reconciliation.
    async fn finalize_external_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Warmup sessions and validated library root mappings to reconcile into the catalog."
        )]
        input: FinalizeExternalImportInput,
    ) -> GqlResult<FinalizeExternalImportPayload> {
        require_app_permission(ctx, AppPermission::ManageCatalogSettings).await?;
        let actor = actor_from_ctx(ctx)?;
        let app = app_from_ctx(ctx)?;
        if let Some(id) = input.source_import_run_id.as_deref() {
            app.require_source_import_resolved(&actor, id)
                .await
                .map_err(to_gql_error)?;
        }
        maintain_external_import_source_sessions(&app, &actor).await?;

        let mut source_results = BTreeMap::<String, ExternalImportArrSourceWarmupResult>::new();
        for session_id in &input.source_warmup_session_ids {
            let session_id_string = session_id.to_string();
            let snapshot = app
                .get_external_import_monitor_warmup_status(&actor, &session_id_string)
                .await?;
            if snapshot.status != ExternalImportMonitorWarmupStatus::Completed {
                return Err(to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ImportSourceNotReady,
                    format!("source warmup session {session_id_string} is not completed"),
                )));
            }
            let result = app
                .external_import_arr_source_warmup_result(&actor, &session_id_string)
                .await?;
            source_results.insert(session_id_string, result);
        }
        if source_results.is_empty() && input.mappings.is_empty() {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::ImportMappingRequired,
                "at least one source warmup session or mapping is required",
            )));
        }

        let mut source_order = source_results.keys().cloned().collect::<Vec<_>>();
        source_order.sort_by(|left, right| {
            let left_source = source_results
                .get(left)
                .map_or_default(|source| source.source_key.as_str());
            let right_source = source_results
                .get(right)
                .map_or_default(|source| source.source_key.as_str());
            left_source.cmp(right_source).then_with(|| left.cmp(right))
        });
        let source_roots = source_results
            .iter()
            .map(|(session_id, source)| (session_id.clone(), source_mapping_root_paths(source)))
            .collect::<HashMap<_, _>>();
        let mut mappings = HashMap::<String, ResolvedSourceMapping>::new();
        for mapping in input.mappings {
            let facet = mapping.facet.into_domain();
            let library_id = mapping.library_id.to_string();

            // Common to sourced and manual roots: the target library must exist,
            // its facet must match, and the Scryer-host path must be one of its
            // roots (finalize never silently invents a library root).
            let library = app.external_import_library(&actor, &library_id).await?;
            if library.facet != facet {
                return Err(to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ImportLibraryFacetMismatch,
                    format!(
                        "library {library_id} has facet {}, not {}",
                        library.facet.as_str(),
                        facet.as_str()
                    ),
                )));
            }
            let scryer_root_key =
                scryer_domain::normalize_library_root_path(mapping.scryer_root_path.as_str());
            if !library.roots.iter().any(|root| {
                scryer_domain::normalize_library_root_path(&root.path) == scryer_root_key
            }) {
                return Err(to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ImportRootLibraryMismatch,
                    format!(
                        "root '{}' does not belong to library {library_id}",
                        mapping.scryer_root_path
                    ),
                )));
            }

            let dedup_key = match mapping.source_warmup_session_id.as_ref() {
                // ── Sourced root: discovered by a Sonarr/Radarr warmup. Must
                // identify a selected, warmed source root whose kind is
                // compatible with the chosen facet. ──
                Some(session_id_raw) => {
                    let session_id = session_id_raw.to_string();
                    let Some(source_result) = source_results.get(&session_id) else {
                        return Err(to_gql_error(AppError::validation_refused(scryer_interface_core::refusal::InterfaceReason::ImportMappingSourceUnselected,format!(
                            "mapping references unselected source warmup session {session_id}"
                        ))));
                    };
                    let (Some(source_key), Some(kind_value)) =
                        (mapping.source_key.as_deref(), mapping.kind)
                    else {
                        return Err(to_gql_error(AppError::validation_refused(scryer_interface_core::refusal::InterfaceReason::ImportMappingSourceIncomplete,format!(
                            "sourced mapping for session {session_id} must include sourceKey and kind"
                        ))));
                    };
                    let kind = app_arr_source_kind(kind_value);
                    if kind != source_result.kind || source_key != source_result.source_key {
                        return Err(to_gql_error(AppError::validation_refused(scryer_interface_core::refusal::InterfaceReason::ImportMappingSourceMismatch,format!(
                            "mapping for session {session_id} does not match warmed source"
                        ))));
                    }
                    let Some(known_roots) = source_roots.get(&session_id) else {
                        return Err(to_gql_error(AppError::validation_refused(scryer_interface_core::refusal::InterfaceReason::ImportMappingSourceUnselected,format!(
                            "mapping references unselected source warmup session {session_id}"
                        ))));
                    };
                    let mapping_root_key = normalize_import_path_key(&mapping.arr_root_path);
                    if !known_roots
                        .iter()
                        .any(|root| normalize_import_path_key(root) == mapping_root_key)
                    {
                        return Err(to_gql_error(AppError::validation_refused(
                            scryer_interface_core::refusal::InterfaceReason::ImportMappingRootUnknown,
                            format!(
                                "mapping references unknown source root '{}'",
                                mapping.arr_root_path
                            ),
                        )));
                    }
                    if !source_manages_facet(kind, &facet) {
                        return Err(to_gql_error(AppError::validation_refused(
                            scryer_interface_core::refusal::InterfaceReason::ImportMappingFacetMismatch,
                            format!(
                                "mapping facet {} is not compatible with {}",
                                facet.as_str(),
                                kind.as_str()
                            ),
                        )));
                    }
                    mapping_key(&session_id, source_key, &mapping.arr_root_path)
                }
                // ── Manual root: no warmup surfaced it, so there is no
                // monitored-status snapshot to apply. It only registers its
                // Scryer-host path on the target library (validated above) and
                // is keyed by library + path for duplicate detection. ──
                None => manual_mapping_key(&library_id, &scryer_root_key),
            };

            if mappings
                .insert(
                    dedup_key,
                    ResolvedSourceMapping {
                        library_id,
                        source_warmup_session_id: mapping
                            .source_warmup_session_id
                            .as_ref()
                            .map(|session_id| session_id.to_string()),
                        arr_root_path: mapping.arr_root_path,
                        scryer_root_path: mapping.scryer_root_path,
                        facet,
                    },
                )
                .is_some()
            {
                return Err(to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ImportMappingDuplicate,
                    "duplicate source root mapping",
                )));
            }
        }

        for (session_id, source_result) in &source_results {
            for root_path in source_roots.get(session_id).into_iter().flatten() {
                let key = mapping_key(session_id, &source_result.source_key, root_path);
                if !mappings.contains_key(&key) {
                    return Err(to_gql_error(AppError::validation_refused(
                        scryer_interface_core::refusal::InterfaceReason::ImportMappingIncomplete,
                        format!(
                            "missing mapping for source {} root '{}'",
                            source_result.source_key, root_path
                        ),
                    )));
                }
            }
        }

        let quality_profile_settings = app.get_quality_profile_settings(&actor).await?;
        let library_setting_accumulators =
            build_external_import_library_setting_accumulators(&source_results, &mappings);

        // Denominator for the summary step's progress bar, taken from each
        // warmed source's own title count rather than re-counting the snapshot.
        let mut expected_entry_total = 0i32;
        for session_id in &source_order {
            let source_snapshot = app
                .get_external_import_monitor_warmup_status(&actor, session_id)
                .await?;
            let source_result = source_results
                .get(session_id)
                .expect("source order references loaded source");
            let total = match source_result.kind {
                AppArrSourceKind::Radarr => source_snapshot.movies_progress.total,
                AppArrSourceKind::Sonarr => source_snapshot.series_progress.total,
            };
            expected_entry_total = expected_entry_total.saturating_add(total.max(0));
        }

        // Everything above answered synchronously: every `Validation` error the
        // caller can fix still comes back on this request. The apply itself
        // walks every title (and every episode of every series) of every source,
        // which for a large Sonarr library runs far past the GraphQL execution
        // timeout, so it is tracked as a warmup session and polled instead.
        let mut begin = app
            .begin_external_import_monitor_warmup(&actor, EXTERNAL_IMPORT_FINALIZE_FINGERPRINT)
            .await?;
        let finalize_session_id = begin.snapshot.session_id.clone();
        if begin.created {
            begin.snapshot.status = ExternalImportMonitorWarmupStatus::Running;
            begin.snapshot.phase = ExternalImportMonitorWarmupPhase::BuildingSnapshot;
            begin.snapshot.error_message = None;
            // The apply reports through the snapshot-build counters only; the
            // fetch counters belong to the source warmups and stay at a known
            // zero so the aggregate overall progress mirrors the apply.
            begin.snapshot.movies_total_known = true;
            begin.snapshot.series_total_known = true;
            begin.snapshot.episode_fetch_total_known = true;
            begin.snapshot.snapshot_build_total_known = true;
            begin.snapshot.snapshot_build_progress.total = expected_entry_total;
            begin.snapshot.snapshot_build_progress.completed = 0;
            publish_warmup_progress(&app, &finalize_session_id, &mut begin.snapshot).await;

            let app_for_task = app.clone();
            let actor_for_task = actor.clone();
            let session_for_task = finalize_session_id.clone();
            let cancel_token = begin.cancel_token.clone();
            let snapshot_for_task = begin.snapshot.clone();
            app.restore_coordinator().spawn_task(async move {
                run_external_import_finalize_job(
                    app_for_task,
                    actor_for_task,
                    session_for_task,
                    cancel_token,
                    snapshot_for_task,
                    source_results,
                    source_order,
                    mappings,
                    library_setting_accumulators,
                    quality_profile_settings.profiles,
                )
                .await;
            });
        }

        Ok(FinalizeExternalImportPayload {
            monitor_warmup_session_id: ID::from(
                scryer_application::EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_ID,
            ),
            finalize_session_id: ID::from(finalize_session_id),
            progress: from_external_import_monitor_warmup_progress(begin.snapshot),
        })
    }

    /// Accept selected sources durably before starting connection checks.
    async fn start_external_import_sources(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Stable caller-generated request identity reused when a response is lost."
        )]
        request_key: String,
        #[graphql(
            desc = "Fixed selected clients and indexers with the discovery snapshots and credentials required to import them."
        )]
        input: ExecuteExternalImportInput,
    ) -> GqlResult<ExternalImportSourceJobPayload> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        let keys = input
            .selected_download_client_dedup_keys
            .iter()
            .chain(&input.selected_indexer_dedup_keys)
            .cloned()
            .collect();
        if let Some(run) = app
            .existing_source_import(&actor, &request_key, keys)
            .await
            .map_err(to_gql_error)?
        {
            return source_import_payload(&app, &actor, &run.id).await;
        }
        let selections = source_import_selections(&app, &actor, input)
            .await
            .map_err(to_gql_error)?;
        let run = app
            .start_source_import(&actor, &request_key, selections)
            .await
            .map_err(to_gql_error)?;
        source_import_payload(&app, &actor, &run.id).await
    }

    /// Read the caller-owned durable source import and its per-item receipts.
    async fn external_import_source_status(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Accepted source import workflow run identity.")] run_id: ID,
    ) -> GqlResult<ExternalImportSourceJobPayload> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        source_import_payload(&app_from_ctx(ctx)?, &actor, run_id.as_str()).await
    }

    /// Retry only failed or interrupted sources, retaining successful configuration identities.
    async fn retry_external_import_sources(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Caller-owned terminal source import to retry.")] run_id: ID,
        #[graphql(
            desc = "Optional corrected credentials for unresolved sources, keyed by their stable source identities."
        )]
        corrections: Vec<IndexerApiKeyOverrideInput>,
    ) -> GqlResult<ExternalImportSourceJobPayload> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        app.retry_source_import(
            &actor,
            run_id.as_str(),
            corrections
                .into_iter()
                .map(|item| (item.dedup_key, item.api_key))
                .collect(),
        )
        .await
        .map_err(to_gql_error)?;
        source_import_payload(&app, &actor, run_id.as_str()).await
    }

    /// Start importing Sonarr or Radarr custom formats, or Maintainerr rule groups, as disabled rules. Sonarr and Radarr require catalog-settings management and Maintainerr requires system-settings management; repeating a request key returns the run it started.
    async fn start_external_rule_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Stable caller-generated request identity reused when a response is lost."
        )]
        request_key: String,
        #[graphql(desc = "Application, base URL and, for Sonarr or Radarr, API key to read.")]
        input: ExternalRuleImportInput,
    ) -> GqlResult<JobRunPayload> {
        let source = scryer_interface_media::mappers::to_rule_import_source(input.source);
        let actor = require_config_app_permission(ctx, source.required_permission()).await?;
        let app = app_from_ctx(ctx)?;
        let run = app
            .start_rule_import(
                &actor,
                &request_key,
                scryer_application::rule_import::RuleImportConnection {
                    source,
                    base_url: input.base_url,
                    api_key: input.api_key,
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(scryer_interface_media::mappers::from_job_run(
            scryer_application::JobRun::from_record(&run, None),
        ))
    }

    /// Explicitly skip one unresolved terminal source so it no longer blocks finishing setup.
    async fn skip_external_import_source(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Caller-owned terminal source import containing the item.")] run_id: ID,
        #[graphql(desc = "Stable identity of the failed or interrupted source to skip.")]
        key: String,
    ) -> GqlResult<ExternalImportSourceJobPayload> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        app.skip_source_import_item(&actor, run_id.as_str(), &key)
            .await
            .map_err(to_gql_error)?;
        source_import_payload(&app, &actor, run_id.as_str()).await
    }
}

fn source_path_parts(path: &str, windows: bool, absolute: bool) -> Option<Vec<&str>> {
    let is_absolute = path.starts_with('/')
        || (windows
            && (path.starts_with("\\\\")
                || (path.as_bytes().get(1) == Some(&b':')
                    && matches!(path.as_bytes().get(2), Some(b'/' | b'\\')))));
    if absolute != is_absolute
        || (!absolute && windows && (path.starts_with('\\') || path.contains(':')))
    {
        return None;
    }
    let separators: &[_] = if windows { &['/', '\\'] } else { &['/'] };
    let mut parts = Vec::new();
    for part in path.split(separators) {
        match part {
            ".." => return None,
            "" | "." => {}
            _ => parts.push(part),
        }
    }
    Some(parts)
}

fn should_publish_progress(count: i32) -> bool {
    count <= 10 || count % 25 == 0
}

/// Build the only configuration values copied from an Arr download client.
/// Routing categories are Scryer-owned settings and deliberately stay out of
/// this connection payload.
fn imported_download_client_connection_config(
    client_type: &str,
    host: &str,
    port: &str,
    use_ssl: bool,
    url_base: &str,
) -> serde_json::Map<String, serde_json::Value> {
    let mut config = serde_json::Map::new();
    config.insert("host".into(), serde_json::Value::String(host.to_string()));
    config.insert("port".into(), serde_json::Value::String(port.to_string()));
    config.insert("use_ssl".into(), serde_json::Value::Bool(use_ssl));
    config.insert(
        "url_base".into(),
        serde_json::Value::String(url_base.to_string()),
    );
    config.insert(
        "client_type".into(),
        serde_json::Value::String(client_type.to_string()),
    );
    config
}

#[cfg(feature = "resolvers")]
mod resolve;
/// Stands in for the resolvers in the export.
#[cfg(not(feature = "resolvers"))]
mod resolve {}
#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashMap};

    use scryer_application::external_import::{
        ArrDownloadClient, ArrEpisode, ArrIndexer, ArrMediaManagementConfig, ArrMetadataProvider,
        ArrMovie, ArrNamingConfig, ArrQualityProfile, ArrSeries, ArrSeriesSeason,
        ArrSeriesStatistics, ArrSettingValue, ProviderSettings,
    };
    use scryer_application::{
        ExternalIdProvider, ExternalImportArrSourceKind, ExternalImportArrSourceWarmupResult,
        LibraryScanHintFacet, LibraryScanHintSet, LibraryScanHintSource, QualityProfile,
        QualityProfileCriteria, library_scan_file_full_path_key, library_scan_file_leaf_key,
        library_scan_folder_full_path_key, library_scan_folder_leaf_key,
    };
    use scryer_domain::{
        ConfigFieldDef, ConfigFieldRole, ConfigFieldType, ConfigFieldValueSource, MediaFacet,
    };
    use serde_json::Value;

    use super::{
        ExternalImportLibrarySettingDisposition, ExternalImportLibrarySettingKey,
        ResolvedSourceMapping, SONARR_ACTIVE_EPISODE_INSTANCE_CONCURRENCY,
        SONARR_EPISODE_FETCH_CONCURRENCY_PER_INSTANCE,
        build_external_import_library_setting_accumulators,
        derive_external_import_library_setting_applications,
        detect_imported_prowlarr_proxy_indexer, imported_download_client_connection_config,
        imported_indexer_config_json, is_external_import_library_auto_apply_setting,
        map_download_client, map_indexer, merge_direct_prowlarr_group, merge_prowlarr_group,
        merge_series_monitor_entry, movie_monitor_entry_from_arr,
        movie_monitor_merge_key_for_source, movie_scan_hint_from_arr, prowlarr_dedup_key,
        push_sonarr_scan_hints_for_mapping, record_series_setting_sample, remap_import_path,
        series_episode_scan_hint_from_arr, series_folder_scan_hint_from_arr,
        series_monitor_entry_from_arr, series_monitor_merge_key_for_source,
    };
    use scryer_application::{ExternalImportMonitorMovieEntry, ExternalImportMonitorSeriesEntry};

    #[test]
    fn radarr_warmup_builds_movie_hint_with_tmdb_and_imdb() {
        let path = "/Movies/The Lantern Supremacy (2004)";
        let file_path = "/Movies/The Lantern Supremacy (2004)/The Lantern Supremacy.mkv";
        let hint = movie_scan_hint_from_arr(&ArrMovie {
            title: None,
            id: 1,
            root_folder_path: "/Movies".into(),
            path: Some(path.into()),
            file_path: Some(file_path.into()),
            file_evidence: None,
            tmdb_id: Some("2502".into()),
            imdb_id: Some("tt0372183".into()),
            monitored: true,
            quality_profile_id: None,
            minimum_availability: None,
            original_language: None,
            tags: Vec::new(),
        })
        .expect("movie hint");

        assert_eq!(hint.source, LibraryScanHintSource::ExternalImportRadarr);
        assert_eq!(hint.facet, LibraryScanHintFacet::Movie);
        assert_eq!(
            hint.path_key,
            library_scan_file_leaf_key(file_path).unwrap()
        );
        assert_eq!(
            hint.full_path_key,
            library_scan_file_full_path_key(file_path)
        );
        assert!(
            hint.ids
                .iter()
                .any(|id| { id.provider == ExternalIdProvider::Tmdb && id.value == "2502" })
        );
        assert!(
            hint.ids
                .iter()
                .any(|id| { id.provider == ExternalIdProvider::Imdb && id.value == "tt0372183" })
        );
    }

    #[test]
    fn radarr_warmup_omits_numeric_only_imdb_hint() {
        let hint = movie_scan_hint_from_arr(&ArrMovie {
            title: None,
            id: 1,
            root_folder_path: "/Movies".into(),
            path: Some("/Movies/Children of Men (2006)".into()),
            file_path: Some("/Movies/Children of Men (2006)/Children of Men.mkv".into()),
            file_evidence: None,
            tmdb_id: Some("9693".into()),
            imdb_id: Some("9693".into()),
            monitored: true,
            quality_profile_id: None,
            minimum_availability: None,
            original_language: None,
            tags: Vec::new(),
        })
        .expect("movie hint");

        assert!(
            hint.ids
                .iter()
                .any(|id| { id.provider == ExternalIdProvider::Tmdb && id.value == "9693" })
        );
        assert!(
            !hint
                .ids
                .iter()
                .any(|id| id.provider == ExternalIdProvider::Imdb)
        );
    }

    #[test]
    fn radarr_warmup_omits_malformed_imdb_hint() {
        let hint = movie_scan_hint_from_arr(&ArrMovie {
            title: None,
            id: 1,
            root_folder_path: "/Movies".into(),
            path: Some("/Movies/Children of Men (2006)".into()),
            file_path: Some("/Movies/Children of Men (2006)/Children of Men.mkv".into()),
            file_evidence: None,
            tmdb_id: Some("9693".into()),
            imdb_id: Some("tt0206634-extra".into()),
            monitored: true,
            quality_profile_id: None,
            minimum_availability: None,
            original_language: None,
            tags: Vec::new(),
        })
        .expect("movie hint");

        assert!(
            hint.ids
                .iter()
                .any(|id| { id.provider == ExternalIdProvider::Tmdb && id.value == "9693" })
        );
        assert!(
            !hint
                .ids
                .iter()
                .any(|id| id.provider == ExternalIdProvider::Imdb)
        );
    }

    /// Synthetic catalog-scale rehearsal of finalize's CPU-bound half: the scan
    /// hint build plus the entry transform and cross-source merge, with no I/O.
    /// Ignored by default; `SCRYER_BENCH_SERIES` scales it down for comparisons.
    ///
    /// cargo nextest run -p scryer-interface-import --run-ignored all \
    ///   finalize_transform_and_hint_build_at_catalog_scale --no-capture
    #[test]
    #[ignore = "benchmark: run explicitly"]
    fn finalize_transform_and_hint_build_at_catalog_scale() {
        let series_count = std::env::var("SCRYER_BENCH_SERIES")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(100_000);
        let episodes_per_series = std::env::var("SCRYER_BENCH_EPISODES")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(20);
        let facet = MediaFacet::Series;
        let mut scan_hints = LibraryScanHintSet::new();
        let mut series_entries =
            BTreeMap::<(String, String), (MediaFacet, ExternalImportMonitorSeriesEntry)>::new();
        let mut movie_entries =
            BTreeMap::<(String, String), ExternalImportMonitorMovieEntry>::new();

        let started = std::time::Instant::now();
        for index in 0..series_count {
            let series = ArrSeries {
                title: None,
                id: index as i64,
                root_folder_path: "/arr-data/series".into(),
                path: Some(format!("/arr-data/series/Synthetic Show {index:06}")),
                tvdb_id: Some((400_000 + index).to_string()),
                monitored: !index.is_multiple_of(3),
                quality_profile_id: None,
                series_type: None,
                season_folder: Some(true),
                monitor_new_items: None,
                original_language: None,
                tags: Vec::new(),
                seasons: Vec::new(),
                statistics: ArrSeriesStatistics {
                    total_episode_count: None,
                    monitored_episode_count: None,
                },
            };
            let episodes = Vec::from_fn(episodes_per_series, |episode_index| ArrEpisode {
                id: (index * episodes_per_series + episode_index) as i64,
                series_id: index as i64,
                tvdb_id: Some(
                    (9_000_000 + index * episodes_per_series + episode_index).to_string(),
                ),
                season_number: 1,
                episode_number: episode_index as i32 + 1,
                file_path: Some(format!(
                    "/arr-data/series/Synthetic Show {index:06}/Season 01/Synthetic.Show.{index:06}.S01E{:02}.mkv",
                    episode_index + 1
                )),
                file_evidence: None,
                monitored: true,
            });

            push_sonarr_scan_hints_for_mapping(&mut scan_hints, &facet, &series, &episodes);
            let series_id = series.id;
            let entry = series_monitor_entry_from_arr(series, episodes);
            let merge_key =
                series_monitor_merge_key_for_source(&facet, &entry, "sonarr@bench", series_id);
            match series_entries.entry(("library-bench".to_string(), merge_key)) {
                std::collections::btree_map::Entry::Occupied(mut occupied) => {
                    merge_series_monitor_entry(&mut occupied.get_mut().1, entry);
                }
                std::collections::btree_map::Entry::Vacant(vacant) => {
                    vacant.insert((facet.clone(), entry));
                }
            }
        }

        for index in 0..series_count {
            let movie = ArrMovie {
                title: None,
                id: index as i64,
                root_folder_path: "/arr-data/films".into(),
                path: Some(format!("/arr-data/films/Synthetic Film {index:06} (2021)")),
                file_path: Some(format!(
                    "/arr-data/films/Synthetic Film {index:06} (2021)/Synthetic.Film.mkv"
                )),
                file_evidence: None,
                tmdb_id: Some((600_000 + index).to_string()),
                imdb_id: None,
                monitored: index.is_multiple_of(2),
                quality_profile_id: None,
                minimum_availability: None,
                original_language: None,
                tags: Vec::new(),
            };
            if let Some(hint) = movie_scan_hint_from_arr(&movie) {
                scan_hints.push(hint);
            }
            let movie_id = movie.id;
            let entry = movie_monitor_entry_from_arr(&movie);
            let merge_key = movie_monitor_merge_key_for_source(&entry, "radarr@bench", movie_id);
            movie_entries
                .entry(("library-bench".to_string(), merge_key))
                .and_modify(|existing| existing.monitored |= entry.monitored)
                .or_insert(entry);
        }
        let elapsed = started.elapsed();

        assert_eq!(series_entries.len(), series_count);
        assert_eq!(movie_entries.len(), series_count);
        assert!(!scan_hints.is_empty());
        println!(
            "finalize transform + hint build: {series_count} series x {episodes_per_series} episodes + {series_count} movies in {elapsed:?}"
        );
    }

    #[test]
    fn sonarr_warmup_builds_series_hint_with_tvdb() {
        let path = "/Series/Fathomline (2021)";
        let series = ArrSeries {
            title: None,
            id: 1,
            root_folder_path: "/Series".into(),
            path: Some(path.into()),
            tvdb_id: Some("366972".into()),
            monitored: true,
            quality_profile_id: None,
            series_type: None,
            season_folder: None,
            monitor_new_items: None,
            original_language: None,
            tags: Vec::new(),
            seasons: Vec::new(),
            statistics: ArrSeriesStatistics {
                total_episode_count: None,
                monitored_episode_count: None,
            },
        };
        let hint = series_folder_scan_hint_from_arr(&series).expect("series hint");

        assert_eq!(hint.source, LibraryScanHintSource::ExternalImportSonarr);
        assert_eq!(hint.facet, LibraryScanHintFacet::Series);
        assert_eq!(hint.path_key, library_scan_folder_leaf_key(path).unwrap());
        assert_eq!(hint.full_path_key, library_scan_folder_full_path_key(path));
        assert!(
            hint.ids
                .iter()
                .any(|id| { id.provider == ExternalIdProvider::Tvdb && id.value == "366972" })
        );

        let episode_path = "/Series/Fathomline (2021)/Season 01/Fathomline.S01E01.mkv";
        let episode_hint = series_episode_scan_hint_from_arr(
            &series,
            &ArrEpisode {
                id: 1,
                series_id: 1,
                tvdb_id: Some("777001".into()),
                season_number: 1,
                episode_number: 1,
                file_path: Some(episode_path.into()),
                file_evidence: None,
                monitored: true,
            },
        )
        .expect("episode hint");
        assert_eq!(
            episode_hint.path_key,
            library_scan_file_leaf_key(episode_path).unwrap()
        );
        assert_eq!(
            episode_hint.full_path_key,
            library_scan_file_full_path_key(episode_path)
        );
        assert!(
            episode_hint
                .ids
                .iter()
                .any(|id| { id.provider == ExternalIdProvider::Tvdb && id.value == "366972" })
        );
    }

    #[test]
    fn sonarr_snapshot_stages_one_pack_with_two_episode_identities() {
        use scryer_application::ArrFileEvidence;
        use scryer_application::arr_file_snapshot::ArrSnapshotFileOwner;
        use scryer_application::external_import::ArrSourceFile;

        let root = std::env::temp_dir().join("arr-snapshot-test-library");
        let mapping = ResolvedSourceMapping {
            library_id: "test-library".into(),
            source_warmup_session_id: None,
            arr_root_path: r"R:\Library".into(),
            scryer_root_path: root.to_str().expect("local library path").into(),
            facet: MediaFacet::Anime,
        };
        let series = ArrSeries {
            title: None,
            id: 1,
            root_folder_path: mapping.arr_root_path.clone(),
            path: Some(r"r:\LIBRARY\Beacon Signal".into()),
            tvdb_id: Some("12345".into()),
            monitored: true,
            quality_profile_id: None,
            series_type: None,
            season_folder: None,
            monitor_new_items: None,
            original_language: None,
            tags: Vec::new(),
            seasons: Vec::new(),
            statistics: ArrSeriesStatistics::default(),
        };
        let make_episode =
            |number, id, path: Option<&str>, relative_path: Option<&str>, size_bytes, facts| {
                ArrEpisode {
                    id: number as i64,
                    series_id: 1,
                    tvdb_id: None,
                    season_number: 1,
                    episode_number: number,
                    file_path: None,
                    file_evidence: Some(ArrSourceFile {
                        id,
                        owner_id: 1,
                        path: path.map(str::to_owned),
                        relative_path: relative_path.map(str::to_owned),
                        size_bytes,
                        facts,
                        details_loaded: true,
                        history_enriched: false,
                    }),
                    monitored: true,
                }
            };
        let facts = ArrFileEvidence {
            release_group: Some("BeaconGroup".into()),
            ..Default::default()
        };
        let mut episodes = [
            make_episode(1, 7, None, Some(r"Season 01\Pack.mkv"), None, facts.clone()),
            make_episode(
                2,
                7,
                Some(r"R:\Library\Beacon Signal\Season 01\Pack.mkv"),
                None,
                Some(14),
                ArrFileEvidence::default(),
            ),
            make_episode(
                3,
                8,
                Some(r"R:\Library\Other Signal\Season 01\Pack.mkv"),
                None,
                None,
                facts.clone(),
            ),
            make_episode(4, 9, None, Some(r"..\Pack.mkv"), None, facts),
        ];
        let files = super::stage_sonarr_files("run-1", &mapping, &series, &mut episodes);
        assert_eq!(files.len(), 1);
        let file = &files[0];
        let expected = root
            .join("Beacon Signal")
            .join("Season 01")
            .join("Pack.mkv");
        assert_eq!(
            file.path,
            scryer_application::arr_file_snapshot::arr_snapshot_path_key(
                expected.to_str().expect("mapped file path")
            )
            .unwrap()
        );
        assert_eq!(file.size_bytes, Some(14));
        assert_eq!(file.facts.release_group.as_deref(), Some("BeaconGroup"));
        let ArrSnapshotFileOwner::Series { episodes, .. } = &file.owner else {
            panic!("expected series owner");
        };
        assert_eq!(
            episodes
                .iter()
                .map(|episode| episode.episode_number)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
    }

    #[test]
    fn sonarr_mapping_scan_hints_include_series_and_anime_facets() {
        let series_path = "/srv/media/tv/Fathomline (2021)";
        let episode_path = "/srv/media/tv/Fathomline (2021)/Season 01/Fathomline.S01E01.mkv";
        let series = ArrSeries {
            title: None,
            id: 1,
            root_folder_path: "/srv/media/tv".into(),
            path: Some(series_path.into()),
            tvdb_id: Some("366972".into()),
            monitored: true,
            quality_profile_id: None,
            series_type: None,
            season_folder: None,
            monitor_new_items: None,
            original_language: None,
            tags: Vec::new(),
            seasons: Vec::new(),
            statistics: ArrSeriesStatistics {
                total_episode_count: None,
                monitored_episode_count: None,
            },
        };
        let episode = ArrEpisode {
            id: 1,
            series_id: 1,
            tvdb_id: Some("777001".into()),
            season_number: 1,
            episode_number: 1,
            file_path: Some(episode_path.into()),
            file_evidence: None,
            monitored: true,
        };

        for facet in [MediaFacet::Series, MediaFacet::Anime] {
            let mut scan_hints = LibraryScanHintSet::new();
            push_sonarr_scan_hints_for_mapping(
                &mut scan_hints,
                &facet,
                &series,
                std::slice::from_ref(&episode),
            );

            let folder_key = library_scan_folder_leaf_key(series_path).expect("folder key");
            let folder_full_path =
                library_scan_folder_full_path_key(series_path).expect("folder full path key");
            let folder_hint = scan_hints
                .hint_for_scan_path(
                    LibraryScanHintFacet::Series,
                    &folder_key,
                    Some(&folder_full_path),
                )
                .expect("folder hint");
            assert!(
                folder_hint
                    .ids
                    .iter()
                    .any(|id| id.provider == ExternalIdProvider::Tvdb && id.value == "366972")
            );

            let episode_key = library_scan_file_leaf_key(episode_path).expect("episode key");
            let episode_full_path =
                library_scan_file_full_path_key(episode_path).expect("episode full path key");
            let episode_hint = scan_hints
                .hint_for_scan_path(
                    LibraryScanHintFacet::Series,
                    &episode_key,
                    Some(&episode_full_path),
                )
                .expect("episode hint");
            assert!(
                episode_hint
                    .ids
                    .iter()
                    .any(|id| id.provider == ExternalIdProvider::Tvdb && id.value == "366972")
            );
        }
    }

    fn test_warmup_source(
        source_key: &str,
        root_path: &str,
        naming_config: Option<ArrNamingConfig>,
        quality_profiles: Vec<ArrQualityProfile>,
    ) -> ExternalImportArrSourceWarmupResult {
        ExternalImportArrSourceWarmupResult {
            source_key: source_key.into(),
            kind: ExternalImportArrSourceKind::Sonarr,
            base_url: format!("http://{source_key}.local"),
            version: Some("4.0.0".into()),
            root_folders: Vec::new(),
            title_root_paths: vec![root_path.into()],
            naming_config,
            media_management_config: None,
            metadata_providers: Vec::new(),
            quality_profiles,
            signal_warnings: Vec::new(),
            file_evidence_direct: 0,
            file_evidence_from_history: 0,
            file_evidence_partial: false,
            download_clients: Vec::new(),
            indexers: Vec::new(),
        }
    }

    fn test_source_mapping(
        session_id: &str,
        source_key: &str,
        arr_root_path: &str,
        library_id: &str,
    ) -> (String, ResolvedSourceMapping) {
        (
            super::mapping_key(session_id, source_key, arr_root_path),
            ResolvedSourceMapping {
                library_id: library_id.into(),
                source_warmup_session_id: Some(session_id.into()),
                arr_root_path: arr_root_path.into(),
                scryer_root_path: format!("/media/{library_id}"),
                facet: MediaFacet::Anime,
            },
        )
    }

    fn test_arr_series(id: i64, root_path: &str, quality_profile_id: i64) -> ArrSeries {
        ArrSeries {
            title: None,
            id,
            root_folder_path: root_path.into(),
            path: Some(format!("{root_path}/Show {id}")),
            tvdb_id: Some(format!("10{id}")),
            monitored: true,
            quality_profile_id: Some(quality_profile_id),
            series_type: Some("anime".into()),
            season_folder: Some(true),
            monitor_new_items: Some("all".into()),
            original_language: Some("Japanese".into()),
            tags: Vec::new(),
            seasons: vec![ArrSeriesSeason {
                season_number: 0,
                monitored: true,
            }],
            statistics: ArrSeriesStatistics::default(),
        }
    }

    #[test]
    fn external_import_setting_derivation_uses_warmed_arr_signals() {
        let session_id = "source-session";
        let library_id = "anime-library";
        let source_result = ExternalImportArrSourceWarmupResult {
            source_key: "sonarr-main".into(),
            kind: ExternalImportArrSourceKind::Sonarr,
            base_url: "http://sonarr.local".into(),
            version: Some("4.0.0".into()),
            root_folders: Vec::new(),
            title_root_paths: vec!["/srv/anime".into()],
            naming_config: Some(ArrNamingConfig {
                rename_enabled: Some(true),
                replace_illegal_characters: Some(true),
                colon_replacement_format: Some("dash".into()),
                standard_format: Some("{Series Title} - S{season:00}E{episode:00}".into()),
                folder_format: Some("{Series Title} ({Release Year})".into()),
                season_folder_format: None,
                specials_folder_format: None,
            }),
            media_management_config: Some(ArrMediaManagementConfig {
                set_permissions_linux: Some(true),
                chmod_folder: Some("775".into()),
                chown_group: Some("media".into()),
            }),
            metadata_providers: vec![ArrMetadataProvider {
                id: 1,
                name: "Kodi".into(),
                implementation: "XbmcMetadata".into(),
                enable: true,
                fields: ProviderSettings::from([
                    ("seriesMetadata".into(), ArrSettingValue::Bool(true)),
                    ("episodeMetadata".into(), ArrSettingValue::Bool(true)),
                ]),
            }],
            quality_profiles: vec![ArrQualityProfile {
                id: 7,
                name: "HD 1080p".into(),
                language: None,
            }],
            signal_warnings: Vec::new(),
            file_evidence_direct: 0,
            file_evidence_from_history: 0,
            file_evidence_partial: false,
            download_clients: Vec::new(),
            indexers: Vec::new(),
        };
        let source_results = BTreeMap::from([(session_id.to_string(), source_result)]);
        let mappings = HashMap::from([(
            super::mapping_key(session_id, "sonarr-main", "/srv/anime"),
            ResolvedSourceMapping {
                library_id: library_id.into(),
                source_warmup_session_id: Some(session_id.into()),
                arr_root_path: "/srv/anime".into(),
                scryer_root_path: "/media/anime".into(),
                facet: MediaFacet::Anime,
            },
        )]);
        let mut accumulators =
            build_external_import_library_setting_accumulators(&source_results, &mappings);
        let mapping = mappings.values().next().expect("mapping");
        for id in 1..=3 {
            record_series_setting_sample(
                &mut accumulators,
                mapping,
                &ArrSeries {
                    title: None,
                    id,
                    root_folder_path: "/srv/anime".into(),
                    path: Some(format!("/srv/anime/Show {id}")),
                    tvdb_id: Some(format!("10{id}")),
                    monitored: true,
                    quality_profile_id: Some(7),
                    series_type: Some("anime".into()),
                    season_folder: Some(true),
                    monitor_new_items: Some("all".into()),
                    original_language: Some("Japanese".into()),
                    tags: Vec::new(),
                    seasons: vec![ArrSeriesSeason {
                        season_number: 0,
                        monitored: true,
                    }],
                    statistics: ArrSeriesStatistics::default(),
                },
            );
        }
        let catalog_profiles = vec![QualityProfile {
            id: "hd-1080p".into(),
            name: "HD 1080p".into(),
            criteria: QualityProfileCriteria::default(),
        }];

        let applications = derive_external_import_library_setting_applications(
            &accumulators,
            &source_results,
            &catalog_profiles,
        );

        let find = |setting| {
            applications
                .iter()
                .find(|application| application.setting == setting)
                .expect("setting application")
        };
        let rename = find(ExternalImportLibrarySettingKey::RenameEnabled);
        assert_eq!(
            rename.disposition,
            ExternalImportLibrarySettingDisposition::AutoApplied
        );
        assert_eq!(rename.value.bool_value, Some(true));

        let rename_template = find(ExternalImportLibrarySettingKey::RenameTemplate);
        assert_eq!(
            rename_template.disposition,
            ExternalImportLibrarySettingDisposition::Suggested
        );
        assert_eq!(
            rename_template.value.string_value.as_deref(),
            Some("{Series Title} - S{season:00}E{episode:00}")
        );

        let nfo = find(ExternalImportLibrarySettingKey::NfoWriteOnImport);
        assert_eq!(nfo.value.bool_value, Some(true));
        assert_eq!(
            nfo.disposition,
            ExternalImportLibrarySettingDisposition::AutoApplied
        );

        let profile = find(ExternalImportLibrarySettingKey::QualityProfileId);
        assert_eq!(profile.value.string_value.as_deref(), Some("hd-1080p"));
        assert_eq!(
            profile.disposition,
            ExternalImportLibrarySettingDisposition::AutoApplied
        );

        let request_profiles = find(ExternalImportLibrarySettingKey::RequestQualityProfileIds);
        assert_eq!(
            request_profiles.value.string_list_value.as_deref(),
            Some(&["hd-1080p".to_string()][..])
        );

        let monitor_specials = find(ExternalImportLibrarySettingKey::MonitorSpecials);
        assert_eq!(monitor_specials.value.bool_value, Some(true));
    }

    #[test]
    fn external_import_setting_derivation_carries_sonarr_specials_for_series() {
        let session_id = "source-session";
        let library_id = "series-library";
        let source_result = ExternalImportArrSourceWarmupResult {
            source_key: "sonarr-main".into(),
            kind: ExternalImportArrSourceKind::Sonarr,
            base_url: "http://sonarr.local".into(),
            version: Some("4.0.0".into()),
            root_folders: Vec::new(),
            title_root_paths: vec!["/srv/tv".into()],
            naming_config: Some(ArrNamingConfig {
                rename_enabled: Some(true),
                replace_illegal_characters: Some(true),
                colon_replacement_format: Some("dash".into()),
                standard_format: Some("{Series Title} - S{season:00}E{episode:00}".into()),
                folder_format: Some("{Series Title} ({Release Year})".into()),
                season_folder_format: None,
                specials_folder_format: None,
            }),
            media_management_config: Some(ArrMediaManagementConfig {
                set_permissions_linux: Some(true),
                chmod_folder: Some("775".into()),
                chown_group: Some("media".into()),
            }),
            metadata_providers: vec![ArrMetadataProvider {
                id: 1,
                name: "Kodi".into(),
                implementation: "XbmcMetadata".into(),
                enable: true,
                fields: ProviderSettings::from([
                    ("seriesMetadata".into(), ArrSettingValue::Bool(true)),
                    ("episodeMetadata".into(), ArrSettingValue::Bool(true)),
                ]),
            }],
            quality_profiles: vec![ArrQualityProfile {
                id: 7,
                name: "HD 1080p".into(),
                language: None,
            }],
            signal_warnings: Vec::new(),
            file_evidence_direct: 0,
            file_evidence_from_history: 0,
            file_evidence_partial: false,
            download_clients: Vec::new(),
            indexers: Vec::new(),
        };
        let source_results = BTreeMap::from([(session_id.to_string(), source_result)]);
        let mappings = HashMap::from([(
            super::mapping_key(session_id, "sonarr-main", "/srv/tv"),
            ResolvedSourceMapping {
                library_id: library_id.into(),
                source_warmup_session_id: Some(session_id.into()),
                arr_root_path: "/srv/tv".into(),
                scryer_root_path: "/media/tv".into(),
                facet: MediaFacet::Series,
            },
        )]);
        let mut accumulators =
            build_external_import_library_setting_accumulators(&source_results, &mappings);
        let mapping = mappings.values().next().expect("mapping");
        for id in 1..=3 {
            record_series_setting_sample(
                &mut accumulators,
                mapping,
                &ArrSeries {
                    title: None,
                    id,
                    root_folder_path: "/srv/tv".into(),
                    path: Some(format!("/srv/tv/Show {id}")),
                    tvdb_id: Some(format!("10{id}")),
                    monitored: true,
                    quality_profile_id: Some(7),
                    series_type: Some("standard".into()),
                    season_folder: Some(true),
                    monitor_new_items: Some("all".into()),
                    original_language: Some("Japanese".into()),
                    tags: Vec::new(),
                    seasons: vec![ArrSeriesSeason {
                        season_number: 0,
                        monitored: true,
                    }],
                    statistics: ArrSeriesStatistics::default(),
                },
            );
        }
        let catalog_profiles = vec![QualityProfile {
            id: "hd-1080p".into(),
            name: "HD 1080p".into(),
            criteria: QualityProfileCriteria::default(),
        }];

        let applications = derive_external_import_library_setting_applications(
            &accumulators,
            &source_results,
            &catalog_profiles,
        );

        let monitor_specials = applications
            .iter()
            .find(|application| {
                application.setting == ExternalImportLibrarySettingKey::MonitorSpecials
            })
            .expect("series libraries derive Monitor specials from Sonarr's season 0");
        assert_eq!(monitor_specials.value.bool_value, Some(true));
    }

    #[test]
    fn external_import_setting_derivation_skips_missing_source_signal() {
        let library_id = "anime-library";
        let root_path = "/srv/anime";
        let source_results = BTreeMap::from([
            (
                "source-a-session".to_string(),
                test_warmup_source(
                    "sonarr-a",
                    root_path,
                    Some(ArrNamingConfig {
                        rename_enabled: Some(true),
                        replace_illegal_characters: None,
                        colon_replacement_format: None,
                        standard_format: None,
                        folder_format: None,
                        season_folder_format: None,
                        specials_folder_format: None,
                    }),
                    Vec::new(),
                ),
            ),
            (
                "source-b-session".to_string(),
                test_warmup_source("sonarr-b", root_path, None, Vec::new()),
            ),
        ]);
        let mappings = HashMap::from([
            test_source_mapping("source-a-session", "sonarr-a", root_path, library_id),
            test_source_mapping("source-b-session", "sonarr-b", root_path, library_id),
        ]);
        let accumulators =
            build_external_import_library_setting_accumulators(&source_results, &mappings);

        let applications = derive_external_import_library_setting_applications(
            &accumulators,
            &source_results,
            &[],
        );
        let rename = applications
            .iter()
            .find(|application| {
                application.setting == ExternalImportLibrarySettingKey::RenameEnabled
            })
            .expect("rename application");

        assert_eq!(
            rename.disposition,
            ExternalImportLibrarySettingDisposition::Skipped
        );
        assert!(
            rename
                .reason
                .as_deref()
                .is_some_and(|reason| reason.contains("did not report"))
        );
    }

    #[test]
    fn external_import_setting_derivation_reports_all_missing_source_signal() {
        let session_id = "source-session";
        let library_id = "anime-library";
        let root_path = "/srv/anime";
        let source_results = BTreeMap::from([(
            session_id.to_string(),
            test_warmup_source("sonarr-main", root_path, None, Vec::new()),
        )]);
        let mappings = HashMap::from([test_source_mapping(
            session_id,
            "sonarr-main",
            root_path,
            library_id,
        )]);
        let accumulators =
            build_external_import_library_setting_accumulators(&source_results, &mappings);

        let applications = derive_external_import_library_setting_applications(
            &accumulators,
            &source_results,
            &[],
        );
        let rename = applications
            .iter()
            .find(|application| {
                application.setting == ExternalImportLibrarySettingKey::RenameEnabled
            })
            .expect("rename application");

        assert_eq!(
            rename.disposition,
            ExternalImportLibrarySettingDisposition::Skipped
        );
        assert!(
            rename
                .reason
                .as_deref()
                .is_some_and(|reason| reason.contains("did not report"))
        );
    }

    #[test]
    fn external_import_quality_profile_dominance_counts_unmapped_profiles() {
        let session_id = "source-session";
        let library_id = "anime-library";
        let root_path = "/srv/anime";
        let source_results = BTreeMap::from([(
            session_id.to_string(),
            test_warmup_source(
                "sonarr-main",
                root_path,
                None,
                vec![
                    ArrQualityProfile {
                        id: 7,
                        name: "HD 1080p".into(),
                        language: None,
                    },
                    ArrQualityProfile {
                        id: 8,
                        name: "Imported 4K".into(),
                        language: None,
                    },
                ],
            ),
        )]);
        let mappings = HashMap::from([test_source_mapping(
            session_id,
            "sonarr-main",
            root_path,
            library_id,
        )]);
        let mut accumulators =
            build_external_import_library_setting_accumulators(&source_results, &mappings);
        let mapping = mappings.values().next().expect("mapping");
        for id in 1..=3 {
            record_series_setting_sample(
                &mut accumulators,
                mapping,
                &test_arr_series(id, root_path, 7),
            );
        }
        record_series_setting_sample(
            &mut accumulators,
            mapping,
            &test_arr_series(4, root_path, 8),
        );
        let catalog_profiles = vec![QualityProfile {
            id: "hd-1080p".into(),
            name: "HD 1080p".into(),
            criteria: QualityProfileCriteria::default(),
        }];

        let applications = derive_external_import_library_setting_applications(
            &accumulators,
            &source_results,
            &catalog_profiles,
        );
        let profile = applications
            .iter()
            .find(|application| {
                application.setting == ExternalImportLibrarySettingKey::QualityProfileId
            })
            .expect("quality profile application");

        assert_eq!(
            profile.disposition,
            ExternalImportLibrarySettingDisposition::Skipped
        );
        assert!(
            profile
                .reason
                .as_deref()
                .is_some_and(|reason| reason.contains("below confidence"))
        );
    }

    #[test]
    fn external_import_library_reconciliation_does_not_claim_rename_setting() {
        assert!(!is_external_import_library_auto_apply_setting(
            ExternalImportLibrarySettingKey::RenameEnabled
        ));
        assert!(is_external_import_library_auto_apply_setting(
            ExternalImportLibrarySettingKey::NfoWriteOnImport
        ));
    }

    #[test]
    fn map_download_client_marks_qbittorrent_as_supported() {
        let payload = map_download_client(
            &ArrDownloadClient {
                id: 1,
                name: "qBittorrent".into(),
                implementation: "qBittorrent".into(),
                fields: ProviderSettings::from([
                    ("host".into(), ArrSettingValue::Text("qb.local".into())),
                    ("port".into(), ArrSettingValue::Text("8080".into())),
                ]),
            },
            "sonarr",
        );

        assert!(payload.supported);
        assert_eq!(payload.scryer_client_type.as_deref(), Some("qbittorrent"));
        assert_eq!(payload.dedup_key, "qbittorrent:qb.local:8080");
        assert_eq!(payload.source_keys, vec!["sonarr".to_string()]);
    }

    #[test]
    fn imported_download_client_connection_config_excludes_arr_routing_categories() {
        let config = imported_download_client_connection_config(
            "nzbget",
            "nzbget.local",
            "6789",
            true,
            "/rpc",
        );

        assert_eq!(
            config.get("host"),
            Some(&Value::String("nzbget.local".into()))
        );
        assert_eq!(
            config.get("client_type"),
            Some(&Value::String("nzbget".into()))
        );
        assert!(!config.contains_key("category"));
        assert!(!config.contains_key("tvCategory"));
        assert!(!config.contains_key("movieCategory"));
    }

    #[test]
    fn map_indexer_marks_sonarr_torznab_as_supported() {
        let payload = map_indexer(
            &ArrIndexer {
                id: 1,
                name: "Torrent Indexer".into(),
                implementation: "Torznab".into(),
                fields: ProviderSettings::from([(
                    "baseUrl".into(),
                    ArrSettingValue::Text("https://torznab.example".into()),
                )]),
            },
            "sonarr",
        );

        assert!(payload.supported);
        assert_eq!(payload.scryer_provider_type.as_deref(), Some("torznab"));
        assert_eq!(payload.dedup_key, "torznab:https://torznab.example");
        assert_eq!(payload.source_keys, vec!["sonarr".to_string()]);
    }

    #[test]
    fn arr_path_remap_replaces_root_prefix_and_normalizes_trailing_slashes() {
        assert_eq!(
            remap_import_path(
                Some("/arr/movies/Foo (2024)/Foo.mkv".into()),
                "/arr/movies/",
                "/srv/media/movies/"
            ),
            Some("/srv/media/movies/Foo (2024)/Foo.mkv".to_string())
        );
        assert_eq!(
            remap_import_path(
                Some(r"C:\Arr\Series\Show\Season 01\Episode.mkv".into()),
                r"c:\arr\series\",
                r"D:\Media\TV\"
            ),
            Some(r"D:\Media\TV\Show\Season 01\Episode.mkv".to_string())
        );
        assert_eq!(
            remap_import_path(
                Some("C:/Arr/Series/Show/Season 01/Episode.mkv".into()),
                r"c:\arr\series\",
                "/srv/media/tv/"
            ),
            Some("/srv/media/tv/Show/Season 01/Episode.mkv".to_string())
        );
        assert_eq!(
            remap_import_path(
                Some("/arr/movies".into()),
                "/arr/movies/",
                "/srv/media/movies/"
            ),
            Some("/srv/media/movies".to_string())
        );
        assert_eq!(
            remap_import_path(
                Some("/other/Foo.mkv".into()),
                "/arr/movies",
                "/srv/media/movies"
            ),
            Some("/other/Foo.mkv".to_string())
        );
    }

    #[test]
    fn sonarr_episode_fetch_concurrency_is_capped_per_instance_and_globally() {
        assert_eq!(SONARR_EPISODE_FETCH_CONCURRENCY_PER_INSTANCE, 16);
        assert_eq!(SONARR_ACTIVE_EPISODE_INSTANCE_CONCURRENCY, 2);
        assert_eq!(
            SONARR_EPISODE_FETCH_CONCURRENCY_PER_INSTANCE
                * SONARR_ACTIVE_EPISODE_INSTANCE_CONCURRENCY,
            32
        );
    }

    #[test]
    fn map_indexer_marks_sonarr_newznab_preset_as_generic_newznab() {
        let payload = map_indexer(
            &ArrIndexer {
                id: 1,
                name: "NZBGeek".into(),
                implementation: "Newznab".into(),
                fields: ProviderSettings::from([(
                    "baseUrl".into(),
                    ArrSettingValue::Text("https://api.nzbgeek.info".into()),
                )]),
            },
            "sonarr",
        );

        assert!(payload.supported);
        assert_eq!(payload.scryer_provider_type.as_deref(), Some("newznab"));
        assert_eq!(payload.dedup_key, "newznab:https://api.nzbgeek.info");
    }

    #[test]
    fn imported_indexer_config_keeps_base_url_and_api_path_separate() {
        let fields = vec![
            ConfigFieldDef {
                key: "base_url".into(),
                label: "Base URL".into(),
                field_type: ConfigFieldType::String,
                required: true,
                default_value: None,
                value_source: ConfigFieldValueSource::User,
                role: Some(ConfigFieldRole::ConnectionUrl),
                host_binding: None,
                options: vec![],
                help_text: None,
                ..Default::default()
            },
            ConfigFieldDef {
                key: "api_key".into(),
                label: "API Key".into(),
                field_type: ConfigFieldType::Password,
                required: true,
                default_value: None,
                value_source: ConfigFieldValueSource::User,
                role: None,
                host_binding: None,
                options: vec![],
                help_text: None,
                ..Default::default()
            },
            ConfigFieldDef {
                key: "api_path".into(),
                label: "API Path".into(),
                field_type: ConfigFieldType::String,
                required: false,
                default_value: Some("/api".into()),
                value_source: ConfigFieldValueSource::User,
                role: None,
                host_binding: None,
                options: vec![],
                help_text: None,
                ..Default::default()
            },
        ];

        let config_json = imported_indexer_config_json(
            &fields,
            "https://indexer.example",
            Some("secret"),
            Some("/api/v1"),
        );
        let parsed: serde_json::Value =
            serde_json::from_str(&config_json).expect("config json should parse");

        assert_eq!(parsed["base_url"], "https://indexer.example");
        assert_eq!(parsed["api_key"], "secret");
        assert_eq!(parsed["api_path"], "/api/v1");
    }

    #[test]
    fn direct_prowlarr_merge_overrides_arr_key_conflicts_and_keeps_children() {
        let mut groups = HashMap::new();
        merge_prowlarr_group(
            &mut groups,
            scryer_application::external_import::DetectedProwlarrIndexer {
                base_url: "http://prowlarr.local".into(),
                api_key: Some("arr-key-a".into()),
                child_name: "Indexer A".into(),
            },
            "sonarr",
        );
        merge_prowlarr_group(
            &mut groups,
            scryer_application::external_import::DetectedProwlarrIndexer {
                base_url: "http://prowlarr.local".into(),
                api_key: Some("arr-key-b".into()),
                child_name: "Indexer B".into(),
            },
            "radarr",
        );

        merge_direct_prowlarr_group(
            &mut groups,
            "http://prowlarr.local",
            "direct-key",
            &["Indexer B".into(), "Indexer C".into()],
        );

        let group = groups
            .get(&prowlarr_dedup_key("http://prowlarr.local"))
            .expect("merged prowlarr group");
        assert_eq!(group.api_key.as_deref(), Some("direct-key"));
        assert!(!group.api_key_conflict);
        assert_eq!(group.sources, vec!["sonarr", "radarr", "prowlarr"]);
        assert_eq!(
            group.child_names,
            vec![
                "Indexer A".to_string(),
                "Indexer B".to_string(),
                "Indexer C".to_string()
            ]
        );
    }

    #[test]
    fn arr_keys_cannot_degrade_a_direct_prowlarr_key_merged_first() {
        // Preview merges the direct (operator-verified) group BEFORE the arr
        // loop; a differing arr-reported key must neither replace the direct
        // key nor flag a conflict.
        let mut groups = HashMap::new();
        merge_direct_prowlarr_group(
            &mut groups,
            "http://prowlarr.local",
            "direct-key",
            &["Indexer A".into()],
        );
        merge_prowlarr_group(
            &mut groups,
            scryer_application::external_import::DetectedProwlarrIndexer {
                base_url: "http://prowlarr.local".into(),
                api_key: Some("stale-arr-key".into()),
                child_name: "Indexer B".into(),
            },
            "sonarr",
        );

        let group = groups
            .get(&prowlarr_dedup_key("http://prowlarr.local"))
            .expect("merged prowlarr group");
        assert_eq!(group.api_key.as_deref(), Some("direct-key"));
        assert!(!group.api_key_conflict);
        assert!(!group.requires_api_key_override());
        assert_eq!(group.sources, vec!["prowlarr", "sonarr"]);
        assert_eq!(
            group.child_names,
            vec!["Indexer A".to_string(), "Indexer B".to_string()]
        );
    }

    #[test]
    fn linked_prowlarr_proxy_detection_accepts_torznab_without_api_path() {
        let detected = detect_imported_prowlarr_proxy_indexer(
            &ArrIndexer {
                id: 1,
                name: "Torrent Child".into(),
                implementation: "Torznab".into(),
                fields: ProviderSettings::from([(
                    "baseUrl".into(),
                    ArrSettingValue::Text("http://prowlarr.local/12345".into()),
                )]),
            },
            Some("http://prowlarr.local"),
        )
        .expect("linked prowlarr proxy");

        assert_eq!(detected.base_url, "http://prowlarr.local");
        assert_eq!(detected.child_name, "Torrent Child");
    }

    #[test]
    fn direct_linked_prowlarr_detection_does_not_match_other_parents() {
        let detected = detect_imported_prowlarr_proxy_indexer(
            &ArrIndexer {
                id: 1,
                name: "Torrent Child".into(),
                implementation: "Torznab".into(),
                fields: ProviderSettings::from([
                    (
                        "baseUrl".into(),
                        ArrSettingValue::Text("http://other-prowlarr.local/12345".into()),
                    ),
                    ("apiPath".into(), ArrSettingValue::Text("/api".into())),
                ]),
            },
            Some("http://prowlarr.local"),
        );

        assert!(detected.is_none());
    }

    #[test]
    fn each_facet_keeps_its_import_settings() {
        use super::ExternalImportLibrarySettingKey as Key;
        for (facet, nfo, plexmatch, specials) in [
            (MediaFacet::Movie, "nfo.write_on_import.movie", None, None),
            (
                MediaFacet::Series,
                "nfo.write_on_import.series",
                Some("plexmatch.write_on_import.series"),
                Some("series.monitor_specials"),
            ),
            (
                MediaFacet::Anime,
                "nfo.write_on_import.anime",
                Some("plexmatch.write_on_import.anime"),
                Some("anime.monitor_specials"),
            ),
        ] {
            let key = |setting| {
                super::external_import_application_setting_key_name(setting, facet.clone())
            };
            assert_eq!(key(Key::NfoWriteOnImport), Some(nfo));
            assert_eq!(key(Key::PlexmatchWriteOnImport), plexmatch);
            assert_eq!(key(Key::MonitorSpecials), specials);
            assert_eq!(super::monitors_specials(&facet), specials.is_some());
        }
    }

    #[test]
    fn each_source_manages_its_own_facets() {
        for (facet, radarr, sonarr) in [
            (MediaFacet::Movie, true, false),
            (MediaFacet::Series, false, true),
            (MediaFacet::Anime, false, true),
        ] {
            let manages = |kind| super::source_manages_facet(kind, &facet);
            assert_eq!(manages(ExternalImportArrSourceKind::Radarr), radarr);
            assert_eq!(manages(ExternalImportArrSourceKind::Sonarr), sonarr);
        }
    }
}
