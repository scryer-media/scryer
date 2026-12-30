pub(crate) use crate::resolve::*;
use chrono::{DateTime, Utc};
use std::time::Instant;

use graphql_turbo::{Context, ID, MaybeUndefined, Object, Result as GqlResult};

use scryer_interface_media::types::*;

#[derive(Default)]
pub struct SettingsMutations;

pub(crate) const MEDIA_SERVER_LOGIN_REQUIRES_FORM_LOGIN: &str =
    "Enable form login before enabling media-server login.";

/// Why a login payload is being issued. Only a sign-in that establishes the
/// full session records the account's last sign-in time; a restricted token
/// (MFA enrollment, required password change) waits for the step that
/// completes the sign-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SessionIssue {
    /// A sign-in: a first factor, the second factor or enrollment that
    /// finishes one, or the required password change after one.
    SignIn,
    /// A step-up or factor check that re-issues an existing session.
    Reissue,
}

#[Object]
impl SettingsMutations {
    /// Replaces the authenticated actor's UI settings, retaining the current date-time format when the input omits or nulls it.
    async fn set_my_ui_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Complete UI settings to save; omitted or null date_time_format, discovery_grid_hide_owned, discovery_grid_hide_requested, discovery_hide_watched, discovery_show_adult, hidden_facets, language, restore_last_catalog_filters or table_columns keeps its current value."
        )]
        input: SetMyUiSettingsInput,
    ) -> GqlResult<UiSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let current = app.get_my_ui_settings(&actor).await.map_err(to_gql_error)?;
        let settings = app
            .set_my_ui_settings(&actor, ui_settings_update_from_input(input, &current))
            .await
            .map_err(to_gql_error)?;
        Ok(from_ui_settings(settings))
    }

    /// Saves the authenticated actor's catalog view mode and columns for one device class and facet, leaving every other layout unchanged.
    async fn set_my_catalog_view(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Layout to save; a null view mode or column list keeps the saved value.")]
        input: SetMyCatalogViewInput,
    ) -> GqlResult<UiSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .set_my_catalog_view(&actor, catalog_view_update_from_input(input))
            .await
            .map_err(to_gql_error)?;
        Ok(from_ui_settings(settings))
    }

    /// Replaces the authenticated actor's dashboard layout for one breakpoint, leaving the other breakpoints unchanged.
    async fn set_my_dashboard_layout(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Complete layout for one breakpoint; an empty item list saves a layout with no panels."
        )]
        input: SetMyDashboardLayoutInput,
    ) -> GqlResult<UiSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .set_my_dashboard_layout(&actor, dashboard_layout_from_input(input))
            .await
            .map_err(to_gql_error)?;
        Ok(from_ui_settings(settings))
    }

    /// Records that the authenticated actor finished or skipped guided tours, so they are not offered again.
    async fn record_my_ui_tours(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Tours to record; a tour recorded before takes the new outcome.")]
        input: RecordMyUiToursInput,
    ) -> GqlResult<UiSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .record_my_ui_tours(
                &actor,
                input.tour_ids,
                crate::to_app_ui_tour_outcome(input.outcome),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_ui_settings(settings))
    }

    /// Forgets the authenticated actor's saved dashboard layout so the default layout applies again.
    async fn reset_my_dashboard_layout(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Breakpoint to reset; null resets every breakpoint.")] breakpoint: Option<
            UiDashboardBreakpoint,
        >,
    ) -> GqlResult<UiSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .reset_my_dashboard_layout(&actor, breakpoint.map(to_app_ui_dashboard_breakpoint))
            .await
            .map_err(to_gql_error)?;
        Ok(from_ui_settings(settings))
    }

    /// Saves a named filter for the authenticated user.
    async fn create_my_saved_filter(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Filter to save.")] input: CreateSavedFilterInput,
    ) -> GqlResult<SavedFilterPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let filter = app
            .create_my_saved_filter(
                &actor,
                scryer_application::SavedFilterDraft {
                    scope: to_app_saved_filter_scope(input.scope),
                    name: input.name,
                    conditions: input.conditions.0,
                    view: input.view.map(|view| view.0),
                    is_default: input.is_default.unwrap_or(false),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_saved_filter(filter))
    }

    /// Renames one of the authenticated user's saved filters or replaces its conditions or view.
    async fn update_my_saved_filter(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Changes to apply; omitted fields keep their saved values.")]
        input: UpdateSavedFilterInput,
    ) -> GqlResult<SavedFilterPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let view = match input.view {
            MaybeUndefined::Undefined => None,
            MaybeUndefined::Null => Some(None),
            MaybeUndefined::Value(view) => Some(Some(view.0)),
        };
        let filter = app
            .update_my_saved_filter(
                &actor,
                input.id.as_str(),
                scryer_application::SavedFilterUpdate {
                    name: input.name,
                    conditions: input.conditions.map(|conditions| conditions.0),
                    view,
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_saved_filter(filter))
    }

    /// Deletes one of the authenticated user's saved filters.
    async fn delete_my_saved_filter(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Identifier of the saved filter.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.delete_my_saved_filter(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Chooses the saved filter a page opens with, or clears it, and returns every saved filter. The filter may be one saved on any page.
    async fn set_my_default_saved_filter(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Scope and saved filter; a null id clears the default.")]
        input: SetDefaultSavedFilterInput,
    ) -> GqlResult<Vec<SavedFilterPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let scope = to_app_saved_filter_scope(input.scope);
        app.set_my_default_saved_filter(&actor, scope, input.id.as_ref().map(|id| id.as_str()))
            .await
            .map_err(to_gql_error)?;
        let filters = app
            .list_my_saved_filters(&actor, None)
            .await
            .map_err(to_gql_error)?;
        Ok(filters.into_iter().map(from_saved_filter).collect())
    }

    /// Saves subtitle preferences after checking the catalog-settings permission.
    async fn update_subtitle_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Subtitle settings to validate and save; language flags default to false when omitted."
        )]
        input: UpdateSubtitleSettingsInput,
    ) -> GqlResult<SubtitleSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;

        let settings = app
            .update_subtitle_settings(
                &actor,
                AppUpdateSubtitleSettings {
                    enabled: input.enabled,
                    legacy_exclude_positions: input
                        .languages
                        .iter()
                        .enumerate()
                        .filter(|(_, language)| language.is_legacy_exclude())
                        .map(|(position, _)| position)
                        .collect(),
                    languages: input.languages.into_iter().map(Into::into).collect(),
                    auto_download_on_import: input.auto_download_on_import,
                    minimum_score_series: input.minimum_score_series,
                    minimum_score_movie: input.minimum_score_movie,
                    search_interval_hours: input.search_interval_hours,
                    include_ai_translated: input.include_ai_translated,
                    include_machine_translated: input.include_machine_translated,
                    sync_enabled: input.sync_enabled,
                    sync_threshold_series: input.sync_threshold_series,
                    sync_threshold_movie: input.sync_threshold_movie,
                    sync_max_offset_seconds: input.sync_max_offset_seconds,
                    count_embedded_image_subtitles: input.count_embedded_image_subtitles,
                    upgrade_enabled: input.upgrade_enabled,
                    upgrade_window_days: input.upgrade_window_days,
                    clean_downloaded_subtitles: input.clean_downloaded_subtitles,
                    ocr_enabled: input.ocr_enabled,
                    ocr_backlog_time: input.ocr_backlog_time,
                    ocr_backlog_hours: input.ocr_backlog_hours,
                },
            )
            .await
            .map_err(to_gql_error)?;

        Ok(from_subtitle_settings(settings))
    }

    /// Creates a subtitle language profile. Needs the catalog-settings permission.
    async fn create_subtitle_language_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The profile's name, languages and cutoff.")]
        input: SubtitleLanguageProfileInput,
    ) -> GqlResult<SubtitleLanguageProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let profile = app
            .create_subtitle_profile(&actor, input.into())
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleLanguageProfilePayload::from_profile(
            profile,
            Vec::new(),
        ))
    }

    /// Replaces a subtitle language profile's name, languages and cutoff.
    /// Needs the catalog-settings permission. The titles that use it are
    /// worked out again in the background.
    async fn update_subtitle_language_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Profile to change; `default` is the default profile.")] id: ID,
        #[graphql(desc = "The profile's new name, languages and cutoff.")]
        input: SubtitleLanguageProfileInput,
    ) -> GqlResult<SubtitleLanguageProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_subtitle_profile(&actor, id.as_str(), input.into())
            .await
            .map_err(to_gql_error)?;
        let listing = app
            .subtitle_profile_listing(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleLanguageProfilePayload::from_profile(
            listing.profile,
            listing.library_ids,
        ))
    }

    /// Deletes a subtitle language profile. Needs the catalog-settings
    /// permission. A profile a library or title names is refused with
    /// `SUBTITLES_PROFILE_IN_USE` and one that uses it in the error extension
    /// `libraryName` or `titleName`; the default profile with
    /// `SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE`.
    async fn delete_subtitle_language_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Profile to delete.")] id: ID,
    ) -> GqlResult<ID> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.delete_subtitle_profile(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(id)
    }

    /// Names the subtitle language profile a library uses, or the default
    /// when `profileId` is null, and returns the profile it now uses. Needs
    /// the catalog-settings permission.
    async fn set_library_subtitle_language_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library to change.")] library_id: ID,
        #[graphql(desc = "Profile to use; null uses the default profile.")] profile_id: Option<ID>,
    ) -> GqlResult<SubtitleLanguageProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_library_subtitle_profile(
            &actor,
            library_id.as_str(),
            profile_id.as_ref().map(|id| id.as_str()),
        )
        .await
        .map_err(to_gql_error)?;
        let listing = app
            .subtitle_profile_listing(
                &actor,
                profile_id.as_ref().map_or(
                    scryer_application::subtitles::profiles::DEFAULT_SUBTITLE_PROFILE_ID,
                    |id| id.as_str(),
                ),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleLanguageProfilePayload::from_profile(
            listing.profile,
            listing.library_ids,
        ))
    }

    /// Names the subtitle language profile a title uses, or its library's
    /// when `profileId` is null. Needs the manage-subtitles permission on the
    /// title's library.
    async fn set_title_subtitle_language_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title to change.")] title_id: ID,
        #[graphql(desc = "Profile to use; null uses the library's profile.")] profile_id: Option<
            ID,
        >,
    ) -> GqlResult<TitleSubtitleProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let profile = app
            .set_title_subtitle_profile(
                &actor,
                title_id.as_str(),
                profile_id.as_ref().map(|id| id.as_str()),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(TitleSubtitleProfilePayload {
            title_id,
            assigned_profile_id: profile.assigned_profile_id.map(ID::from),
            effective_profile_id: ID::from(profile.effective_profile_id),
            effective_profile_name: profile.effective_profile_name,
        })
    }

    /// Saves acquisition thresholds and polling intervals after checking the catalog-settings permission.
    async fn update_acquisition_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Acquisition settings with hour, second, day, count, and score values validated by the application."
        )]
        input: UpdateAcquisitionSettingsInput,
    ) -> GqlResult<AcquisitionSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;

        // Clients that predate any optional acquisition field keep its stored value.
        let current = app
            .get_acquisition_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        let walk_interval_seconds = input
            .walk_interval_seconds
            .unwrap_or(current.walk_interval_seconds);
        let walk_intensity = input
            .walk_intensity
            .map_or(current.walk_intensity, Into::into);
        let settings = app
            .update_acquisition_settings(
                &actor,
                AppAcquisitionSettings {
                    enabled: input.enabled,
                    poll_interval_seconds: input.poll_interval_seconds,
                    walk_interval_seconds,
                    walk_intensity,
                    long_tail_backfill_max_scopes_per_cycle: input
                        .long_tail_backfill_max_scopes_per_cycle,
                    long_tail_reconverge_days: input.long_tail_reconverge_days,
                    stalled_torrent_recovery_enabled: input
                        .stalled_torrent_recovery_enabled
                        .unwrap_or(current.stalled_torrent_recovery_enabled),
                    stalled_torrent_timeout_hours: input
                        .stalled_torrent_timeout_hours
                        .unwrap_or(current.stalled_torrent_timeout_hours),
                },
            )
            .await
            .map_err(to_gql_error)?;
        // The deprecated movie availability fields are ignored here; they are
        // set on the Movie facet through updateMediaSettings.
        let movie_availability = app
            .get_movie_availability_facet_settings(&actor)
            .await
            .map_err(to_gql_error)?;

        Ok(from_acquisition_settings(settings, movie_availability))
    }

    /// Saves general system settings after checking the system-settings permission.
    async fn update_general_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "General settings including history retention, image-cache size in MB, and plugin CA bundle text."
        )]
        input: UpdateGeneralSettingsInput,
    ) -> GqlResult<GeneralSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;

        let discovery_country = input
            .discovery_country
            .as_deref()
            .map(scryer_application::DiscoveryCountry::parse)
            .transpose()
            .map_err(to_gql_error)?;
        let settings = app
            .update_general_settings(
                &actor,
                AppUpdateGeneralSettings {
                    discovery_country,
                    api_explorer_enabled: input.api_explorer_enabled,
                    experimental_features_enabled: input.experimental_features_enabled,
                    disabled_facets: input.disabled_facets.map(|facets| {
                        facets
                            .into_iter()
                            .map(MediaFacetValue::into_domain)
                            .collect()
                    }),
                    hidden_subsystems: input.hidden_subsystems.map(|subsystems| {
                        subsystems
                            .into_iter()
                            .map(SubsystemValue::into_domain)
                            .collect()
                    }),
                    personalized_discovery_enabled: input.personalized_discovery_enabled,
                    srrdb_filename_recovery_enabled: input.srrdb_filename_recovery_enabled,
                    thediscdb_lookup_enabled: input.thediscdb_lookup_enabled,
                    adult_content_allowed: input.adult_content_allowed,
                    local_network_announce_enabled: input.local_network_announce_enabled,
                    keep_history_forever: input.keep_history_forever,
                    history_retention_days: input.history_retention_days,
                    image_cache_max_size_mb: input.image_cache_max_size_mb,
                    plugin_http_ca_bundle_pem: input.plugin_http_ca_bundle_pem,
                },
            )
            .await
            .map_err(to_gql_error)?;

        Ok(from_general_settings(settings))
    }

    /// Requests title-image cache clearing and returns the request timestamp after authorization.
    async fn clear_title_image_cache(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<ClearTitleImageCachePayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.clear_title_image_cache(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(ClearTitleImageCachePayload {
            requested_at: Utc::now(),
        })
    }

    /// Saves recycle-bin settings after checking the system-settings permission.
    async fn update_recycle_bin_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Recycle-bin settings to save.")] input: UpdateRecycleBinSettingsInput,
    ) -> GqlResult<RecycleBinSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;

        let settings = app
            .update_recycle_bin_settings(
                &actor,
                AppUpdateRecycleBinSettings {
                    enabled: input.enabled,
                    path: match input.path {
                        MaybeUndefined::Undefined => None,
                        MaybeUndefined::Null => Some(None),
                        MaybeUndefined::Value(path) => Some(Some(path)),
                    },
                    retention_days: input.retention_days.map(i64::from),
                    free_space: input.free_space.map(|free_space| {
                        scryer_application::RecycleBinFreeSpaceClearing {
                            enabled: free_space.enabled,
                            unit: match free_space.unit {
                                RecycleBinFreeSpaceUnitValue::Percent => {
                                    scryer_application::RecycleBinFreeSpaceUnit::Percent
                                }
                                RecycleBinFreeSpaceUnitValue::Gigabytes => {
                                    scryer_application::RecycleBinFreeSpaceUnit::Gigabytes
                                }
                            },
                            // A negative value is out of range for either
                            // unit; zero is refused the same way.
                            value: u32::try_from(free_space.value).unwrap_or(0),
                        }
                    }),
                },
            )
            .await
            .map_err(to_gql_error)?;

        Ok(from_recycle_bin_settings(settings))
    }

    /// Saves the verification depth applied to download-client completed-download copies and to location operations (library moves, root changes, consolidations), after checking the system-settings permission.
    async fn update_verification_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Verification depth to save.")] input: UpdateVerificationSettingsInput,
    ) -> GqlResult<VerificationSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;

        let settings = app
            .update_verification_settings(
                &actor,
                AppUpdateVerificationSettings {
                    depth: to_verification_depth(input.depth),
                },
            )
            .await
            .map_err(to_gql_error)?;

        Ok(from_verification_settings(settings))
    }

    /// Saves the automatic official-plugin patch update setting after checking the system-settings permission.
    async fn update_plugin_auto_update_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Whether the scheduled plugin catalog refresh installs official patch updates automatically."
        )]
        input: UpdatePluginAutoUpdateSettingsInput,
    ) -> GqlResult<PluginAutoUpdateSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;

        let settings = app
            .update_plugin_auto_update_settings(
                &actor,
                AppUpdatePluginAutoUpdateSettings {
                    enabled: input.enabled,
                },
            )
            .await
            .map_err(to_gql_error)?;

        Ok(from_plugin_auto_update_settings(settings))
    }

    /// Saves auto-backup scheduling and key changes after checking the system-settings permission.
    async fn update_auto_backup_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Auto-backup settings; key fields change or clear the stored secret according to their flags."
        )]
        input: UpdateAutoBackupSettingsInput,
    ) -> GqlResult<AutoBackupSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;

        let settings = app
            .update_auto_backup_settings(
                &actor,
                AppUpdateAutoBackupSettings {
                    enabled: input.enabled,
                    daily_time_local: input.daily_time_local,
                    set_auto_backup_key: input.set_auto_backup_key,
                    clear_auto_backup_key: input.clear_auto_backup_key,
                },
            )
            .await
            .map_err(to_gql_error)?;

        Ok(from_auto_backup_settings(settings))
    }

    /// Saves the custom backup path after checking the system-settings permission.
    async fn update_backup_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Backup path settings to save.")] input: UpdateBackupSettingsInput,
    ) -> GqlResult<BackupSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;

        let settings = app
            .update_backup_settings(
                &actor,
                AppUpdateBackupSettings {
                    custom_backup_path: input.custom_backup_path,
                },
            )
            .await
            .map_err(to_gql_error)?;

        Ok(from_backup_settings(settings))
    }

    /// Marks the missing auto-backup-key notice as acknowledged and returns refreshed backup status.
    async fn acknowledge_auto_backup_disabled_missing_key_notice(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<AutoBackupSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        let settings = app
            .acknowledge_auto_backup_disabled_missing_key_notice(&actor)
            .await
            .map_err(to_gql_error)?;

        Ok(from_auto_backup_settings(settings))
    }

    /// Saves security and MFA requirements, applies effective login state, and revokes authless OAuth refresh grants when login becomes enabled.
    async fn update_security_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Security settings with password length and MFA requirements validated by the application."
        )]
        input: UpdateSecuritySettingsInput,
    ) -> GqlResult<SecuritySettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageUsers).await?;
        if input.api_keys_restrict_to_system_settings_users.is_some()
            || input.mcp_enabled.is_some()
            || input.local_trust_allowed_hosts.is_some()
            || input.restrict_local_trust_to_trusted_proxies.is_some()
        {
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        }
        let previous_snapshot = auth_runtime.snapshot();
        let jellyfin_mfa_requirement = resolve_mfa_route_requirement(
            input.mfa_require_jellyfin_login,
            input.totp_require_jellyfin_login,
            "Jellyfin",
        )?
        .ok_or_else(|| {
            to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::LoginMfaRequired,
                "an MFA requirement for Jellyfin login is required",
            ))
        })?;
        let emby_mfa_requirement = resolve_mfa_route_requirement(
            input.mfa_require_emby_login,
            input.totp_require_emby_login,
            "Emby",
        )?;

        let settings = app
            .update_security_settings(
                &actor,
                AppUpdateSecuritySettings {
                    form_login_enabled: input.form_login_enabled,
                    password_min_length: input.password_min_length,
                    session_duration_days: input.session_duration_days,
                    skip_login_for_local_ips: input.skip_login_for_local_ips,
                    api_keys_restrict_to_system_settings_users: input
                        .api_keys_restrict_to_system_settings_users,
                    mcp_enabled: input.mcp_enabled,
                    mfa_require_config_step_up: input.mfa_require_config_step_up,
                    mfa_require_password_login: input.mfa_require_password_login,
                    totp_require_jellyfin_login: jellyfin_mfa_requirement,
                    totp_require_emby_login: emby_mfa_requirement,
                    local_trust_allowed_hosts: input.local_trust_allowed_hosts,
                    restrict_local_trust_to_trusted_proxies: input
                        .restrict_local_trust_to_trusted_proxies,
                    request_host: scryer_interface_core::request_host_from_ctx(ctx),
                },
            )
            .await
            .map_err(to_gql_error)?;
        let snapshot = auth_runtime.apply_saved_security_settings(
            settings.form_login_enabled,
            settings.skip_login_for_local_ips,
        );
        if !previous_snapshot.effective_form_login_enabled && snapshot.effective_form_login_enabled
        {
            app.revoke_authless_oauth_refresh_grants("form_login_enabled")
                .await
                .map_err(to_gql_error)?;
        }

        Ok(from_security_settings(settings, &snapshot))
    }

    /// Registers a public OAuth application with exact HTTPS callbacks and mandatory S256 PKCE.
    async fn create_oauth_client_registration(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Display name and exact HTTPS callback allowlist for the application.")]
        input: CreateOAuthClientRegistrationInput,
    ) -> GqlResult<OAuthClientRegistrationPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.create_oauth_client_registration(
            &actor,
            CreateOAuthClientRegistration {
                display_name: input.display_name,
                redirect_uris: input.redirect_uris,
                kind: into_oauth_client_kind(input.kind),
            },
        )
        .await
        .map(from_oauth_client_registration)
        .map_err(to_gql_error)
    }

    /// Replaces custom OAuth application metadata and callback allowlist. Disabling revokes all of its grants.
    async fn update_oauth_client_registration(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Immutable client identifier returned during registration.")]
        client_id: String,
        #[graphql(desc = "Replacement public-client configuration.")]
        input: UpdateOAuthClientRegistrationInput,
    ) -> GqlResult<OAuthClientRegistrationPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.update_oauth_client_registration(
            &actor,
            &client_id,
            UpdateOAuthClientRegistration {
                display_name: input.display_name,
                redirect_uris: input.redirect_uris,
                enabled: input.enabled,
            },
        )
        .await
        .map(from_oauth_client_registration)
        .map_err(to_gql_error)
    }

    /// Deletes a custom OAuth application and revokes every active grant issued to it.
    async fn delete_oauth_client_registration(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Immutable client identifier returned during registration.")]
        client_id: String,
    ) -> GqlResult<DeleteOAuthClientRegistrationPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.delete_oauth_client_registration(&actor, &client_id)
            .await
            .map(|deleted| DeleteOAuthClientRegistrationPayload { client_id, deleted })
            .map_err(to_gql_error)
    }

    /// Creates a media-server connection with defaults for omitted enablement flags and redacted secret fields in the result.
    async fn create_media_server_connection(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Connection details and optional credentials; omitted enabled defaults true while login and linking default false."
        )]
        input: CreateMediaServerConnectionInput,
    ) -> GqlResult<MediaServerConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        ensure_media_server_login_allowed(
            input.login_enabled,
            auth_runtime_from_ctx(ctx)
                .snapshot()
                .effective_form_login_enabled,
        )
        .map_err(to_gql_error)?;
        app.create_media_server_connection(&actor, media_server_draft(input))
            .await
            .map(from_media_server_connection)
            .map_err(to_gql_error)
    }

    /// Patches a media-server connection by ID, leaving omitted fields unchanged and honoring explicit clear flags for secrets.
    async fn update_media_server_connection(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Connection ID and optional patch fields; omitted fields remain unchanged and clear flags remove stored secrets."
        )]
        input: UpdateMediaServerConnectionInput,
    ) -> GqlResult<MediaServerConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        ensure_media_server_login_allowed(
            input.login_enabled,
            auth_runtime_from_ctx(ctx)
                .snapshot()
                .effective_form_login_enabled,
        )
        .map_err(to_gql_error)?;
        app.update_media_server_connection(&actor, media_server_patch(input))
            .await
            .map(from_media_server_connection)
            .map_err(to_gql_error)
    }

    /// Deletes the media-server connection identified by `id` after authorization.
    async fn delete_media_server_connection(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the media-server connection to delete.")] id: ID,
    ) -> GqlResult<DeleteMediaServerConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        let id = id.to_string();
        app.delete_media_server_connection(&actor, &id)
            .await
            .map_err(to_gql_error)?;
        Ok(DeleteMediaServerConnectionPayload { id: ID::from(id) })
    }

    /// Validates the selected media-server connection without changing its saved configuration.
    async fn test_media_server_connection(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Connection ID and optional Plex token used only for this validation request."
        )]
        input: TestMediaServerConnectionInput,
    ) -> GqlResult<ProviderValidationPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        let id = input.id.to_string();
        app.test_media_server_connection(&actor, &id, input.plex_auth_token.as_deref())
            .await
            .map_err(to_gql_error)?;
        Ok(ProviderValidationPayload {
            status: "ok".to_string(),
            message: None,
            retry_after_seconds: None,
        })
    }

    /// Discovers Plex servers for the supplied token without saving a connection.
    async fn discover_plex_media_servers(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Plex authentication token used for discovery and not returned by this field."
        )]
        plex_auth_token: String,
    ) -> GqlResult<Vec<PlexServerDiscoveryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.discover_plex_media_servers(&actor, &plex_auth_token)
            .await
            .map(|servers| {
                servers
                    .into_iter()
                    .map(from_plex_server_discovery)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Discovers Emby Connect servers using credentials without saving a connection.
    async fn discover_emby_connect_servers(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Emby Connect credentials used only for discovery.")]
        input: DiscoverEmbyConnectServersInput,
    ) -> GqlResult<Vec<EmbyConnectServerPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.discover_emby_connect_media_servers(&actor, &input.username_or_email, &input.password)
            .await
            .map(|servers| {
                servers
                    .into_iter()
                    .map(|server| EmbyConnectServerPayload {
                        server_id: server.server_id,
                        name: server.name,
                        user_type: emby_connect_user_type(server.user_type),
                        local_address: server.local_address,
                        remote_address: server.remote_address,
                        local_api_base_url: server.local_api_base_url,
                        remote_api_base_url: server.remote_api_base_url,
                        local_status: emby_connect_address_status(server.local_status),
                        remote_status: emby_connect_address_status(server.remote_status),
                        suggested_base_url: server.suggested_base_url,
                    })
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Validates an Emby Connect configuration without changing saved settings.
    async fn test_emby_connect(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Connection ID and Emby Connect credentials used only for this validation request."
        )]
        input: TestEmbyConnectInput,
    ) -> GqlResult<MediaServerConnectionTestPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.test_emby_connect(
            &actor,
            input.connection_id.as_ref(),
            &input.username_or_email,
            &input.password,
        )
        .await
        .map_err(to_gql_error)?;
        Ok(MediaServerConnectionTestPayload {
            status: "ok".into(),
            message: None,
        })
    }

    /// Creates or updates a delay profile after checking the catalog-settings permission.
    async fn upsert_delay_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Delay profile; delay and age values are expressed in minutes and the ID selects create versus update."
        )]
        input: DelayProfileInput,
    ) -> GqlResult<DelayProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;

        let profile_id = input.id.to_string();
        let library_ids = match input.library_ids {
            Some(library_ids) => library_ids.into_iter().map(|id| id.to_string()).collect(),
            None => app
                .get_delay_profiles(&actor)
                .await
                .map_err(to_gql_error)?
                .into_iter()
                .find(|profile| profile.id.trim() == profile_id.trim())
                .map_or_default(|profile| profile.library_ids),
        };
        let profile = app
            .upsert_delay_profile(
                &actor,
                scryer_application::DelayProfile {
                    id: profile_id,
                    name: input.name,
                    usenet_delay_minutes: input.usenet_delay_minutes as i64,
                    torrent_delay_minutes: input.torrent_delay_minutes as i64,
                    enable_usenet: input.enable_usenet.unwrap_or(true),
                    enable_torrent: input.enable_torrent.unwrap_or(true),
                    preferred_protocol: input.preferred_protocol.into_application(),
                    min_age_minutes: input.min_age_minutes as i64,
                    bypass_score_threshold: input.bypass_score_threshold,
                    bypass_if_highest_quality: input.bypass_if_highest_quality.unwrap_or(false),
                    applies_to_facets: input
                        .applies_to_facets
                        .into_iter()
                        .map(MediaFacetValue::into_domain)
                        .collect(),
                    tags: input.tags,
                    library_ids,
                    priority: input.priority,
                    enabled: input.enabled,
                },
            )
            .await
            .map_err(to_gql_error)?;

        Ok(from_delay_profile(profile))
    }

    /// Deletes the delay profile identified by `id` and returns the accepted ID.
    async fn delete_delay_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the delay profile to delete.")] id: ID,
    ) -> GqlResult<DelayProfileDeletionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let id = id.to_string();
        let id = app
            .delete_delay_profile(&actor, &id)
            .await
            .map_err(to_gql_error)?;
        Ok(DelayProfileDeletionPayload { id: ID::from(id) })
    }

    /// Defines a new title tag after checking the catalog-settings permission.
    ///
    /// Deciding which tags exist is catalog configuration, exactly like a delay
    /// profile. Deciding which titles carry them is title management and is
    /// checked per library by `updateTitleTags` instead.
    async fn create_title_tag_definition(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Label to define and an optional note; the label is normalized before it is stored."
        )]
        input: CreateTitleTagDefinitionInput,
    ) -> GqlResult<TitleTagDefinitionMutationPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let definition = app
            .create_title_tag_definition(&actor, &input.label, input.description)
            .await
            .map_err(to_gql_error)?;
        Ok(TitleTagDefinitionMutationPayload {
            // A tag nothing carries yet rewrote nothing, so the counts are the
            // zero value rather than a separate payload shape.
            definition: from_title_tag_definition(definition, 0, 0),
            counts: from_title_tag_rewrite_counts(Default::default()),
        })
    }

    /// Renames or re-describes a title tag after checking the catalog-settings permission.
    ///
    /// A rename rewrites every title and delay profile carrying the old label.
    /// Rule sources are immutable and are never rewritten, so the returned
    /// counts name how many rules referenced the old label and will stop
    /// matching.
    async fn update_title_tag_definition(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Tag identity plus the replacement label or description; omitted fields keep their current values."
        )]
        input: UpdateTitleTagDefinitionInput,
    ) -> GqlResult<TitleTagDefinitionMutationPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let description = match input.description {
            MaybeUndefined::Undefined => None,
            MaybeUndefined::Null => Some(None),
            MaybeUndefined::Value(value) => Some(Some(value)),
        };
        let updated = app
            .update_title_tag_definition(&actor, input.id.as_str(), input.label, description)
            .await
            .map_err(to_gql_error)?;
        let title_count = updated.counts.titles;
        let series_movie_count = updated.counts.series_movies;
        Ok(TitleTagDefinitionMutationPayload {
            definition: from_title_tag_definition(
                updated.definition,
                title_count,
                series_movie_count,
            ),
            counts: from_title_tag_rewrite_counts(updated.counts),
        })
    }

    /// Deletes a title tag and strips it from every title and delay profile.
    async fn delete_title_tag_definition(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the title tag to delete.")] id: ID,
    ) -> GqlResult<TitleTagDefinitionDeletionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let id = id.to_string();
        let definition = app
            .title_tag_definitions(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .find(|summary| summary.definition.id == id)
            .ok_or_else(|| {
                to_gql_error(AppError::not_found_reason(
                    scryer_interface_core::refusal::InterfaceReason::TagNotFound,
                    format!("title tag {id}"),
                ))
            })?;
        let counts = app
            .delete_title_tag_definition(&actor, &id)
            .await
            .map_err(to_gql_error)?;
        Ok(TitleTagDefinitionDeletionPayload {
            id: ID::from(id),
            label: definition.definition.label,
            counts: from_title_tag_rewrite_counts(counts),
        })
    }

    /// Saves media settings for one content scope, with nullable fields passed through as application update semantics.
    async fn update_media_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Content scope and settings update; absent or null optional fields keep their current values, while supplied empty lists are applied as empty."
        )]
        input: UpdateMediaSettingsInput,
    ) -> GqlResult<MediaSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let scope = input.scope;
        let import_mode = parse_import_mode_input(input.import_mode);
        app.update_media_settings(
            &actor,
            scope.into_media_facet(),
            scryer_application::UpdateMediaSettings {
                required_audio_languages: input.required_audio_languages,
                preferred_audio_languages: input.preferred_audio_languages,
                optional_audio_languages: input.optional_audio_languages,
                optional_audio_languages_keep_searching: input
                    .optional_audio_languages_keep_searching,
                use_season_folders: input.use_season_folders,
                folder_template: input.folder_template,
                season_folder_template: input.season_folder_template,
                specials_folder_template: input.specials_folder_template,
                rename_enabled: input.rename_enabled,
                rename_template: input.rename_template,
                rename_collision_policy: input
                    .rename_collision_policy
                    .map(|policy| policy.as_app_str().to_string()),
                rename_missing_metadata_policy: input
                    .rename_missing_metadata_policy
                    .map(|policy| policy.as_app_str().to_string()),
                filler_policy: input
                    .filler_policy
                    .map(|policy| policy.as_app_str().to_string()),
                recap_policy: input
                    .recap_policy
                    .map(|policy| policy.as_app_str().to_string()),
                monitor_specials: input.monitor_specials,
                inter_season_movies: input.inter_season_movies,
                monitor_filler_movies: input.monitor_filler_movies,
                nfo_write_on_import: input.nfo_write_on_import,
                plexmatch_write_on_import: input.plexmatch_write_on_import,
                import_mode,
                after_file_delete: input.after_file_delete.map(Into::into),
                set_permissions_linux: input.set_permissions_linux,
                file_chmod: input.file_chmod,
                folder_chmod: input.folder_chmod,
                chown_group: input.chown_group,
                movie_availability: scryer_application::MovieAvailabilityOverrides {
                    default_availability: input.default_movie_availability,
                    release_market: input.movie_release_market,
                    delay_days: input.movie_availability_delay_days,
                },
            },
        )
        .await
        .map(|settings| from_media_settings(scope, settings))
        .map_err(to_gql_error)
    }

    /// Saves service TLS paths after checking the system-settings permission.
    async fn update_service_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "TLS certificate and key paths to save.")]
        input: UpdateServiceSettingsInput,
    ) -> GqlResult<ServiceSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.update_service_settings(
            &actor,
            scryer_application::UpdateServiceSettings {
                tls_cert_path: input.tls_cert_path,
                tls_key_path: input.tls_key_path,
                trusted_proxy_ips: input.trusted_proxy_ips,
                reset_trusted_proxy_ips: input.reset_trusted_proxy_ips.unwrap_or(false),
                public_url: input.public_url,
                reset_public_url: input.reset_public_url.unwrap_or(false),
                acknowledge_passkey_impact: input.acknowledge_passkey_impact.unwrap_or(false),
                bind_host: input.bind_host,
                reset_bind_host: input.reset_bind_host.unwrap_or(false),
            },
        )
        .await
        .map(from_service_settings)
        .map_err(to_gql_error)
    }

    /// Saves quality profiles and global or facet selections, using profile IDs to match existing profiles.
    async fn save_quality_profile_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Quality profiles and selections; replace_existing controls replacement while profile IDs match existing records."
        )]
        input: SaveQualityProfileSettingsInput,
    ) -> GqlResult<QualityProfileSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let current = app
            .get_quality_profile_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        let existing_by_id = current
            .profiles
            .iter()
            .map(|profile| (profile.id.as_str(), profile))
            .collect::<std::collections::HashMap<_, _>>();

        let profiles = input
            .profiles
            .into_iter()
            .map(|profile| {
                let existing = existing_by_id.get(profile.id.as_ref()).copied();
                quality_profile_from_input(profile, existing)
            })
            .collect::<GqlResult<Vec<_>>>()?;
        app.save_quality_profile_settings(
            &actor,
            scryer_application::SaveQualityProfileSettings {
                profiles,
                replace_existing: input.replace_existing,
                global_profile_id: input.global_profile_id.map(String::from),
                category_selections: input
                    .category_selections
                    .into_iter()
                    .map(
                        |selection| scryer_application::UpdateQualityProfileSelection {
                            facet: selection.scope.into_media_facet(),
                            inherit_global: selection.inherit_global,
                            profile_id: selection.profile_id.map(String::from),
                        },
                    )
                    .collect(),
                global_scoring_persona: input
                    .global_scoring_persona
                    .map(ScoringPersonaValue::into_application),
                category_persona_selections: input
                    .category_persona_selections
                    .into_iter()
                    .map(
                        |selection| scryer_application::UpdateFacetScoringPersonaSelection {
                            facet: selection.scope.into_media_facet(),
                            inherit_global: selection.inherit_global,
                            persona: selection.persona.map(ScoringPersonaValue::into_application),
                        },
                    )
                    .collect(),
            },
        )
        .await
        .map(from_quality_profile_settings)
        .map_err(to_gql_error)
    }

    /// Replaces download-client routing entries for one content scope after authorization.
    async fn update_download_client_routing(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Content scope and complete routing entry list; an empty list clears entries for that scope."
        )]
        input: UpdateDownloadClientRoutingInput,
    ) -> GqlResult<Vec<DownloadClientRoutingEntryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let scope = input.scope;
        app.update_download_client_routing(
            &actor,
            scope.as_scope_id(),
            input
                .entries
                .into_iter()
                .map(
                    |entry| scryer_application::DownloadClientRoutingSettingsEntry {
                        client_id: entry.client_id.to_string(),
                        enabled: entry.enabled,
                        category: entry.category,
                        recent_queue_priority: entry.recent_queue_priority,
                        older_queue_priority: entry.older_queue_priority,
                        remove_completed: entry.remove_completed,
                        remove_failed: entry.remove_failed,
                        seeding_profile_id: entry.seeding_profile_id.map(|value| value.to_string()),
                    },
                )
                .collect(),
        )
        .await
        .map(|entries| {
            entries
                .into_iter()
                .map(from_download_client_routing_entry)
                .collect()
        })
        .map_err(to_gql_error)
    }

    /// Replaces indexer routing entries for one content scope after authorization.
    async fn update_indexer_routing(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Content scope and complete routing entry list; an empty list clears entries for that scope."
        )]
        input: UpdateIndexerRoutingInput,
    ) -> GqlResult<Vec<IndexerRoutingEntryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let scope = input.scope;
        app.update_indexer_routing(
            &actor,
            scope.as_scope_id(),
            input
                .entries
                .into_iter()
                .map(|entry| scryer_application::IndexerRoutingSettingsEntry {
                    indexer_id: entry.indexer_id.to_string(),
                    enabled: entry.enabled,
                    categories: entry.categories,
                    priority: entry.priority,
                })
                .collect(),
        )
        .await
        .map(|entries| {
            entries
                .into_iter()
                .map(from_indexer_routing_entry)
                .collect()
        })
        .map_err(to_gql_error)
    }

    /// Deletes the quality profile identified by `id` and returns refreshed quality settings.
    async fn delete_quality_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the quality profile to delete.")] id: ID,
    ) -> GqlResult<QualityProfileSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        let id = id.to_string();
        app.delete_quality_profile(&actor, &id)
            .await
            .map(from_quality_profile_settings)
            .map_err(to_gql_error)
    }

    /// Starts passkey registration and returns a short-lived challenge without credential material.
    async fn webauthn_register_start(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<WebauthnChallengePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = account_security_actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        app.webauthn_register_start(&actor, auth_runtime.snapshot().effective_form_login_enabled)
            .await
            .map(from_webauthn_challenge_start)
            .map_err(to_gql_error)
    }

    /// Completes passkey registration using the authorized enrollment challenge.
    async fn webauthn_register_complete(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Challenge ID and WebAuthn response used to complete the pending registration."
        )]
        input: WebauthnRegisterCompleteInput,
    ) -> GqlResult<PasskeySummaryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = interactive_session_actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        app.webauthn_register_complete(
            &actor,
            input.challenge_id.as_ref(),
            &scryer_codec::json::to_string(&input.response_json.0).unwrap_or_default(),
            input.friendly_name,
            auth_runtime.snapshot().effective_form_login_enabled,
        )
        .await
        .map(from_passkey_summary)
        .map_err(to_gql_error)
    }

    /// Starts passkey enrollment for a restricted post-primary MFA-enrollment session.
    async fn webauthn_login_enrollment_start(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<WebauthnChallengePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = mfa_enrollment_actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let form_login_enabled = auth_runtime.snapshot().effective_form_login_enabled;
        app.webauthn_login_enrollment_start(&actor, form_login_enabled)
            .await
            .map(from_webauthn_challenge_start)
            .map_err(to_gql_error)
    }

    /// Completes passkey enrollment for a restricted post-primary MFA-enrollment session and issues a full session.
    async fn webauthn_login_enrollment_complete(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Passkey registration challenge and browser response for login enrollment."
        )]
        input: WebauthnRegisterCompleteInput,
    ) -> GqlResult<LoginPasskeyEnrollmentCompletePayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = mfa_enrollment_actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let form_login_enabled = auth_runtime.snapshot().effective_form_login_enabled;
        let passkey = app
            .webauthn_login_enrollment_complete(
                &actor,
                input.challenge_id.as_ref(),
                &scryer_codec::json::to_string(&input.response_json.0).unwrap_or_default(),
                input.friendly_name,
                form_login_enabled,
            )
            .await
            .map_err(to_gql_error)?;
        let login = login_payload_from_user(
            &app,
            actor,
            Some(app.mfa_freshness_verified_until()),
            None,
            mfa.persist_session,
            Some(&mfa.auth_session_version),
            SessionIssue::SignIn,
        )
        .await?;
        Ok(LoginPasskeyEnrollmentCompletePayload {
            passkey: from_passkey_summary(passkey),
            login,
        })
    }

    /// Starts TOTP enrollment for the authenticated session or MFA-enrollment session.
    async fn totp_enrollment_start(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TotpEnrollmentStartPayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let login_enrollment =
            mfa.session_scope == scryer_application::JwtSessionScope::MfaEnrollment;
        let actor = if login_enrollment {
            mfa_enrollment_actor_from_ctx(ctx)?
        } else {
            totp_enrollment_actor_from_ctx(ctx)?
        };
        let start = if login_enrollment {
            app.start_login_mfa_enrollment(&actor).await
        } else {
            app.totp_enrollment_start(&actor).await
        }
        .map_err(to_gql_error)?;
        Ok(from_totp_enrollment_start(start))
    }

    /// Completes TOTP enrollment with the one-time challenge code and returns status plus recovery codes.
    async fn totp_enrollment_complete(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Enrollment challenge ID and current TOTP code.")]
        input: TotpEnrollmentCompleteInput,
    ) -> GqlResult<TotpEnrollmentCompletePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = totp_management_actor_from_ctx(ctx)?;
        let complete = app
            .totp_enrollment_complete(&actor, input.challenge_id.as_ref(), &input.code)
            .await
            .map_err(to_gql_error)?;
        Ok(from_totp_enrollment_complete(complete))
    }

    /// Completes required login MFA enrollment, returns one-time recovery codes, and issues the authenticated login payload.
    async fn complete_login_mfa_enrollment(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "MFA-enrollment challenge ID and current TOTP code.")]
        input: TotpEnrollmentCompleteInput,
    ) -> GqlResult<LoginMfaEnrollmentCompletePayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = mfa_enrollment_actor_from_ctx(ctx)?;
        let complete = app
            .complete_login_mfa_enrollment(&actor, input.challenge_id.as_ref(), &input.code)
            .await
            .map_err(to_gql_error)?;
        let login = login_payload_from_user(
            &app,
            actor,
            Some(app.mfa_freshness_verified_until()),
            None,
            mfa.persist_session,
            Some(&mfa.auth_session_version),
            SessionIssue::SignIn,
        )
        .await?;
        Ok(LoginMfaEnrollmentCompletePayload {
            status: from_totp_status(complete.status),
            recovery_codes: complete.recovery_codes,
            login,
        })
    }

    /// Verifies TOTP for a configuration step-up and issues a session with the resulting freshness window.
    async fn mfa_verify_step_up(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Current TOTP code used for step-up verification.")]
        input: TotpVerifyInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = actor_from_ctx(ctx)?;
        let mfa_step_up_verified_until = app
            .mfa_verify_step_up(&actor, &input.code)
            .await
            .map_err(to_gql_error)?;
        login_payload_from_user(
            &app,
            actor,
            None,
            Some(mfa_step_up_verified_until),
            mfa.persist_session,
            Some(&mfa.auth_session_version),
            SessionIssue::Reissue,
        )
        .await
    }

    /// Verifies the current local password and returns a fresh account-security session.
    async fn account_security_password_verify(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Current local password used to reauthenticate this interactive session."
        )]
        current_password: String,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = interactive_session_actor_from_ctx(ctx)?;
        app.account_security_password_verify(&actor, &current_password)
            .await
            .map_err(to_gql_error)?;
        login_payload_from_user(
            &app,
            actor,
            None,
            None,
            mfa.persist_session,
            Some(&mfa.auth_session_version),
            SessionIssue::Reissue,
        )
        .await
    }

    /// Starts a passkey assertion that reauthenticates the current interactive session.
    async fn account_security_passkey_start(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<WebauthnChallengePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = interactive_session_actor_from_ctx(ctx)?;
        let form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        app.account_security_passkey_start(&actor, form_login_enabled)
            .await
            .map(from_webauthn_challenge_start)
            .map_err(to_gql_error)
    }

    /// Completes a passkey reauthentication assertion and returns a fresh account-security session.
    async fn account_security_passkey_complete(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Passkey assertion response for the current account-security challenge.")]
        input: WebauthnCompleteInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = interactive_session_actor_from_ctx(ctx)?;
        let form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        app.account_security_passkey_complete(
            &actor,
            input.challenge_id.as_ref(),
            &scryer_codec::json::to_string(&input.response_json.0).unwrap_or_default(),
            form_login_enabled,
        )
        .await
        .map_err(to_gql_error)?;
        login_payload_from_user(
            &app,
            actor,
            None,
            None,
            mfa.persist_session,
            Some(&mfa.auth_session_version),
            SessionIssue::Reissue,
        )
        .await
    }

    /// Disables TOTP after verifying the current TOTP code.
    async fn totp_disable(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Current TOTP code required to disable TOTP.")] input: TotpVerifyInput,
    ) -> GqlResult<TotpStatusPayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = totp_management_actor_from_ctx(ctx)?;
        let expected_auth_session_version = if ctx.data_opt::<AuthlessDefaultSession>().is_some() {
            app.current_actor_auth_session_version(&actor)
                .await
                .map_err(to_gql_error)?
        } else {
            mfa.auth_session_version.clone()
        };
        app.totp_disable(
            &actor,
            &input.code,
            expected_auth_session_version.as_deref(),
        )
        .await
        .map(from_totp_status)
        .map_err(to_gql_error)
    }

    /// Regenerates recovery codes after verifying TOTP; returned codes are one-time secrets.
    async fn totp_regenerate_recovery_codes(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Current TOTP code required to generate a new recovery-code set.")]
        input: TotpVerifyInput,
    ) -> GqlResult<TotpEnrollmentCompletePayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = totp_management_actor_from_ctx(ctx)?;
        let expected_auth_session_version = if ctx.data_opt::<AuthlessDefaultSession>().is_some() {
            app.current_actor_auth_session_version(&actor)
                .await
                .map_err(to_gql_error)?
        } else {
            mfa.auth_session_version.clone()
        };
        let complete = app
            .totp_regenerate_recovery_codes(
                &actor,
                &input.code,
                expected_auth_session_version.as_deref(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_totp_enrollment_complete(complete))
    }

    /// Starts passkey authentication, masking failures when form login is enabled.
    async fn webauthn_authenticate_start(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Optional compatibility hint that is not used to select or reveal an account; passkeys always start discoverable authentication."
        )]
        username: Option<String>,
    ) -> GqlResult<WebauthnChallengePayload> {
        let app = app_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let form_login_enabled = auth_runtime.snapshot().effective_form_login_enabled;
        let started_at = Instant::now();
        let start = match app
            .webauthn_authenticate_start(username.as_deref(), form_login_enabled)
            .await
        {
            Ok(start) => start,
            Err(err) => {
                if !form_login_enabled {
                    return Err(to_login_gql_error("passkey", err));
                }
                return Err(to_login_gql_error_after_timing(
                    "passkey",
                    LoginFailureTimingClass::FastMasked,
                    started_at,
                    err,
                )
                .await);
            }
        };
        Ok(from_webauthn_challenge_start(start))
    }

    /// Completes passkey authentication and issues a login payload without exposing the credential response.
    async fn webauthn_authenticate_complete(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Challenge ID and WebAuthn assertion response from the authentication start request."
        )]
        input: WebauthnCompleteInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let form_login_enabled = auth_runtime.snapshot().effective_form_login_enabled;
        let started_at = Instant::now();
        let (user, auth_session_version) = match app
            .webauthn_authenticate_complete(
                input.challenge_id.as_ref(),
                &scryer_codec::json::to_string(&input.response_json.0).unwrap_or_default(),
                form_login_enabled,
            )
            .await
        {
            Ok(user) => user,
            Err(err) => {
                if !form_login_enabled {
                    return Err(to_login_gql_error("passkey", err));
                }
                return Err(to_login_gql_error_after_timing(
                    "passkey",
                    LoginFailureTimingClass::FastMasked,
                    started_at,
                    err,
                )
                .await);
            }
        };
        let persist_session = persist_session_or_default(
            input.persist_session,
            default_persist_session_from_ctx(ctx),
        );
        login_payload_from_user(
            &app,
            user,
            Some(app.mfa_freshness_verified_until()),
            None,
            persist_session,
            Some(&auth_session_version),
            SessionIssue::SignIn,
        )
        .await
    }

    /// Starts the user-bound passkey assertion required after primary credentials succeed.
    async fn login_verification_passkey_start(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Opaque login verification challenge ID returned after primary authentication."
        )]
        challenge_id: ID,
    ) -> GqlResult<WebauthnChallengePayload> {
        let app = app_from_ctx(ctx)?;
        let form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        app.login_verification_passkey_start(challenge_id.as_ref(), form_login_enabled)
            .await
            .map(from_webauthn_challenge_start)
            .map_err(to_gql_error)
    }

    /// Completes the passkey assertion required after primary credentials succeed.
    async fn login_verification_passkey_complete(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending login verification and browser assertion response.")]
        input: LoginVerificationPasskeyCompleteInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        let (
            user,
            verified_until,
            persist_session,
            auth_session_version,
            _password_change_required,
        ) = app
            .login_verification_passkey_complete(
                input.login_challenge_id.as_ref(),
                input.webauthn_challenge_id.as_ref(),
                &scryer_codec::json::to_string(&input.response_json.0).unwrap_or_default(),
                form_login_enabled,
            )
            .await
            .map_err(to_gql_error)?;
        login_payload_from_user(
            &app,
            user,
            Some(verified_until),
            None,
            persist_session,
            Some(&auth_session_version),
            SessionIssue::SignIn,
        )
        .await
    }

    /// Completes the TOTP or recovery-code fallback required after primary credentials succeed.
    async fn login_verification_totp_complete(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Pending login verification challenge and current authenticator or recovery code."
        )]
        input: LoginVerificationTotpCompleteInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let (
            user,
            verified_until,
            persist_session,
            auth_session_version,
            _password_change_required,
        ) = app
            .complete_login_verification_totp(input.login_challenge_id.as_ref(), &input.code)
            .await
            .map_err(to_gql_error)?;
        login_payload_from_user(
            &app,
            user,
            Some(verified_until),
            None,
            persist_session,
            Some(&auth_session_version),
            SessionIssue::SignIn,
        )
        .await
    }

    /// Deletes the authenticated actor's passkey identified by `id`.
    async fn delete_my_passkey(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the authenticated actor's passkey to delete.")] id: ID,
    ) -> GqlResult<DeleteMyPasskeyPayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = account_security_actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let id_string = id.to_string();
        app.delete_my_passkey(
            &actor,
            &id_string,
            auth_runtime.snapshot().effective_form_login_enabled,
            mfa.auth_session_version.as_deref(),
        )
        .await
        .map_err(to_gql_error)?;
        Ok(DeleteMyPasskeyPayload { id })
    }

    /// Revokes the authenticated actor's OAuth grant identified by `grant_id`.
    async fn revoke_my_oauth_app(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Grant ID of the OAuth app authorization to revoke.")] grant_id: ID,
    ) -> GqlResult<RevokeMyOauthAppPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let grant_id_string = grant_id.to_string();
        let revoked = app
            .revoke_oauth_connected_app(&actor, &grant_id_string)
            .await
            .map_err(to_gql_error)?;
        Ok(RevokeMyOauthAppPayload { grant_id, revoked })
    }

    /// Creates an API key for the interactive actor and returns its secret once.
    async fn create_my_api_key(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Label and expiration policy for the new API key.")]
        input: CreateMyApiKeyInput,
    ) -> GqlResult<CreateMyApiKeyPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = api_key_management_actor_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        app.require_api_key_mfa_step_up(&actor, mfa.step_up_verified_until)
            .await
            .map_err(to_gql_error)?;
        let expiry = match input.expiry.unwrap_or(ApiKeyExpiryPresetValue::Days90) {
            ApiKeyExpiryPresetValue::Days30 => AppApiKeyExpiryPreset::Days30,
            ApiKeyExpiryPresetValue::Days90 => AppApiKeyExpiryPreset::Days90,
            ApiKeyExpiryPresetValue::Days365 => AppApiKeyExpiryPreset::Days365,
            ApiKeyExpiryPresetValue::Never => AppApiKeyExpiryPreset::Never,
        };
        let created = app
            .create_api_key(
                &actor,
                CreateApiKey {
                    label: input.label,
                    expiry,
                    permissions: input
                        .permissions
                        .map(scryer_interface_media::mappers::api_key_permissions_from_input)
                        .unwrap_or_default(),
                    mcp_access: input.mcp_access,
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(CreateMyApiKeyPayload {
            api_key: created.raw_key,
            key: from_api_key(created.api_key, &actor.username),
        })
    }

    /// Changes what one of the interactive actor's API keys may do. Giving a
    /// full access key permissions limits it for good.
    async fn update_my_api_key_access(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The key and what it may do.")] input: UpdateMyApiKeyAccessInput,
    ) -> GqlResult<ApiKeyPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = api_key_management_actor_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        app.require_api_key_mfa_step_up(&actor, mfa.step_up_verified_until)
            .await
            .map_err(to_gql_error)?;
        let updated = app
            .update_api_key_access(
                &actor,
                scryer_application::UpdateApiKeyAccess {
                    id: input.id.to_string(),
                    permissions: input
                        .permissions
                        .map(scryer_interface_media::mappers::api_key_permissions_from_input),
                    mcp_access: input.mcp_access,
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_api_key(updated, &actor.username))
    }

    /// Revokes one user-created API key owned by the interactive actor.
    async fn revoke_my_api_key(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "API-key record ID to revoke.")] id: ID,
    ) -> GqlResult<RevokeMyApiKeyPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = api_key_management_actor_from_ctx(ctx)?;
        let id_string = id.to_string();
        let revoked = app
            .revoke_api_key(&actor, &id_string)
            .await
            .map_err(to_gql_error)?;
        Ok(RevokeMyApiKeyPayload { id, revoked })
    }

    /// Shows the pairing code on the screen of the app that runs this instance. Only that screen may ask. Ask again when the code runs out or the pause ends to get the next one.
    async fn show_device_pairing(&self, ctx: &Context<'_>) -> GqlResult<DevicePairingPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let offer = app.show_device_pairing(&actor).map_err(to_gql_error)?;
        let addresses = match ctx.data_opt::<scryer_interface_core::RequestListAccountLinkOrigins>()
        {
            Some(origins) => other_device_addresses(&origins.approved_origins().await),
            None => Vec::new(),
        };
        Ok(device_pairing_payload(offer, addresses))
    }

    /// Withdraws the pairing code: the pairing screen was left. Only the screen of the app that runs this instance may ask.
    async fn close_device_pairing(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.close_device_pairing(&actor).map_err(to_gql_error)?;
        Ok(true)
    }

    /// Pairs the calling device using the code on the pairing screen and issues its session. Needs no session; attempts are limited per address and per code.
    async fn pair_device(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The code shown on the pairing screen.")] input: PairDeviceInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let paired = app
            .redeem_device_pairing_code(
                &input.code,
                scryer_interface_core::request_user_agent_from_ctx(ctx).as_deref(),
            )
            .await
            .map_err(to_gql_error)?;
        let auth_factor_status = app
            .user_auth_factor_status(&paired.owner.id)
            .await
            .map_err(to_gql_error)?;
        Ok(LoginPayload {
            token: paired.token,
            user: from_user_with_auth_factor_status(paired.owner, auth_factor_status),
            expires_at: paired.expires_at,
            mfa_verified_until: None,
            security_action_verified_until: None,
            mfa_enrollment_required: false,
            password_change_required: false,
            persist_session: true,
        })
    }

    /// Removes a paired device; its session stops working. Only the screen of the app that runs this instance may ask.
    async fn remove_paired_device(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the paired device.")] id: ID,
    ) -> GqlResult<RemovePairedDevicePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let removed = app
            .remove_paired_device(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(RemovePairedDevicePayload { id, removed })
    }

    /// Authenticates local credentials, optionally verifies required TOTP, and issues a session or MFA-enrollment token.
    async fn login(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Username, password, and optional TOTP code for local authentication.")]
        input: LoginInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let principal = LoginAttemptPrincipal::local(&input.username);
        if let Some(principal) = principal.as_ref()
            && let Some(limiter) = login_attempt_limiter_from_ctx(ctx)
        {
            limiter.check(principal)?;
        }
        let verified = match app
            .authenticate_local_credentials(
                &input.username,
                &input.password,
                request_client_ip_from_ctx(ctx),
            )
            .await
        {
            Ok(verified) => {
                if let Some(principal) = principal.as_ref()
                    && let Some(limiter) = login_attempt_limiter_from_ctx(ctx)
                {
                    limiter.clear_success(principal);
                }
                verified
            }
            Err(err) => {
                if classify_login_error(&err) == LoginErrorClassification::MaskedPrimaryFailure
                    && let Some(principal) = principal.as_ref()
                    && let Some(limiter) = login_attempt_limiter_from_ctx(ctx)
                {
                    limiter.record_failure(principal);
                }
                return Err(to_login_gql_error("local", err));
            }
        };
        let auth_session_version = verified.auth_session_version;
        let user = verified.user;
        let effective_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        let password_login_mfa_required = effective_login_enabled
            && app
                .security_settings()
                .await
                .map_err(to_gql_error)?
                .mfa_require_password_login;
        let persist_session = persist_session_or_default(
            input.persist_session,
            default_persist_session_from_ctx(ctx),
        );
        match app
            .login_verification_requirement(
                &user,
                LoginVerificationMethod::LocalPassword,
                password_login_mfa_required,
                persist_session,
                input.totp_code.as_deref(),
                Some(&auth_session_version),
            )
            .await
            .map_err(to_gql_error)?
        {
            LoginVerificationRequirement::Satisfied(satisfied) => {
                login_payload_from_user(
                    &app,
                    user,
                    satisfied.mfa_verified_until,
                    None,
                    persist_session,
                    Some(&satisfied.auth_session_version),
                    SessionIssue::SignIn,
                )
                .await
            }
            LoginVerificationRequirement::EnrollmentRequired {
                auth_session_version,
            } => {
                login_mfa_enrollment_payload_from_user(
                    &app,
                    user.clone(),
                    persist_session,
                    user.password_change_required,
                    &auth_session_version,
                )
                .await
            }
            LoginVerificationRequirement::Challenge(challenge) => {
                Err(login_verification_required_gql_error(
                    &challenge.id,
                    &challenge.expires_at,
                    challenge.allow_passkey,
                    challenge.allow_totp,
                ))
            }
        }
    }

    /// Completes the mandatory authentication decision on a new database.
    async fn complete_initial_authentication(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The operator's authentication choice and setup authorization.")]
        input: CompleteInitialAuthenticationInput,
    ) -> GqlResult<InitialAuthenticationPayload> {
        use scryer_application::initial_auth::refusal;
        let request = ctx.data::<scryer_interface_core::InitialAuthenticationRequest>()?;
        let app = app_from_ctx(ctx)?;
        let runtime = auth_runtime_from_ctx(ctx);
        runtime
            .initial_authentication
            .verify(request.client_ip, input.setup_code.as_deref())
            .map_err(to_gql_error)?;
        let password_mode = input.mode == InitialAuthenticationMode::Password;
        if password_mode != input.password.is_some()
            || (runtime.snapshot().env_override_active
                && runtime.snapshot().effective_form_login_enabled != password_mode)
        {
            return Err(to_gql_error(AppError::validation_refused(
                refusal::InitialAuthRefusal::ModeConflict,
                "the authentication choice conflicts with its password or environment configuration",
            )));
        }
        let (user, bind_outcome) = app
            .complete_initial_authentication_with_network(
                input.password,
                input.acknowledge_no_authentication,
                input
                    .network_access
                    .map(InitialNetworkAccess::to_application),
            )
            .await
            .map_err(to_gql_error)?;
        runtime.apply_saved_security_settings(password_mode, false);
        runtime.invalidate_connections();
        runtime.initial_authentication.consume();
        let login = if password_mode {
            Some(
                login_payload_from_user(
                    &app,
                    user,
                    None,
                    None,
                    default_persist_session_from_ctx(ctx),
                    None,
                    SessionIssue::SignIn,
                )
                .await?,
            )
        } else {
            None
        };
        Ok(InitialAuthenticationPayload {
            completed: true,
            login,
            restart_required_for_bind: bind_outcome.restart_required,
            bind_ignored_because_pinned: bind_outcome.ignored_because_pinned,
        })
    }

    /// Restarts Scryer so a saved listening address takes effect.
    async fn restart_for_network_change(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.restart_for_bind_change(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Replaces an administrator-provided temporary password and issues the full session.
    async fn complete_required_password_change(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "New password selected by the authenticated user.")]
        input: CompleteRequiredPasswordChangeInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let claims = mfa_verification_from_ctx(ctx);
        let actor = password_change_required_actor_from_ctx(ctx)?;
        if let Some(state) = app
            .initial_authentication_state()
            .await
            .map_err(to_gql_error)?
        {
            state
                .validate_runtime_mode(
                    auth_runtime_from_ctx(ctx)
                        .snapshot()
                        .effective_form_login_enabled,
                )
                .map_err(to_gql_error)?;
        }
        let (user, auth_session_version) = app
            .complete_required_password_change(&actor, input.password, &claims.auth_session_version)
            .await
            .map_err(to_gql_error)?;
        auth_runtime_from_ctx(ctx).invalidate_connections();
        let mfa_verified_until = claims
            .verified_until
            .and_then(|timestamp| DateTime::<Utc>::from_timestamp(timestamp, 0));
        let mfa_step_up_verified_until = claims
            .step_up_verified_until
            .and_then(|timestamp| DateTime::<Utc>::from_timestamp(timestamp, 0));
        login_payload_from_user(
            &app,
            user,
            mfa_verified_until,
            mfa_step_up_verified_until,
            claims.persist_session,
            Some(&auth_session_version),
            SessionIssue::SignIn,
        )
        .await
    }

    /// Mark the setup wizard as complete.
    async fn complete_setup(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Accepted source import that must be owned and resolved before setup completes; omitted for manual setup."
        )]
        source_import_run_id: Option<ID>,
    ) -> GqlResult<CompleteSetupPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        let completed = app
            .complete_setup_for_source_import(
                &actor,
                source_import_run_id.as_ref().map(|id| id.as_str()),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(CompleteSetupPayload { completed })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    fn pack_threshold_input(criteria: serde_json::Value) -> QualityProfileInput {
        use graphql_turbo::InputType;
        let mut input = serde_json::json!({
            "id": "pack-policy", "name": "Pack policy",
            "criteria": {
                "qualityTiers": ["1080P"], "archivalQuality": "1080P",
                "allowUnknownQuality": false,
                "sourceAllowlist": [], "sourceBlocklist": [],
                "videoCodecAllowlist": [], "videoCodecBlocklist": [],
                "audioCodecAllowlist": [], "audioCodecBlocklist": [],
                "dolbyVisionAllowed": true, "detectedHdrAllowed": true,
                "preferRemux": false, "allowBdDisk": true,
                "allowUpgrades": true, "scoringOverrides": {}
            }
        });
        for (key, value) in criteria.as_object().expect("criteria object") {
            input["criteria"][key] = value.clone();
        }
        QualityProfileInput::parse(Some(graphql_turbo::Value::from_json(input).unwrap()))
            .unwrap_or_else(|_| panic!("invalid profile input"))
    }

    #[test]
    fn pack_thresholds_default_unset_and_omission_preserves_them() {
        let fresh =
            quality_profile_from_input(pack_threshold_input(serde_json::json!({})), None).unwrap();
        assert_eq!(fresh.criteria.min_missing_episodes_for_pack, None);
        assert_eq!(fresh.criteria.min_missing_percent_for_series_pack, None);

        let set = quality_profile_from_input(
            pack_threshold_input(serde_json::json!({
                "minMissingEpisodesForPack": 1,
                "minMissingPercentForSeriesPack": 55,
            })),
            None,
        )
        .unwrap();
        assert_eq!(set.criteria.min_missing_episodes_for_pack, Some(1));
        assert_eq!(set.criteria.min_missing_percent_for_series_pack, Some(55));

        let kept =
            quality_profile_from_input(pack_threshold_input(serde_json::json!({})), Some(&set))
                .unwrap();
        assert_eq!(kept.criteria.min_missing_episodes_for_pack, Some(1));
        assert_eq!(kept.criteria.min_missing_percent_for_series_pack, Some(55));

        // Sending the defaults stores the profile as using them.
        let reset = quality_profile_from_input(
            pack_threshold_input(serde_json::json!({
                "minMissingEpisodesForPack": 2,
                "minMissingPercentForSeriesPack": 30,
            })),
            Some(&set),
        )
        .unwrap();
        assert_eq!(reset.criteria.min_missing_episodes_for_pack, None);
        assert_eq!(reset.criteria.min_missing_percent_for_series_pack, None);
    }

    #[test]
    fn out_of_range_pack_thresholds_are_refused_with_their_reasons() {
        let reason = |criteria: serde_json::Value| {
            let error = quality_profile_from_input(pack_threshold_input(criteria), None)
                .expect_err("refused");
            error.extensions().get("reason").cloned()
        };
        for count in [0, -1] {
            assert_eq!(
                reason(serde_json::json!({ "minMissingEpisodesForPack": count })),
                Some(graphql_turbo::Value::from(
                    scryer_interface_core::refusal::InterfaceReason::QualityProfilePackMinMissingEpisodesInvalid.code()
                )),
                "count {count}"
            );
        }
        for percent in [-1, 101] {
            assert_eq!(
                reason(serde_json::json!({ "minMissingPercentForSeriesPack": percent })),
                Some(graphql_turbo::Value::from(
                    scryer_interface_core::refusal::InterfaceReason::QualityProfileSeriesPackMinMissingPercentInvalid.code()
                )),
                "percent {percent}"
            );
        }
        for percent in [0, 100] {
            assert!(
                quality_profile_from_input(
                    pack_threshold_input(serde_json::json!({
                        "minMissingPercentForSeriesPack": percent
                    })),
                    None,
                )
                .is_ok(),
                "percent {percent}"
            );
        }
    }

    #[test]
    fn omitted_revision_policy_preserves_existing_profile() {
        use graphql_turbo::InputType;

        let mut input = serde_json::json!({
            "id": "revision-policy", "name": "Revision policy",
            "criteria": {
                "qualityTiers": ["1080P"], "archivalQuality": "1080P",
                "allowUnknownQuality": false,
                "sourceAllowlist": [], "sourceBlocklist": [],
                "videoCodecAllowlist": [], "videoCodecBlocklist": [],
                "audioCodecAllowlist": [], "audioCodecBlocklist": [],
                "dolbyVisionAllowed": true, "detectedHdrAllowed": true,
                "preferRemux": false, "allowBdDisk": true,
                "allowUpgrades": true, "scoringOverrides": {}
            }
        });
        let parse = |value| {
            QualityProfileInput::parse(Some(graphql_turbo::Value::from_json(value).unwrap()))
                .unwrap_or_else(|_| panic!("invalid profile input"))
        };
        let mut existing = quality_profile_from_input(parse(input.clone()), None).unwrap();
        assert!(!existing.criteria.ignore_proper_repack);
        existing.criteria.ignore_proper_repack = true;
        let preserved = quality_profile_from_input(parse(input.clone()), Some(&existing)).unwrap();
        assert!(preserved.criteria.ignore_proper_repack);
        for explicit in [false, true] {
            input["criteria"]["ignoreProperRepack"] = explicit.into();
            let updated =
                quality_profile_from_input(parse(input.clone()), Some(&existing)).unwrap();
            assert_eq!(updated.criteria.ignore_proper_repack, explicit);
        }
    }

    #[test]
    fn a_sent_decision_order_settles_the_revision_switch_and_an_omitted_one_is_kept() {
        use graphql_turbo::InputType;
        use scryer_application::{DecisionGate, DecisionPipeline};

        let mut input = serde_json::json!({
            "id": "decision-order", "name": "Decision order",
            "criteria": {
                "qualityTiers": ["1080P"], "archivalQuality": "1080P",
                "allowUnknownQuality": false,
                "sourceAllowlist": [], "sourceBlocklist": [],
                "videoCodecAllowlist": [], "videoCodecBlocklist": [],
                "audioCodecAllowlist": [], "audioCodecBlocklist": [],
                "dolbyVisionAllowed": true, "detectedHdrAllowed": true,
                "preferRemux": false, "allowBdDisk": true,
                "allowUpgrades": true, "scoringOverrides": {}
            }
        });
        let parse = |value| {
            QualityProfileInput::parse(Some(graphql_turbo::Value::from_json(value).unwrap()))
                .unwrap_or_else(|_| panic!("invalid profile input"))
        };

        let fresh = quality_profile_from_input(parse(input.clone()), None).unwrap();
        assert!(fresh.criteria.decision_pipeline.is_default());

        input["criteria"]["decisionPipeline"] =
            serde_json::json!(["PREFERRED_LANGUAGE", "QUALITY_TIER", "OPTIONAL_LANGUAGES"]);
        input["criteria"]["ignoreProperRepack"] = false.into();
        let language_ahead = quality_profile_from_input(parse(input.clone()), None).unwrap();
        assert_eq!(
            language_ahead.criteria.decision_pipeline.gates(),
            [
                DecisionGate::PreferredLanguage,
                DecisionGate::QualityTier,
                DecisionGate::OptionalLanguages
            ],
            "the sent order wins over the switch"
        );
        assert!(language_ahead.criteria.ignore_proper_repack);

        input["criteria"]["decisionPipeline"] = serde_json::json!([]);
        let score_only = quality_profile_from_input(parse(input.clone()), None).unwrap();
        assert_eq!(
            score_only.criteria.decision_pipeline,
            DecisionPipeline::score_only()
        );
        assert!(score_only.criteria.ignore_proper_repack);

        // Omitted: the stored order is kept, and the switch alone moves the
        // revision step in or out of it.
        input["criteria"]
            .as_object_mut()
            .unwrap()
            .remove("decisionPipeline");
        input["criteria"]["ignoreProperRepack"] = false.into();
        let restored =
            quality_profile_from_input(parse(input.clone()), Some(&language_ahead)).unwrap();
        assert!(
            restored
                .criteria
                .decision_pipeline
                .contains(DecisionGate::Revision)
        );
        assert!(!restored.criteria.ignore_proper_repack);
        input["criteria"]
            .as_object_mut()
            .unwrap()
            .remove("ignoreProperRepack");
        let kept = quality_profile_from_input(parse(input.clone()), Some(&restored)).unwrap();
        assert_eq!(
            kept.criteria.decision_pipeline,
            restored.criteria.decision_pipeline
        );

        input["criteria"]["decisionPipeline"] =
            serde_json::json!(["QUALITY_TIER", "REVISION", "QUALITY_TIER"]);
        let error = quality_profile_from_input(parse(input), None).unwrap_err();
        let reason = error.extensions().get("reason").cloned();
        assert_eq!(
            reason,
            Some(graphql_turbo::Value::from(
                scryer_interface_core::refusal::InterfaceReason::QualityProfileDecisionPipelineDuplicateGate.code()
            ))
        );
    }

    #[test]
    fn media_server_login_requires_effective_form_login() {
        let error = ensure_media_server_login_allowed(Some(true), false).unwrap_err();

        assert_matches!(
            error,
            AppError::ValidationRefused { message, .. } if message == MEDIA_SERVER_LOGIN_REQUIRES_FORM_LOGIN
        );
    }

    #[test]
    fn media_server_login_guard_allows_disabling_while_form_login_disabled() {
        assert!(ensure_media_server_login_allowed(Some(false), false).is_ok());
        assert!(ensure_media_server_login_allowed(None, false).is_ok());
        assert!(ensure_media_server_login_allowed(Some(true), true).is_ok());
    }
}
