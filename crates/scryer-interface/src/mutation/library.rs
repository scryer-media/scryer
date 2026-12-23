use async_graphql::{Context, ID, MaybeUndefined, Object, Result as GqlResult};
use scryer_application::{AppError, DeleteExecutionConfirmation};
use scryer_domain::AppPermission;
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

use crate::context::{actor_from_ctx, app_from_ctx, require_config_app_permission, to_gql_error};
use crate::mappers::{
    from_cancel_library_scan_result, from_delete_episode_files_job_accepted,
    from_ignore_pending_import_result, from_job_run, from_library, from_library_scan_session,
    from_library_scan_summary, from_media_rename_apply, from_reassign_episode_file_result,
    from_resolve_pending_import_result,
};
use crate::types::*;
use crate::utils::map_add_input;

static RENAME_IDEMPOTENCY_KEYS: LazyLock<Mutex<HashSet<String>>> =
    LazyLock::new(|| Mutex::new(HashSet::new()));

fn claim_rename_idempotency_key(scope: &str, key: Option<String>) -> GqlResult<Option<String>> {
    let Some(raw_key) = key else {
        return Ok(None);
    };

    let normalized = raw_key.trim();
    if normalized.is_empty() {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::INTERFACE_IDEMPOTENCY_KEY_REQUIRED,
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
            scryer_interface_core::refusal::INTERFACE_IDEMPOTENCY_KEY_DUPLICATE,
            "duplicate idempotencyKey",
        )));
    }

    Ok(Some(composite))
}

/// `None` when the field was left out, `Some(None)` for an explicit null.
fn maybe_undefined_to_patch<T>(value: MaybeUndefined<T>) -> Option<Option<T>> {
    match value {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(value) => Some(Some(value)),
    }
}

