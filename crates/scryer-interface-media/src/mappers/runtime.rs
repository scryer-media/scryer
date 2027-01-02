use super::configuration::{stored_secret_keys_from_config_json, support_tier_label};
use super::*;

pub fn from_runtime_path_style(
    style: scryer_application::RuntimePathStyle,
) -> RuntimePathStyleValue {
    match style {
        scryer_application::RuntimePathStyle::Unix => RuntimePathStyleValue::Unix,
        scryer_application::RuntimePathStyle::Windows => RuntimePathStyleValue::Windows,
    }
}

pub fn from_system_health(health: SystemHealth) -> SystemHealthPayload {
    SystemHealthPayload {
        service_ready: health.service_ready,
        db_path: health.db_path,
        datastore_engine: health.datastore_engine,
        datastore_migration_key: health.datastore_migration_key,
        runtime_path_style: from_runtime_path_style(health.runtime_path_style),
        total_titles: health.total_titles as i32,
        monitored_titles: health.monitored_titles as i32,
        total_users: health.total_users as i32,
        titles_movie: health.titles_movie as i32,
        titles_series: health.titles_series as i32,
        titles_anime: health.titles_anime as i32,
        titles_other: health.titles_other as i32,
        recent_events: health.recent_events as i32,
        recent_event_preview: health.recent_event_preview,
        db_migration_version: health.db_migration_version,
        indexer_stats: health
            .indexer_stats
            .into_iter()
            .map(|s| IndexerQueryStatsPayload {
                indexer_id: s.indexer_id.into(),
                indexer_name: s.indexer_name,
                queries_last_24h: s.queries_last_24h as i32,
                successful_last_24h: s.successful_last_24h as i32,
                failed_last_24h: s.failed_last_24h as i32,
                grabs_last_24h: s.grabs_last_24h as i32,
                last_query_at: parse_optional_datetime(
                    s.last_query_at,
                    "indexer stats last_query_at",
                ),
                api_requests_today: s.api_requests_today as i32,
                api_requests_window_started_at: parse_optional_datetime(
                    s.api_requests_window_started_at
                        .map(|day| format!("{day}T00:00:00Z")),
                    "indexer stats api_requests_window_started_at",
                ),
                api_requests_observed_since: parse_optional_datetime(
                    s.api_requests_observed_since,
                    "indexer stats api_requests_observed_since",
                ),
                api_current: s.api_current.map(|v| v as i32),
                api_max: s.api_max.map(|v| v as i32),
                grab_current: s.grab_current.map(|v| v as i32),
                grab_max: s.grab_max.map(|v| v as i32),
            })
            .collect(),
    }
}

pub fn from_smg_version_compatibility_notice(
    notice: SmgVersionCompatibilityNotice,
) -> SmgVersionCompatibilityNoticePayload {
    SmgVersionCompatibilityNoticePayload {
        status: notice.status.into_wire(),
        minimum_version: notice.minimum_version,
        your_version: notice.your_version,
        message: notice.message,
        upgrade_deadline: notice.upgrade_deadline,
    }
}

pub fn from_smg_scryer_update_notice(
    notice: SmgScryerUpdateNotice,
) -> SmgScryerUpdateNoticePayload {
    SmgScryerUpdateNoticePayload {
        available: notice.available,
        current_version: notice.current_version,
        latest_version: notice.latest_version,
        latest_tag: notice.latest_tag,
        release_url: notice.release_url,
        published_at: parse_optional_datetime(notice.published_at, "SMG notice published_at"),
        checked_at: parse_required_datetime(&notice.checked_at, "SMG notice checked_at"),
    }
}

pub fn from_application_upgrade_status(
    assessment: scryer_application::application_upgrade::InstallationAssessment,
    current_version: String,
    update_notice: Option<scryer_application::SmgScryerUpdateNotice>,
    active_run: Option<scryer_application::JobRun>,
    latest_run: Option<scryer_application::JobRun>,
) -> ApplicationUpgradeStatusPayload {
    let (update_version, update_tag, update_available) = match update_notice {
        Some(notice) => (
            Some(notice.latest_version),
            Some(notice.latest_tag),
            notice.available,
        ),
        None => (None, None, false),
    };

    ApplicationUpgradeStatusPayload {
        current_version,
        update_version,
        update_tag,
        update_available,
        installation_kind: match assessment.kind {
            scryer_application::application_upgrade::InstallationKind::Portable => {
                ApplicationInstallationKindValue::Portable
            }
            scryer_application::application_upgrade::InstallationKind::DirectMsi => {
                ApplicationInstallationKindValue::DirectMsi
            }
            scryer_application::application_upgrade::InstallationKind::MacosAppBundle => {
                ApplicationInstallationKindValue::MacosAppBundle
            }
            scryer_application::application_upgrade::InstallationKind::Docker => {
                ApplicationInstallationKindValue::Docker
            }
            scryer_application::application_upgrade::InstallationKind::Homebrew => {
                ApplicationInstallationKindValue::Homebrew
            }
            scryer_application::application_upgrade::InstallationKind::Winget => {
                ApplicationInstallationKindValue::Winget
            }
            scryer_application::application_upgrade::InstallationKind::WindowsSupervised => {
                ApplicationInstallationKindValue::WindowsSupervised
            }
            scryer_application::application_upgrade::InstallationKind::Disabled => {
                ApplicationInstallationKindValue::Disabled
            }
            scryer_application::application_upgrade::InstallationKind::Unsupported => {
                ApplicationInstallationKindValue::Unsupported
            }
        },
        management_owner: match assessment.owner {
            scryer_application::application_upgrade::ManagementOwner::InApp => {
                ApplicationUpgradeOwnerValue::InApp
            }
            scryer_application::application_upgrade::ManagementOwner::Operator => {
                ApplicationUpgradeOwnerValue::Operator
            }
        },
        eligible: assessment.eligible,
        eligibility_reason: assessment.reason.as_str().to_string(),
        active_run: active_run.map(from_job_run),
        latest_run: latest_run.map(from_job_run),
    }
}

