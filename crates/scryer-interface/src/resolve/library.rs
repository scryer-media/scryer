use crate::context::to_gql_error;
use crate::mutation::library::*;
use crate::types::*;
use graphql_turbo::Result as GqlResult;
use scryer_application::AppError;

pub(crate) fn claim_rename_idempotency_key(
    scope: &str,
    key: Option<String>,
) -> GqlResult<Option<String>> {
    let Some(raw_key) = key else {
        return Ok(None);
    };

    let normalized = raw_key.trim();
    if normalized.is_empty() {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::IdempotencyKeyRequired,
            "idempotencyKey cannot be empty",
        )));
    }

    let composite = format!("{scope}:{normalized}");
    let store = &*RENAME_IDEMPOTENCY_KEYS;
    let mut guard = store.lock().map_err(|_| {
        to_gql_error(AppError::Repository(
            "failed to lock rename idempotency key store".to_string(),
        ))
    })?;
    if !guard.insert(composite.clone()) {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::IdempotencyKeyDuplicate,
            "duplicate idempotencyKey",
        )));
    }

    Ok(Some(composite))
}

pub(crate) fn library_settings_draft(
    input: LibrarySettingsInput,
) -> GqlResult<scryer_application::LibrarySettingsOverrideDraft> {
    let import_mode = input.import_mode.map(scryer_domain::ImportMode::from);

    Ok(scryer_application::LibrarySettingsOverrideDraft {
        search_languages: input.search_languages,
        required_audio_languages: input.required_audio_languages,
        preferred_audio_languages: input.preferred_audio_languages,
        optional_audio_languages: input.optional_audio_languages,
        optional_audio_languages_keep_searching: input.optional_audio_languages_keep_searching,
        metadata_language: input.metadata_language,
        use_season_folders: input.use_season_folders,
        default_monitor_type: input.default_monitor_type,
        default_title_tags: input.default_title_tags,
        quality_profile_id: input.quality_profile_id.map(String::from),
        request_quality_profile_ids: input
            .request_quality_profile_ids
            .map(|ids| ids.into_iter().map(String::from).collect()),
        scoring_persona: input
            .scoring_persona
            .map(ScoringPersonaValue::into_application),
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
        indexer_routing: maybe_undefined_to_patch(input.indexer_routing).map(|entries| {
            entries.map(|entries| {
                entries
                    .into_iter()
                    .map(|entry| scryer_application::IndexerRoutingSettingsEntry {
                        indexer_id: entry.indexer_id.to_string(),
                        enabled: entry.enabled,
                        categories: entry.categories,
                        priority: entry.priority,
                    })
                    .collect()
            })
        }),
        download_client_routing: maybe_undefined_to_patch(input.download_client_routing).map(
            |entries| {
                entries.map(|entries| {
                    entries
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
                                seeding_profile_id: entry
                                    .seeding_profile_id
                                    .map(|value| value.to_string()),
                            },
                        )
                        .collect()
                })
            },
        ),
        movie_availability: scryer_application::MovieAvailabilityOverrides {
            default_availability: input.default_movie_availability,
            release_market: input.movie_release_market,
            delay_days: input.movie_availability_delay_days,
        },
    })
}