fn library_settings_draft(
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

#[derive(Default)]
pub(crate) struct LibraryMutations;

#[Object]
impl LibraryMutations {
    /// Create a media library with roots and optional acquisition or import settings.
    async fn create_library(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library facet, name, root paths, and optional settings.")]
        input: CreateLibraryInput,
    ) -> GqlResult<LibraryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, AppPermission::ManageCatalogSettings).await?;
        let roots = input
            .roots
            .into_iter()
            .map(|root| scryer_application::LibraryRootDraft {
                id: None,
                path: root.path,
                is_default: root.is_default,
            })
            .collect();
        let library = app
            .create_library(
                &actor,
                input.facet.into_domain(),
                input.name,
                roots,
                input.settings.map(library_settings_draft).transpose()?,
            )
            .await
            .map_err(to_gql_error)?;
        let root_title_counts = app
            .library_root_title_counts()
            .await
            .map_err(to_gql_error)?;
        Ok(from_library(library, &root_title_counts))
    }

    /// Patch a library while preserving omitted fields.
    async fn update_library(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library identity and optional replacement name, roots, or settings.")]
        input: UpdateLibraryInput,
    ) -> GqlResult<LibraryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let roots = input.roots.map(|roots| {
            roots
                .into_iter()
                .map(|root| scryer_application::LibraryRootDraft {
                    id: root.id.map(|id| id.to_string()),
                    path: root.path,
                    is_default: root.is_default,
                })
                .collect()
        });
        let removed_root_ids = input
            .removed_root_ids
            .map(|ids| ids.into_iter().map(|id| id.to_string()).collect());
        let updated = app
            .update_library_with_outcome(
                &actor,
                input.library_id.as_ref(),
                input.name,
                roots,
                removed_root_ids,
                input.settings.map(library_settings_draft).transpose()?,
            )
            .await
            .map_err(to_gql_error)?;
        let root_title_counts = app
            .library_root_title_counts()
            .await
            .map_err(to_gql_error)?;
        let mut payload = from_library(updated.library, &root_title_counts);
        payload.removed_title_count =
            i32::try_from(updated.removed_title_count).unwrap_or(i32::MAX);
        Ok(payload)
    }

    /// Turn the background full-hash job on or off for one library. Off, the
    /// job never reads the library's files, and a file's full hash is read
    /// only when something needs it.
    async fn set_library_full_hash_backfill(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Library identity and whether the background full-hash job reads its files."
        )]
        input: SetLibraryFullHashBackfillInput,
    ) -> GqlResult<LibraryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let library = app
            .set_library_full_hash_backfill(&actor, input.library_id.as_ref(), input.enabled)
            .await
            .map_err(to_gql_error)?;
        let root_title_counts = app
            .library_root_title_counts()
            .await
            .map_err(to_gql_error)?;
        Ok(from_library(library, &root_title_counts))
    }

    /// Accept a background job that deletes the library identified by the
    /// supplied ID and removes its titles from the catalog. Files on disk are
    /// left alone.
    async fn delete_library(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library identity to delete.")] id: ID,
    ) -> GqlResult<DeleteLibraryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let id = id.to_string();
        let accepted = app
            .start_delete_library_job(&actor, &id)
            .await
            .map_err(to_gql_error)?;
        Ok(DeleteLibraryPayload {
            id: ID::from(id),
            job_run: from_job_run(accepted.job_run),
        })
    }

    /// Start a library scan and return the accepted scan session snapshot.
    async fn scan_library(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Library identity and optional completed import-warmup session for scan hints."
        )]
        input: ScanLibraryInput,
    ) -> GqlResult<LibraryScanProgressPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let library_id = input.library_id.to_string();
        let scan_hints = match input
            .import_warmup_session_id
            .as_ref()
            .map(|session_id| session_id.as_str())
        {
            Some(session_id) if !session_id.trim().is_empty() => {
                app.external_import_monitor_warmup_scan_hints(&actor, session_id)
                    .await
            }
            _ => None,
        };
        let session = app
            .trigger_library_scan_by_id_with_hints(&actor, &library_id, scan_hints)
            .await
            .map_err(to_gql_error)?;
        Ok(from_library_scan_session(session))
    }

    /// Scan the library paths associated with one title and return the summary.
    async fn scan_title_library(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title identity whose library paths should be scanned.")] title_id: ID,
    ) -> GqlResult<LibraryScanSummaryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_id = title_id.to_string();
        let summary = app
            .scan_title_library(&actor, &title_id)
            .await
            .map_err(to_gql_error)?;
        Ok(from_library_scan_summary(summary))
    }

    /// Request cancellation of a library scan and return the cancellation result.
    async fn cancel_library_scan(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Library scan session identity to cancel.")] session_id: ID,
    ) -> GqlResult<CancelLibraryScanPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let session_id = session_id.to_string();
        let result = app
            .cancel_library_scan(&actor, &session_id)
            .await
            .map_err(to_gql_error)?;
        Ok(from_cancel_library_scan_result(result))
    }

    /// Resolve a pending import by creating or selecting its title metadata.
    async fn resolve_pending_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending-import identity and title metadata used to resolve it.")]
        input: ResolvePendingImportInput,
    ) -> GqlResult<ResolvePendingImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pending_import_id = input.pending_import_id.to_string();
        let attach_to_existing_title = input.attach_to_existing_title;
        let mut title_input = input.title;
        title_input.library_id = None;
        title_input.monitored = false;
        title_input.tags.clear();
        title_input.options = None;
        title_input.source_hint = None;
        title_input.source_kind = None;
        title_input.source_title = None;
        title_input.min_availability = None;
        let request = map_add_input(title_input, None)?;
        let result = app
            .resolve_pending_import(
                &actor,
                &pending_import_id,
                request,
                attach_to_existing_title,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_resolve_pending_import_result(&app, result))
    }

    /// Bind a pending import to an existing collection and optional episodes.
    async fn bind_pending_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Pending-import identity, optional collection identity, and episode identities to bind."
        )]
        input: BindPendingImportInput,
    ) -> GqlResult<ResolvePendingImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pending_import_id = input.pending_import_id.to_string();
        let collection_id = input.collection_id.map(String::from);
        let episode_ids = input
            .episode_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let result = app
            .bind_title_bound_pending_import(
                &actor,
                &pending_import_id,
                collection_id.as_deref(),
                &episode_ids,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_resolve_pending_import_result(&app, result))
    }

    /// Choose the Library numbering of a title whose first scan held its files
    /// because they could follow either its official or its community
    /// numbering (pending reason `library_layout_choice_required`). The
    /// numbering is saved and the title's folder scanned, which links the
    /// files under it; nothing on disk moves. Any other pending import is
    /// refused with `LIBRARY_NUMBERING_CHOICE_NOT_PENDING`, and a choice that
    /// would change the numbering of a title that has files by now with
    /// `LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME`.
    async fn choose_pending_import_library_numbering(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending-import identity and the Library numbering its files follow.")]
        input: ChoosePendingImportLibraryNumberingInput,
    ) -> GqlResult<ResolvePendingImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pending_import_id = input.pending_import_id.to_string();
        let numbering = scryer_domain::LibraryNumbering::from_str_or_default(
            input.library_numbering.as_app_str(),
        );
        let result = app
            .choose_pending_import_library_numbering(&actor, &pending_import_id, numbering)
            .await
            .map_err(to_gql_error)?;
        Ok(from_resolve_pending_import_result(&app, result))
    }

    /// Mark a pending import ignored without importing its files.
    async fn ignore_pending_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending-import identity to ignore.")] pending_import_id: ID,
    ) -> GqlResult<IgnorePendingImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pending_import_id = pending_import_id.to_string();
        let result = app
            .ignore_pending_import(&actor, &pending_import_id)
            .await
            .map_err(to_gql_error)?;
        Ok(from_ignore_pending_import_result(result))
    }

    /// Mark several pending imports ignored without importing their files.
    /// Each id is answered on its own: ignored, or failed with the error
    /// `ignorePendingImport` would have returned for it. A repeated id counts
    /// once. At most 1000 distinct ids per request: a larger request is
    /// refused whole with reason `LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE`
    /// and the `maxPendingImportIds` and `requestedPendingImportIds`
    /// extensions, and no pending import changes.
    async fn ignore_pending_imports(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending-import identities to ignore.")] pending_import_ids: Vec<ID>,
    ) -> GqlResult<IgnorePendingImportsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pending_import_ids = pending_import_ids
            .into_iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();
        let result = app
            .ignore_pending_imports(&actor, &pending_import_ids)
            .await
            .map_err(to_gql_error)?;
        Ok(IgnorePendingImportsPayload {
            ignored: result
                .ignored
                .into_iter()
                .map(from_ignore_pending_import_result)
                .collect(),
            failed: result
                .failed
                .into_iter()
                .map(|(id, error)| {
                    let error = to_gql_error(error);
                    let extension = |name: &str| {
                        error
                            .extensions
                            .as_ref()
                            .and_then(|extensions| extensions.get(name))
                            .and_then(|value| match value {
                                async_graphql::Value::String(value) => Some(value.clone()),
                                _ => None,
                            })
                    };
                    IgnorePendingImportFailurePayload {
                        id: ID::from(id),
                        code: extension("code"),
                        reason: extension("reason"),
                        message: error.message.clone(),
                    }
                })
                .collect(),
        })
    }

    /// Apply a title rename plan after validating its preview fingerprint and optional idempotency key.
    #[graphql(deprecation = "use renameTitles, which runs the work as a job")]
    async fn apply_media_rename(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Facet, title identity, preview fingerprint, and optional idempotency key."
        )]
        input: MediaRenameApplyInput,
    ) -> GqlResult<MediaRenameApplyPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let MediaRenameApplyInput {
            facet,
            title_id,
            fingerprint,
            idempotency_key,
        } = input;
        let title_id = title_id.to_string();
        let facet = facet.into_domain();
        let facet_name = facet.as_str();
        let idempotency_key = claim_rename_idempotency_key("apply_media_rename", idempotency_key)?;

        let result = app
            .apply_rename_for_title(&actor, &title_id, facet, &fingerprint)
            .await
            .map_err(to_gql_error)?;
        let _ = app
            .record_rename_apply_audit(
                &actor,
                "rename_apply_title",
                facet_name,
                Some(&title_id),
                idempotency_key.as_deref(),
                &result,
            )
            .await;

        Ok(from_media_rename_apply(result))
    }

    /// Change a title's Library numbering and rename its files to it.
    ///
    /// The plan from `libraryNumberingSwitchPreview` is rebuilt and must match
    /// `fingerprint` (`LIBRARY_RENAME_STALE_PLAN`); a plan with a file it cannot
    /// move is refused with `LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED`. Both leave
    /// the numbering unchanged. Otherwise the numbering is saved first and the
    /// rename applied after it, so an error from the rename itself leaves the
    /// new numbering saved. When the new numbering's episode layout cannot be
    /// written, the previous numbering is put back, no file moves, and the call
    /// is refused with `LIBRARY_LAYOUT_NOT_WRITTEN`. When putting it back fails
    /// too, the new numbering stays saved without its layout, no file moves, and
    /// the call is refused with `LIBRARY_NUMBERING_RESTORE_FAILED`. A title
    /// without files is saved with no rename.
    async fn switch_library_numbering(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title, the Library numbering to save, and the preview fingerprint.")]
        input: SwitchLibraryNumberingInput,
    ) -> GqlResult<SwitchLibraryNumberingPayload> {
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
        let title_id = input.title_id.to_string();
        let facet_name = facet.as_str();
        let result = app
            .apply_library_numbering_switch(&actor, &title_id, facet, numbering, &input.fingerprint)
            .await
            .map_err(to_gql_error)?;
        if let Some(rename) = result.rename.as_ref() {
            let _ = app
                .record_rename_apply_audit(
                    &actor,
                    "rename_apply_title",
                    facet_name,
                    Some(&title_id),
                    None,
                    rename,
                )
                .await;
        }
        Ok(SwitchLibraryNumberingPayload {
            title: crate::mappers::from_title(&app, result.title),
            rename: result.rename.map(from_media_rename_apply),
        })
    }

    /// List catalogued episodes eligible for explicit mapping to this registered disc image.
    async fn media_file_disc_episode_targets(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Registered physical media file ID.")] file_id: ID,
    ) -> GqlResult<Vec<crate::types::MediaDiscEpisodeTargetPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let episodes = app
            .media_file_disc_episode_targets(&actor, file_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(episodes
            .into_iter()
            .map(|episode| {
                let label = episode.episode_label.unwrap_or_else(|| {
                    format!(
                        "S{}E{}",
                        episode.season_number.unwrap_or_default(),
                        episode.episode_number.unwrap_or_default()
                    )
                });
                crate::types::MediaDiscEpisodeTargetPayload {
                    episode_id: ID::from(episode.id),
                    label: episode
                        .title
                        .map_or_else(|| label.clone(), |name| format!("{label} · {name}")),
                    duration_seconds: episode.duration_seconds.map(Into::into),
                }
            })
            .collect())
    }

    /// Save explicit disc-title-to-episode associations on the existing physical image.
    async fn map_media_file_disc_episodes(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Registered physical media file ID.")] file_id: ID,
        #[graphql(desc = "Complete replacement set of authored-title-to-episode associations.")]
        mappings: Vec<crate::types::MediaDiscEpisodeMappingInput>,
    ) -> GqlResult<TitleMediaFilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let file = app
            .map_media_file_disc_episodes(
                &actor,
                file_id.as_str(),
                mappings.into_iter().map(Into::into).collect(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_title_media_file(file))
    }

    /// Opt-in bounded header diagnostics; this does not change import acceptance or stored analysis.
    async fn diagnose_media_file(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Registered physical media file ID to inspect.")] file_id: ID,
    ) -> GqlResult<crate::types::MediaStructuralDiagnosticsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.diagnose_media_file(&actor, file_id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Select a playback title in a registered ISO; null restores automatic selection.
    async fn select_media_file_disc_title(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Registered physical media file ID.")] file_id: ID,
        #[graphql(desc = "Authored title ID; null restores automatic selection.")]
        disc_title_id: Option<String>,
    ) -> GqlResult<TitleMediaFilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let file = app
            .select_media_file_disc_title(&actor, file_id.as_str(), disc_title_id)
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_title_media_file(file))
    }

    /// Refresh stored-file scores for an explicit selection without acquiring or modifying media.
    async fn refresh_file_scores(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Exactly one bounded selection of file, episode, season, or title IDs.")]
        selection: FileScoreSelectionInput,
    ) -> GqlResult<JobRunPayload> {
        use scryer_application::ScoreRefreshSelection;
        let selection = match selection {
            FileScoreSelectionInput::FileIds(ids) => {
                ScoreRefreshSelection::Files(ids.into_iter().map(String::from).collect())
            }
            FileScoreSelectionInput::EpisodeIds(ids) => {
                ScoreRefreshSelection::Episodes(ids.into_iter().map(String::from).collect())
            }
            FileScoreSelectionInput::SeasonIds(ids) => {
                ScoreRefreshSelection::Seasons(ids.into_iter().map(String::from).collect())
            }
            FileScoreSelectionInput::TitleIds(ids) => {
                ScoreRefreshSelection::Titles(ids.into_iter().map(String::from).collect())
            }
        };
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.refresh_selected_file_scores(&actor, selection)
            .await
            .map(from_job_run)
            .map_err(to_gql_error)
    }

    /// Cancel queued or active scoring work, retaining evaluations already saved.
    async fn cancel_file_score_refresh(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the score refresh job started by the current user.")] run_id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.cancel_file_score_refresh(&actor, run_id.as_str())
            .await
            .map_err(to_gql_error)
    }

    /// Accept a background job to delete a media file, optionally removing it from disk.
    async fn delete_media_file(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Media-file identity, disk-deletion choice, and optional preview fingerprint and typed confirmation."
        )]
        input: DeleteMediaFileInput,
    ) -> GqlResult<DeleteMediaFilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let file_id = input.file_id.to_string();
        let linked = crate::mappers::to_linked_film_delete(
            input.linked_film_choice,
            input.linked_film_others,
        );
        let delete_from_disk = input.delete_from_disk.unwrap_or(false);
        let confirmation =
            input
                .preview_fingerprint
                .map(|preview_fingerprint| DeleteExecutionConfirmation {
                    preview_fingerprint,
                    typed_confirmation: input.typed_confirmation,
                });
        let accepted = match confirmation {
            // A confirmed delete from disk checks the recycle bin state the
            // preview recorded; an omitted disposal is permanent.
            Some(confirmation) if delete_from_disk => {
                let disposal = crate::mappers::to_media_file_disposal(input.disposal);
                app.start_dispose_media_file_job(
                    &actor,
                    &file_id,
                    confirmation,
                    linked,
                    disposal,
                    input.stop_monitoring,
                )
                .await
            }
            confirmation => {
                app.start_delete_media_file_job_with_linked_film(
                    &actor,
                    &file_id,
                    delete_from_disk,
                    confirmation,
                    linked,
                    input.stop_monitoring,
                )
                .await
            }
        }
        .map_err(to_gql_error)?;
        Ok(DeleteMediaFilePayload {
            id: ID::from(file_id),
            job_run: from_job_run(accepted.job_run),
        })
    }

    /// Assign an imported series file to different episodes of its own title.
    ///
    /// The links move and the file is renamed on disk to the new episodes'
    /// name, in one operation. A target with a primary file is refused unless
    /// `replace` is set, which demotes that file to additional; no file is
    /// ever deleted.
    async fn reassign_episode_file(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media-file identity, target episodes, and conflict handling.")]
        input: ReassignEpisodeFileInput,
    ) -> GqlResult<ReassignEpisodeFilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let episode_ids = input
            .episode_ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();
        let result = app
            .reassign_episode_file(
                &actor,
                input.file_id.as_str(),
                &episode_ids,
                input.replace.unwrap_or(false),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_reassign_episode_file_result(result))
    }

    /// Accept a background job deleting every media file linked to the supplied
    /// episodes of one title.
    ///
    /// The aggregate preview from `deleteEpisodeFilesPreview` must still match
    /// when files are removed from disk. Per-file results land on the returned
    /// job run: a file that fails is recorded there while the rest still run.
    async fn delete_episode_files(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title and episode identities, disk-deletion choice, and the aggregate preview fingerprint with optional typed confirmation."
        )]
        input: DeleteEpisodeFilesInput,
    ) -> GqlResult<DeleteEpisodeFilesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_id = input.title_id.to_string();
        let episode_ids = input
            .episode_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let accepted = app
            .start_delete_episode_files_job(
                &actor,
                &title_id,
                &episode_ids,
                input.delete_from_disk.unwrap_or(false),
                input
                    .preview_fingerprint
                    .map(|preview_fingerprint| DeleteExecutionConfirmation {
                        preview_fingerprint,
                        typed_confirmation: input.typed_confirmation,
                    }),
                input.stop_monitoring,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_delete_episode_files_job_accepted(accepted))
    }

    /// Accept a background job deleting an explicit choice of media files,
    /// which may belong to several titles of one facet.
    ///
    /// The aggregate preview from `deleteMediaFilesPreview` must still match
    /// when files are removed from disk; send it the same file IDs. A file the
    /// preview excludes is left alone and returned with its reason. Per-file
    /// results land on the returned job run: a file that fails is recorded
    /// there while the rest still run.
    async fn delete_media_files(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Media-file identities, disk-deletion choice, disposal, and the aggregate preview fingerprint with optional typed confirmation."
        )]
        input: DeleteMediaFilesInput,
    ) -> GqlResult<DeleteMediaFilesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let file_ids = input
            .file_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let accepted = app
            .start_delete_media_files_job(
                &actor,
                &file_ids,
                input.delete_from_disk.unwrap_or(false),
                input
                    .preview_fingerprint
                    .map(|preview_fingerprint| DeleteExecutionConfirmation {
                        preview_fingerprint,
                        typed_confirmation: input.typed_confirmation,
                    }),
                crate::mappers::to_media_file_disposal(input.disposal),
                input.stop_monitoring,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_delete_media_files_job_accepted(
            accepted,
        ))
    }

    /// Start a background job renaming the files of the given titles.
    async fn rename_titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Facet and titles whose files are renamed; the work runs in the background."
        )]
        input: RenameTitlesInput,
    ) -> GqlResult<RenameTitlesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_ids = input
            .title_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let accepted = app
            .start_rename_titles_job(&actor, &title_ids, input.facet.into_domain())
            .await
            .map_err(to_gql_error)?;
        Ok(RenameTitlesPayload {
            job_run: from_job_run(accepted.job_run),
            accepted_title_ids: accepted
                .accepted_title_ids
                .into_iter()
                .map(Into::into)
                .collect(),
        })
    }

    /// Apply a facet-wide rename plan after validating its preview fingerprint and optional idempotency key.
    #[graphql(deprecation = "use renameTitles, which runs the work as a job")]
    async fn apply_media_rename_bulk(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Facet, preview fingerprint, and optional idempotency key.")]
        input: MediaRenameBulkApplyInput,
    ) -> GqlResult<MediaRenameApplyPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let MediaRenameBulkApplyInput {
            facet,
            fingerprint,
            idempotency_key,
        } = input;
        let facet = facet.into_domain();
        let facet_name = facet.as_str();
        let idempotency_key =
            claim_rename_idempotency_key("apply_media_rename_bulk", idempotency_key)?;

        let result = app
            .apply_rename_for_facet(&actor, facet, &fingerprint)
            .await
            .map_err(to_gql_error)?;
        let _ = app
            .record_rename_apply_audit(
                &actor,
                "rename_apply_facet",
                facet_name,
                None,
                idempotency_key.as_deref(),
                &result,
            )
            .await;

        Ok(from_media_rename_apply(result))
    }

    /// Rehydrate accessible title metadata for one language and report cleared title counts.
    async fn rehydrate_all_metadata(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Metadata language code used for rehydration.")]
        input: RehydrateAllMetadataInput,
    ) -> GqlResult<RehydrateAllMetadataPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let language = input.language;
        let cleared = app
            .rehydrate_all_metadata(&actor, &language)
            .await
            .map_err(to_gql_error)?;

        tracing::info!(
            language = %language,
            titles_cleared = cleared,
            "metadata rehydration accepted"
        );

        Ok(RehydrateAllMetadataPayload {
            language,
            titles_cleared: i64::try_from(cleared).unwrap_or(i64::MAX),
        })
    }

    /// Submit a bad-media report for one existing media file. A title
    /// manager's report is applied at once and never waits for review.
    async fn submit_media_issue(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Existing media file and requested bad-media remediation.")]
        input: crate::types::SubmitMediaIssueInput,
    ) -> GqlResult<crate::types::MediaIssuePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let remediation = match input.remediation {
            crate::types::MediaIssueRemediationValue::MarkBad => {
                scryer_domain::MediaIssueRemediation::MarkBad
            }
            crate::types::MediaIssueRemediationValue::RecycleAndSearch => {
                scryer_domain::MediaIssueRemediation::RecycleAndSearch
            }
        };
        let confirmation = input.preview_fingerprint.map(|preview_fingerprint| {
            scryer_application::media_issues::MediaFileRecycleConfirmation {
                preview_fingerprint,
                recycle_both_names: input.recycle_both_names,
            }
        });
        let issue = app
            .submit_media_issue_confirmed(
                &actor,
                scryer_application::media_issues::SubmitMediaIssueInput {
                    media_file_id: input.media_file_id.to_string(),
                    reason: scryer_application::media_issues::parse_media_issue_reason(
                        &input.reason_code,
                    )
                    .map_err(to_gql_error)?,
                    details: input.details,
                    remediation,
                },
                confirmation,
            )
            .await
            .map_err(to_gql_error)?;
        // A reporter need not be allowed to see file names.
        let mut payload = crate::types::MediaIssuePayload::from_domain(issue)?;
        payload.file_name = None;
        Ok(payload)
    }

    /// Confirm delete-and-search for a report through the existing preview
    /// and fingerprint deletion job, whatever remediation the reporter asked
    /// for. The file goes to the recycle bin, or is deleted for good when the
    /// bin is turned off, as the preview's `permanent` says. Takes a pending
    /// report, one already marked bad and kept, or one whose delete failed.
    async fn approve_media_issue_recycle_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media-issue identity.")] issue_id: ID,
        #[graphql(desc = "Preview fingerprint from the deletion preview.")]
        preview_fingerprint: String,
        #[graphql(
            desc = "Remove both names of a reported file hard-linked to its download copy. Required when the preview's `hardLinkReason` is set, and refused otherwise."
        )]
        recycle_both_names: Option<bool>,
    ) -> GqlResult<crate::types::MediaIssuePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let issue = app
            .approve_media_issue_recycle_search(
                &actor,
                issue_id.as_ref(),
                &preview_fingerprint,
                recycle_both_names.unwrap_or(false),
            )
            .await
            .map_err(to_gql_error)?;
        crate::types::MediaIssuePayload::from_domain(issue)
    }

    /// Confirm a pending report: mark the file bad on its title's blocklist
    /// and leave it in place.
    async fn approve_media_issue(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending media-issue identity.")] issue_id: ID,
    ) -> GqlResult<crate::types::MediaIssuePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let issue = app
            .approve_media_issue(&actor, issue_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        crate::types::MediaIssuePayload::from_domain(issue)
    }

    /// Reject a pending media issue without marking the file bad.
    async fn reject_media_issue(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Pending media-issue identity.")] issue_id: ID,
    ) -> GqlResult<crate::types::MediaIssuePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let issue = app
            .reject_media_issue(&actor, issue_id.as_ref())
            .await
            .map_err(to_gql_error)?;
        crate::types::MediaIssuePayload::from_domain(issue)
    }
}