pub fn from_rule_set(rs: RuleSet) -> RuleSetPayload {
    RuleSetPayload {
        facets_unreadable: rs.facets_unreadable(),
        id: rs.id.into(),
        name: rs.name,
        description: rs.description,
        rego_source: scryer_rules::strip_editor_source(&rs.rego_source),
        enabled: rs.enabled,
        priority: rs.priority,
        evaluation_phase: rs
            .unreadable
            .evaluation_phase
            .unwrap_or_else(|| rs.evaluation_phase.as_storage_str().to_string()),
        disabled_reason: rs.disabled_reason,
        disabled_reason_code: rs
            .disabled_reason_code
            .as_ref()
            .map(RuleDisabledReasonValue::from_domain),
        exclusive_group: rs.exclusive_group,
        applied_facets: rs
            .applied_facets
            .known()
            .map(|facet| facet.as_str().to_string())
            .collect(),
        is_managed: rs.is_managed,
        managed_key: rs.managed_key,
        managed_tag_filter: rs.managed_tag_filter,
        created_at: rs.created_at,
        updated_at: rs.updated_at,
        builder_model: None,
    }
}

/// A tracked rule pack with what its members' rule sets say now.
pub fn from_tracked_rule_pack(
    installation: RulePackInstallation,
    available_version: Option<String>,
    auto_update_available: bool,
    rule_sets: &std::collections::HashMap<String, RuleSet>,
) -> TrackedRulePackPayload {
    TrackedRulePackPayload {
        pack_id: installation.pack_id,
        name: installation.name,
        version: installation.version,
        digest: installation.digest,
        customizable: installation.customizable,
        revision: installation.revision.into(),
        auto_update: installation.auto_update,
        available_version,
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
                    rule_set_id: member.rule_set_id.into(),
                    removed: member.removed,
                    enabled: rule_set.map(|rule_set| rule_set.enabled),
                    priority: rule_set.map(|rule_set| rule_set.priority),
                    name: rule_set.map(|rule_set| rule_set.name.clone()),
                    description: rule_set.map(|rule_set| rule_set.description.clone()),
                    applied_facets: rule_set.map_or_default(|rule_set| {
                        rule_set
                            .applied_facets
                            .known()
                            .map(|facet| facet.as_str().to_string())
                            .collect()
                    }),
                    facet_scope: rule_set.map_or_default(|rule_set| {
                        rule_set
                            .facet_scope
                            .known()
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

pub fn from_registry_plugin(p: RegistryPlugin) -> RegistryPluginPayload {
    RegistryPluginPayload {
        id: p.id.into(),
        name: p.name,
        description: p.description,
        version: p.version,
        latest_version: p.latest_version,
        plugin_type: p.plugin_type,
        provider_type: p.provider_type,
        author: p.author,
        official: p.official,
        publisher: p.publisher,
        support_tier: support_tier_label(p.support_tier),
        status: p.status,
        docs_url: p.docs_url,
        source_repo: p.source_repo,
        builtin: p.builtin,
        source_url: p.source_url,
        source_kind: p.source_kind,
        blocked_reason: p.blocked_reason,
        blocked_reason_code: p.blocked_reason_code,
        bytes: p.bytes.map(Long::from_u64_saturating),
        is_installed: p.is_installed,
        is_enabled: p.is_enabled,
        installed_version: p.installed_version,
        update_available: p.update_available,
        install_in_progress: p.install_in_progress,
        default_base_url: p.default_base_url,
    }
}

pub fn from_plugin_install_progress(
    snapshot: scryer_application::PluginInstallProgressSnapshot,
) -> PluginInstallProgressPayload {
    PluginInstallProgressPayload {
        plugin_id: snapshot.plugin_id.into(),
        operation_kind: match snapshot.operation_kind {
            scryer_application::PluginInstallOperationKind::Install => {
                PluginInstallOperationKindValue::Install
            }
            scryer_application::PluginInstallOperationKind::Upgrade => {
                PluginInstallOperationKindValue::Upgrade
            }
        },
        state: match snapshot.state {
            scryer_application::PluginInstallState::Downloading => {
                PluginInstallStateValue::Downloading
            }
            scryer_application::PluginInstallState::Verifying => PluginInstallStateValue::Verifying,
            scryer_application::PluginInstallState::Installing => {
                PluginInstallStateValue::Installing
            }
            scryer_application::PluginInstallState::Succeeded => PluginInstallStateValue::Succeeded,
            scryer_application::PluginInstallState::Failed => PluginInstallStateValue::Failed,
        },
        label: snapshot.label,
        step_index: snapshot.step_index,
        step_count: snapshot.step_count,
        message: snapshot.message,
        error: snapshot.error,
    }
}

pub fn from_external_import_monitor_warmup_progress(
    snapshot: scryer_application::ExternalImportMonitorWarmupProgressSnapshot,
) -> ExternalImportMonitorWarmupProgressPayload {
    let map_phase_progress =
        |progress: scryer_application::ExternalImportMonitorWarmupPhaseProgress| {
            LibraryScanPhaseProgressPayload {
                total: progress.total,
                completed: progress.completed,
                failed: progress.failed,
            }
        };

    ExternalImportMonitorWarmupProgressPayload {
        session_id: snapshot.session_id.into(),
        status: match snapshot.status {
            scryer_application::ExternalImportMonitorWarmupStatus::Queued => {
                ExternalImportMonitorWarmupStatusValue::Queued
            }
            scryer_application::ExternalImportMonitorWarmupStatus::Running => {
                ExternalImportMonitorWarmupStatusValue::Running
            }
            scryer_application::ExternalImportMonitorWarmupStatus::Completed => {
                ExternalImportMonitorWarmupStatusValue::Completed
            }
            scryer_application::ExternalImportMonitorWarmupStatus::Canceled => {
                ExternalImportMonitorWarmupStatusValue::Canceled
            }
            scryer_application::ExternalImportMonitorWarmupStatus::Failed => {
                ExternalImportMonitorWarmupStatusValue::Failed
            }
        },
        phase: match snapshot.phase {
            scryer_application::ExternalImportMonitorWarmupPhase::LoadingIndexers => {
                ExternalImportMonitorWarmupPhaseValue::LoadingIndexers
            }
            scryer_application::ExternalImportMonitorWarmupPhase::LoadingMovies => {
                ExternalImportMonitorWarmupPhaseValue::LoadingMovies
            }
            scryer_application::ExternalImportMonitorWarmupPhase::LoadingSeries => {
                ExternalImportMonitorWarmupPhaseValue::LoadingSeries
            }
            scryer_application::ExternalImportMonitorWarmupPhase::LoadingEpisodes => {
                ExternalImportMonitorWarmupPhaseValue::LoadingEpisodes
            }
            scryer_application::ExternalImportMonitorWarmupPhase::BuildingSnapshot => {
                ExternalImportMonitorWarmupPhaseValue::BuildingSnapshot
            }
            scryer_application::ExternalImportMonitorWarmupPhase::Ready => {
                ExternalImportMonitorWarmupPhaseValue::Ready
            }
        },
        started_at: parse_required_datetime(
            &snapshot.started_at,
            "external import warmup started_at",
        ),
        updated_at: parse_required_datetime(
            &snapshot.updated_at,
            "external import warmup updated_at",
        ),
        overall_total_known: snapshot.overall_total_known,
        overall_progress: map_phase_progress(snapshot.overall_progress),
        movies_total_known: snapshot.movies_total_known,
        movies_progress: map_phase_progress(snapshot.movies_progress),
        series_total_known: snapshot.series_total_known,
        series_progress: map_phase_progress(snapshot.series_progress),
        episode_fetch_total_known: snapshot.episode_fetch_total_known,
        episode_fetch_expected_total: snapshot.episode_fetch_expected_total,
        episode_fetch_expected_monitored_total: snapshot.episode_fetch_expected_monitored_total,
        episode_fetch_progress: map_phase_progress(snapshot.episode_fetch_progress),
        snapshot_build_total_known: snapshot.snapshot_build_total_known,
        snapshot_build_progress: map_phase_progress(snapshot.snapshot_build_progress),
        matched_movie_count: snapshot.matched_movie_count,
        matched_series_count: snapshot.matched_series_count,
        unmatched_movie_count: snapshot.unmatched_movie_count,
        unmatched_series_count: snapshot.unmatched_series_count,
        ambiguous_movie_count: snapshot.ambiguous_movie_count,
        ambiguous_series_count: snapshot.ambiguous_series_count,
        error_message: snapshot.error_message,
    }
}

pub fn from_notification_channel(
    ch: scryer_domain::NotificationChannelConfig,
) -> NotificationChannelPayload {
    from_notification_channel_with_fields(ch, &[])
}

pub fn from_notification_channel_with_fields(
    ch: scryer_domain::NotificationChannelConfig,
    config_fields: &[ConfigFieldDef],
) -> NotificationChannelPayload {
    let stored_secret_keys = stored_secret_keys_from_config_json(&ch.config_json, config_fields);
    NotificationChannelPayload {
        id: ch.id.into(),
        name: ch.name,
        channel_type: ch.channel_type.as_str().to_string(),
        config: provider_config_values_from_json_with_fields(Some(&ch.config_json), config_fields),
        stored_secret_keys,
        media_server_connection_id: ch.media_server_connection_id.map(Into::into),
        is_enabled: ch.is_enabled,
        blocked_reason: None,
        created_at: ch.created_at,
        updated_at: ch.updated_at,
    }
}

pub fn from_notification_subscription(
    sub: scryer_domain::NotificationSubscription,
) -> NotificationSubscriptionPayload {
    NotificationSubscriptionPayload {
        id: sub.id.into(),
        channel_id: sub.channel_id.map(Into::into),
        target_kind: sub.target_kind.as_str().to_string(),
        target_id: sub.target_id.into(),
        event_type: sub.event_type.as_str().to_string(),
        scope: sub.scope,
        scope_id: sub.scope_id,
        is_enabled: sub.is_enabled,
        created_at: sub.created_at,
        updated_at: sub.updated_at,
    }
}

pub fn from_notification_target(
    target: scryer_domain::NotificationTarget,
) -> NotificationTargetPayload {
    NotificationTargetPayload {
        id: target.id.into(),
        target_kind: target.target_kind.as_str().to_string(),
        name: target.name,
        provider_type: target.provider_type,
        media_server_provider: target
            .media_server_provider
            .map(MediaServerProviderValue::from_domain),
        media_server_connection_id: target.media_server_connection_id.map(Into::into),
        is_enabled: target.is_enabled,
    }
}

pub fn from_domain_event(event: DomainEvent) -> DomainEventEnvelopePayload {
    let (stream_kind, stream_id) = match event.stream {
        scryer_domain::DomainEventStream::Global => (StreamKindValue::Global, None),
        scryer_domain::DomainEventStream::User { user_id } => {
            (StreamKindValue::User, Some(user_id))
        }
        scryer_domain::DomainEventStream::Title { title_id } => {
            (StreamKindValue::Title, Some(title_id))
        }
        scryer_domain::DomainEventStream::LibraryScan { session_id } => {
            (StreamKindValue::LibraryScan, Some(session_id))
        }
        scryer_domain::DomainEventStream::JobRun { run_id } => {
            (StreamKindValue::JobRun, Some(run_id))
        }
        scryer_domain::DomainEventStream::DownloadQueueItem { item_id } => {
            (StreamKindValue::DownloadQueueItem, Some(item_id))
        }
    };

    DomainEventEnvelopePayload {
        sequence: Long::from(event.sequence),
        event_id: event.event_id.into(),
        occurred_at: event.occurred_at,
        actor_kind: event.actor_kind.into(),
        actor_user_id: event.actor_user_id.map(Into::into),
        actor_display_name: event.actor_display_name,
        title_id: event.title_id.map(Into::into),
        facet: event.facet.map(MediaFacetValue::from_domain),
        event_type: DomainEventTypeValue::from_domain(event.payload.event_type()),
        stream_kind,
        stream_id: stream_id.map(Into::into),
        payload_json: graphql_turbo::Json(
            serde_json::to_value(event.payload).unwrap_or(serde_json::Value::Null),
        ),
    }
}

pub fn from_plugin_installation(inst: PluginInstallation) -> PluginInstallationPayload {
    PluginInstallationPayload {
        id: inst.id.into(),
        plugin_id: inst.plugin_id.into(),
        name: inst.name,
        description: inst.description,
        version: inst.version,
        sdk_version: inst.sdk_version,
        sdk_constraint: inst.sdk_constraint,
        plugin_type: inst.plugin_type,
        provider_type: inst.provider_type,
        is_enabled: inst.is_enabled,
        is_builtin: inst.is_builtin,
        source_kind: match inst.source_kind {
            scryer_domain::PluginSourceKind::Bundled => "bundled".to_string(),
            scryer_domain::PluginSourceKind::Downloaded => "downloaded".to_string(),
            scryer_domain::PluginSourceKind::Community => "community".to_string(),
            scryer_domain::PluginSourceKind::Manual => "manual".to_string(),
        },
        source_url: inst.source_url,
        publisher: inst.publisher,
        support_tier: support_tier_label(inst.support_tier),
        docs_url: inst.docs_url,
        source_repo: inst.source_repo,
        manifest_url: inst.manifest_url,
        wasm_digest: inst.wasm_digest,
        artifact_digest: inst.artifact_digest,
        installed_at: inst.installed_at,
        updated_at: inst.updated_at,
    }
}

pub fn from_plugin_catalog_status(status: PluginCatalogStatus) -> PluginCatalogStatusPayload {
    PluginCatalogStatusPayload {
        refresh_state: CatalogRefreshStateValue::from_app_str(&status.refresh_state),
        github_available: status.github_available,
        last_checked_at: parse_optional_datetime(
            status.last_checked_at,
            "plugin catalog last_checked_at",
        ),
        outage_message: status.outage_message,
        blocked_actions: status.blocked_actions,
        restore_warnings: status.restore_warnings,
        last_error: status.last_error,
    }
}

pub fn from_manual_plugin_preview(preview: ManualPluginPreview) -> ManualPluginPreviewPayload {
    ManualPluginPreviewPayload {
        github_repo_url: preview.github_repo_url,
        plugin: from_registry_plugin(preview.plugin),
    }
}

pub fn from_backup_info(info: BackupInfo) -> Result<BackupInfoPayload, String> {
    Ok(BackupInfoPayload {
        filename: info.filename,
        size_bytes: Long::from_u64_saturating(info.size_bytes),
        created_at: parse_datetime(&info.created_at, "backup created_at")?,
        format_version: info.format_version,
        source_engine: info.source_engine,
        source_migration_key: info.source_migration_key,
        encrypted: info.encrypted,
        row_counts: info
            .row_counts
            .into_iter()
            .map(|(table, row_count)| BackupRowCountPayload {
                table,
                row_count: Long::from_u64_saturating(row_count),
            })
            .collect(),
        trigger: info.trigger.as_str().to_string(),
        status: info.status.as_str().to_string(),
        error_message: info.error_message,
    })
}

pub fn from_rss_sync_report(report: RssSyncReport) -> RssSyncReportPayload {
    RssSyncReportPayload {
        releases_fetched: report.releases_fetched as i32,
        releases_matched: report.releases_matched as i32,
        releases_grabbed: report.releases_grabbed as i32,
        releases_held: report.releases_held as i32,
    }
}

pub fn from_pending_release(pr: PendingRelease) -> PendingReleasePayload {
    PendingReleasePayload {
        id: pr.id.into(),
        wanted_item_id: pr.wanted_item_id.into(),
        title_id: pr.title_id.into(),
        release_title: pr.release_title,
        // The pending row keeps the live URL because a delayed grab fetches
        // from it; the API only ever shows it without the indexer key.
        release_url: scryer_application::url_redaction::redact_optional_url_credentials(
            pr.release_url,
        ),
        release_size_bytes: pr.release_size_bytes.map(Long::from),
        release_score: pr.release_score,
        scoring_log_json: pr.scoring_log_json.map(json_string_to_value),
        indexer_source: pr.indexer_source,
        indexer_id: pr.indexer_id.map(ID),
        published_at: parse_optional_datetime(pr.published_at, "pending release published_at"),
        seeders: pr.seeders,
        added_at: parse_required_datetime(&pr.added_at, "pending release added_at"),
        delay_until: parse_required_datetime(&pr.delay_until, "pending release delay_until"),
        last_decision: crate::resolve::release_decision_from_recorded(
            pr.last_decision_code.as_deref(),
        ),
        last_decision_code: pr.last_decision_code,
        role: PendingReleaseRoleValue::from_application(pr.role),
        status: PendingReleaseStatusValue::from_application(pr.status),
        profile_slot: pr.profile_slot,
    }
}

pub fn from_pp_script(s: scryer_domain::PostProcessingScript) -> PostProcessingScriptPayload {
    let enabled = s.is_effective();
    let facets_unreadable = s.facets_unreadable();
    PostProcessingScriptPayload {
        id: s.id.into(),
        name: s.name,
        description: s.description,
        script_type: s.script_type.as_str().to_string(),
        script_content: s.script_content,
        enabled,
        facets_unreadable,
        applied_facets: if facets_unreadable {
            Vec::new()
        } else {
            s.applied_facets.to_strings()
        },
        execution_mode: s.execution_mode.into(),
        timeout_secs: s.timeout_secs as i32,
        priority: s.priority,
        debug: s.debug,
        language: s.language.into(),
        trigger: s.trigger.into(),
        schedule_description: s
            .schedule
            .as_ref()
            .map(scryer_application::scripts::schedule::describe_schedule),
        schedule: s.schedule.map(Into::into),
        run_on_startup: s.run_on_startup,
        created_at: s.created_at,
        updated_at: s.updated_at,
    }
}

pub fn from_pp_script_run(
    r: scryer_domain::PostProcessingScriptRun,
) -> PostProcessingScriptRunPayload {
    PostProcessingScriptRunPayload {
        id: r.id.into(),
        script_id: r.script_id.into(),
        script_name: r.script_name,
        title_id: r.title_id.map(Into::into),
        title_name: r.title_name,
        facet: r.facet.as_deref().and_then(MediaFacetValue::parse),
        file_path: r.file_path,
        status: r.status.as_str().to_string(),
        exit_code: r.exit_code,
        stdout_tail: r.stdout_tail,
        stderr_tail: r.stderr_tail,
        duration_ms: r.duration_ms.map(|v| v as i32),
        started_at: parse_required_datetime(&r.started_at, "post-processing script run started_at"),
        completed_at: parse_optional_datetime(
            r.completed_at,
            "post-processing script run completed_at",
        ),
    }
}

fn history_scoring(json: Option<&str>) -> Option<HistoryScoringPayload> {
    let value: serde_json::Value = scryer_codec::json::from_str(json?).ok()?;
    let data = value.get("data").unwrap_or(&value);
    let snapshot = data
        .get("release_facts")
        .and_then(|facts| facts.get("scoring"))
        .and_then(|scoring| {
            serde_json::from_value::<scryer_domain::GrabScoringSnapshot>(scoring.clone()).ok()
        });
    let snapshot = snapshot.or_else(|| {
        if value.get("type")?.as_str()? != "file_upgraded" {
            return None;
        }
        let score = i32::try_from(data.get("new_score")?.as_i64()?).ok()?;
        let previous = data
            .get("old_score")
            .and_then(|v| v.as_i64())
            .and_then(|v| i32::try_from(v).ok());
        Some(scryer_domain::GrabScoringSnapshot {
            candidate_score: score,
            previous_score: previous,
            delta: previous.map(|previous| i64::from(score) - i64::from(previous)),
            decision_code: "upgrade".into(),
            comparisons: vec![],
            entries: vec![],
            decided_by: None,
        })
    })?;
    Some(HistoryScoringPayload {
        decided_by: crate::resolve::deciding_step_from_recorded(snapshot.decided_by.as_deref()),
        candidate_score: snapshot.candidate_score,
        previous_score: snapshot.previous_score,
        delta: snapshot.delta.map(Into::into),
        decision_code: snapshot.decision_code,
        comparisons: snapshot
            .comparisons
            .into_iter()
            .map(|comparison| HistoryScoreComparisonPayload {
                file_id: comparison.file_id.into(),
                episode_ids: comparison.episode_ids.into_iter().map(Into::into).collect(),
                previous_score: comparison.previous_score,
                delta: comparison.delta.into(),
            })
            .collect(),
        entries: snapshot
            .entries
            .into_iter()
            .map(|entry| ScoreEvaluationEntryPayload {
                code: entry.code,
                delta: entry.delta,
                kind: entry.kind,
                source: entry.source,
                origin: entry.origin,
            })
            .collect(),
    })
}

/// The quality profile key a history event recorded. Events of the main
/// quality profile, and events recorded before keys were, carry none.
fn history_profile_slot(json: Option<&str>) -> scryer_domain::ProfileSlot {
    let Some(value) =
        json.and_then(|json| scryer_codec::json::from_str::<serde_json::Value>(json).ok())
    else {
        return scryer_domain::ProfileSlot::main();
    };
    let data = value.get("data").unwrap_or(&value);
    data.get("profile_slot")
        .and_then(serde_json::Value::as_str)
        .map(|key| scryer_domain::ProfileSlot::from_stored(key.to_string()))
        .unwrap_or_default()
}

/// Names the added quality profile of each history row that has one, from one
/// read of the page's titles. Rows of the main quality profile are left null,
/// and a page without added-profile rows reads nothing.
pub async fn name_history_quality_profiles(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    items: &mut [TitleHistoryEventPayload],
) -> scryer_application::AppResult<()> {
    let mut title_ids = items
        .iter()
        .filter(|item| !item.profile_slot.is_main())
        .filter_map(|item| item.title_id.as_ref().map(|id| id.to_string()))
        .collect::<Vec<_>>();
    if title_ids.is_empty() {
        return Ok(());
    }
    title_ids.sort();
    title_ids.dedup();
    let profiles = app.title_quality_profiles(actor, &title_ids).await?;
    for item in items.iter_mut() {
        if item.profile_slot.is_main() {
            continue;
        }
        let Some(title_profiles) = item
            .title_id
            .as_ref()
            .and_then(|title_id| profiles.get(title_id.as_str()))
        else {
            continue;
        };
        item.quality_profile = Some(QualityProfileAssignmentPayload::from_title_profiles(
            &item.profile_slot,
            Some(title_profiles.as_slice()),
        ));
    }
    Ok(())
}

pub fn from_title_history_record(
    record: TitleHistoryRecord,
) -> scryer_application::AppResult<TitleHistoryEventPayload> {
    let scoring = history_scoring(record.data_json.as_deref());
    let profile_slot = history_profile_slot(record.data_json.as_deref());
    Ok(TitleHistoryEventPayload {
        scoring,
        id: record.id.into(),
        title_id: record.title_id.map(Into::into),
        title_name: record.title_name,
        poster_url: record.poster_url,
        library_id: record.library_id.map(Into::into),
        facet: record.facet.map(MediaFacetValue::from_domain),
        size_bytes: record.size_bytes.map(Long::from),
        episode_id: record.episode_id.map(Into::into),
        episode_ids: record.episode_ids.into_iter().map(Into::into).collect(),
        collection_id: record.collection_id.map(Into::into),
        event_type: record.event_type.as_str().to_string(),
        actor_kind: record.actor_kind.map(Into::into),
        actor_user_id: record.actor_user_id.map(Into::into),
        actor_display_name: record.actor_display_name,
        source_title: record.source_title,
        display_title: record.display_title,
        source_system: record.source_system,
        source_ref: record.source_ref,
        source_provider: record.source_hint.clone(),
        source_hint: record.source_hint,
        quality: record.quality,
        download_id: record.download_id,
        client_id: record.client_id.map(Into::into),
        client_name: record.client_name,
        import_id: record.import_id.map(Into::into),
        skip_reason: record.skip_reason,
        retry_requires_password: record.retry_requires_password,
        failure_reason: record.failure_reason,
        failure_reason_code: record.failure_reason_code,
        import_source_fault: record
            .import_source_fault
            .map(ImportSourceFaultValue::from_domain),
        blocklist_reason: record.blocklist_reason,
        source_path: record.source_path,
        dest_path: record.dest_path,
        file_placements: record.file_placements,
        quality_profile: None,
        profile_slot,
        data_json: record.data_json.map(json_string_to_value),
        occurred_at: parse_datetime(&record.occurred_at, "title history occurred_at")
            .map_err(scryer_application::AppError::Repository)?,
        created_at: parse_datetime(&record.created_at, "title history created_at")
            .map_err(scryer_application::AppError::Repository)?,
    })
}

pub fn from_title_history_page(
    page: TitleHistoryPage,
) -> scryer_application::AppResult<TitleHistoryPagePayload> {
    let items = page
        .records
        .into_iter()
        .map(from_title_history_record)
        .collect::<scryer_application::AppResult<Vec<_>>>()?;
    Ok(TitleHistoryPagePayload {
        items,
        has_more: page.has_more,
    })
}

/// Media-request storage keeps the flattened, lowercase normalization of the
/// monitor type ("futureepisodes"); the API exposes the typed enum.
pub(super) fn monitor_type_value_from_normalized(value: &str) -> Option<MonitorTypeValue> {
    match value {
        "monitored" => Some(MonitorTypeValue::Monitored),
        "unmonitored" => Some(MonitorTypeValue::Unmonitored),
        "futureepisodes" => Some(MonitorTypeValue::FutureEpisodes),
        "missingandfutureepisodes" => Some(MonitorTypeValue::MissingAndFutureEpisodes),
        "allepisodes" => Some(MonitorTypeValue::AllEpisodes),
        "advanced" => Some(MonitorTypeValue::Advanced),
        "pilot" => Some(MonitorTypeValue::Pilot),
        "allseasonpilots" => Some(MonitorTypeValue::AllSeasonPilots),
        "firstseason" => Some(MonitorTypeValue::FirstSeason),
        "none" => Some(MonitorTypeValue::NoneSelected),
        _ => None,
    }
}

/// Boundary conversion for JSON persisted as text in the application layer:
/// the wire carries real JSON, never a string-encoded document.
// graphql-turbo's JSON scalar is built on serde_json::Value.
pub fn json_string_to_value(raw: String) -> graphql_turbo::Json<serde_json::Value> {
    graphql_turbo::Json(scryer_codec::json::from_str(&raw).unwrap_or(serde_json::Value::Null))
}

pub fn from_script_interpreter_config(
    config: scryer_application::scripts::runner::InterpreterConfig,
) -> ScriptInterpreterSettingsPayload {
    let display =
        |path: Option<std::path::PathBuf>| path.map(|path| path.to_string_lossy().into_owned());
    ScriptInterpreterSettingsPayload {
        python: display(config.python),
        powershell: display(config.powershell),
        batch: display(config.batch),
        go: display(config.go),
    }
}

pub fn from_script_interpreter_report(
    report: scryer_application::scripts::interpreters::ScriptInterpreterReport,
) -> ScriptInterpreterAvailabilityPayload {
    use scryer_application::scripts::interpreters::ScriptInterpreterStatus;
    ScriptInterpreterAvailabilityPayload {
        containerized: report.containerized,
        interpreters: report
            .interpreters
            .into_iter()
            .map(|entry| ScriptInterpreterAvailability {
                language: entry.language.into(),
                command: entry.command,
                pinned: entry.pinned,
                status: match entry.status {
                    ScriptInterpreterStatus::Available => ScriptInterpreterStatusValue::Available,
                    ScriptInterpreterStatus::NotFound => ScriptInterpreterStatusValue::NotFound,
                    ScriptInterpreterStatus::UnsupportedPlatform => {
                        ScriptInterpreterStatusValue::UnsupportedPlatform
                    }
                },
                resolved_path: entry.resolved_path,
            })
            .collect(),
    }
}

pub fn to_rule_import_source(
    source: ExternalRuleImportSource,
) -> scryer_application::rule_import::RuleImportSource {
    use scryer_application::rule_import::RuleImportSource;
    match source {
        ExternalRuleImportSource::Sonarr => RuleImportSource::Sonarr,
        ExternalRuleImportSource::Radarr => RuleImportSource::Radarr,
        ExternalRuleImportSource::Maintainerr => RuleImportSource::Maintainerr,
    }
}

fn from_rule_import_fact(
    fact: scryer_application::rule_import::RuleImportFact,
) -> ExternalRuleImportFactPayload {
    ExternalRuleImportFactPayload {
        code: fact.code,
        message: fact.message,
        details: fact.details.map(graphql_turbo::Json),
    }
}

/// The report of one rule import run, without its connection.
pub fn from_rule_import_status(
    run: scryer_application::JobRunRecord,
    progress: scryer_application::rule_import::RuleImportProgress,
) -> ExternalRuleImportStatusPayload {
    use scryer_application::rule_import::{RuleImportItemState, RuleImportPhase, RuleImportSource};
    let count = |value: usize| i32::try_from(value).unwrap_or(i32::MAX);
    ExternalRuleImportStatusPayload {
        run_id: run.id.into(),
        status: JobRunStatusValue::from_application(run.status),
        active: !run.status.is_terminal(),
        revision: i64::try_from(progress.revision).unwrap_or(i64::MAX),
        updated_at: run.updated_at,
        source: match progress.source {
            RuleImportSource::Sonarr => ExternalRuleImportSource::Sonarr,
            RuleImportSource::Radarr => ExternalRuleImportSource::Radarr,
            RuleImportSource::Maintainerr => ExternalRuleImportSource::Maintainerr,
        },
        base_url: progress.base_url,
        phase: match progress.phase {
            RuleImportPhase::Queued => ExternalRuleImportPhase::Queued,
            RuleImportPhase::Fetching => ExternalRuleImportPhase::Fetching,
            RuleImportPhase::Planning => ExternalRuleImportPhase::Planning,
            RuleImportPhase::Saving => ExternalRuleImportPhase::Saving,
            RuleImportPhase::Finished => ExternalRuleImportPhase::Finished,
        },
        reason: progress.reason,
        message: progress.message,
        counts: ExternalRuleImportCountsPayload {
            total: count(progress.counts.total),
            pending: count(progress.counts.pending),
            saved: count(progress.counts.saved),
            saved_needs_review: count(progress.counts.saved_needs_review),
            saved_failed_translation: count(progress.counts.saved_failed_translation),
            skipped_exists: count(progress.counts.skipped_exists),
            failed: count(progress.counts.failed),
        },
        items: progress
            .items
            .into_iter()
            .map(|item| ExternalRuleImportItemPayload {
                key: item.key,
                source_name: item.source_name,
                saved_name: item.saved_name,
                rule_set_id: item.rule_set_id.map(Into::into),
                state: match item.state {
                    RuleImportItemState::Pending => ExternalRuleImportItemState::Pending,
                    RuleImportItemState::Saved => ExternalRuleImportItemState::Saved,
                    RuleImportItemState::SavedNeedsReview => {
                        ExternalRuleImportItemState::SavedNeedsReview
                    }
                    RuleImportItemState::SavedFailedTranslation => {
                        ExternalRuleImportItemState::SavedFailedTranslation
                    }
                    RuleImportItemState::SkippedExists => {
                        ExternalRuleImportItemState::SkippedExists
                    }
                    RuleImportItemState::Failed => ExternalRuleImportItemState::Failed,
                },
                reason: item.reason,
                message: item.message,
                facts: item.facts.into_iter().map(from_rule_import_fact).collect(),
            })
            .collect(),
        facts: progress
            .facts
            .into_iter()
            .map(from_rule_import_fact)
            .collect(),
    }
}

#[cfg(test)]
mod scoring_history_tests {
    use super::history_scoring;

    #[test]
    fn history_scoring_preserves_recorded_evidence_and_legacy_absence() {
        assert!(history_scoring(None).is_none());
        assert!(history_scoring(Some(r#"{"type":"release_grabbed","data":{}}"#)).is_none());
        let json = serde_json::json!({"type":"release_grabbed","data":{"release_facts":{"scoring":{
            "candidate_score":0,"previous_score":-5,"delta":5,"decision_code":"manual_override",
            "comparisons":[],"entries":[{"code":"synthetic_rule","delta":-3,"kind":"score_contribution","source":"Test rule"}]
        }}}}).to_string();
        let score = history_scoring(Some(&json)).unwrap();
        assert_eq!(score.candidate_score, 0);
        assert_eq!(score.previous_score, Some(-5));
        assert_eq!(score.decision_code, "manual_override");
        assert_eq!(score.entries[0].delta, -3);
        assert_eq!(score.entries[0].source.as_deref(), Some("Test rule"));
        let upgrade = history_scoring(Some(
            r#"{"type":"file_upgraded","data":{"old_score":-7,"new_score":0}}"#,
        ))
        .unwrap();
        assert_eq!(upgrade.candidate_score, 0);
        assert_eq!(upgrade.previous_score, Some(-7));
        assert_eq!(upgrade.decision_code, "upgrade");
    }
}
