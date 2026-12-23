use async_graphql::{Context, ID, MaybeUndefined, Object, Result as GqlResult};
use scryer_application::{
    AppError, AppUseCase, DeleteExecutionConfirmation, DeleteTitlesJobItem, DeleteTitlesJobRequest,
    QueuedReleaseSelection, TitleOptionsPatch,
};
use scryer_domain::{Library, LibraryPermission, LibraryRoot, MediaFacet, Title, User};

use crate::context::{actor_from_ctx, app_from_ctx, to_gql_error};
use crate::mappers::{
    folder_match_resolution_into_application, from_change_title_folder_result, from_job_run,
    from_library_scan_summary, from_title, monitor_selection_from_input, to_linked_film_delete,
};
use crate::types::*;
use crate::utils::{
    ResolvedTitleOptionsInput, map_add_input, parse_download_source_kind,
    parse_submitted_title_tags,
};

#[derive(Default)]
pub(crate) struct TitleMutations;

fn queued_download_payload(
    title: &scryer_domain::Title,
    job_id: String,
    source_title: Option<String>,
    source_kind: Option<scryer_application::DownloadSourceKind>,
) -> QueueDownloadPayload {
    QueueDownloadPayload {
        status: QueueDownloadResultStatusValue::Queued,
        job_id: Some(job_id.into()),
        title_id: title.id.clone().into(),
        title_name: title.name.clone(),
        source_title,
        source_kind: source_kind.map(DownloadSourceKindValue::from_application),
        conflict: None,
    }
}

fn validation_error(reason: &'static str, message: impl Into<String>) -> async_graphql::Error {
    to_gql_error(AppError::validation_refused(reason, message))
}

fn normalized_root_folder_id(root_folder_id: &ID) -> GqlResult<&str> {
    let value = root_folder_id.as_ref().trim();
    if value.is_empty() {
        return Err(validation_error(
            scryer_interface_core::refusal::INTERFACE_ROOT_FOLDER_REQUIRED,
            "rootFolderId cannot be empty",
        ));
    }
    Ok(value)
}

fn find_library_root<'a>(
    libraries: &'a [Library],
    root_folder_id: &str,
) -> Option<(&'a Library, &'a LibraryRoot)> {
    libraries.iter().find_map(|library| {
        library
            .roots
            .iter()
            .find(|root| root.id == root_folder_id)
            .map(|root| (library, root))
    })
}

fn root_folder_id_override(root: &LibraryRoot) -> Option<Option<String>> {
    Some(Some(root.id.clone()))
}

fn resolved_title_options(
    facet: &MediaFacet,
    options: TitleOptionsInput,
    root_folder_id: Option<Option<String>>,
) -> GqlResult<ResolvedTitleOptionsInput> {
    let TitleOptionsInput {
        min_availability,
        search_languages,
        search_aliases,
        quality_profile_id,
        root_folder_id: _,
        monitor_type,
        use_season_folders,
        metadata_language,
        monitor_specials,
        inter_season_movies,
        filler_policy,
        recap_policy,
        release_numbering,
        library_numbering,
        monitor_selection,
        required_audio_languages,
        preferred_audio_languages,
    } = options;
    let audio_languages = scryer_application::validated_title_audio_patch(TitleOptionsPatch {
        required_audio_languages: maybe_undefined_patch(required_audio_languages),
        preferred_audio_languages: maybe_undefined_patch(preferred_audio_languages),
        ..TitleOptionsPatch::default()
    })
    .map_err(to_gql_error)?;

    let definition = scryer_application::facet_definition(facet);
    let min_availability = match min_availability {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(value) => {
            let value = value.trim().to_ascii_lowercase();
            if !matches!(value.as_str(), "announced" | "in_cinemas" | "released") {
                return Err(validation_error(
                    scryer_interface_core::refusal::INTERFACE_MINIMUM_AVAILABILITY_INVALID,
                    "minimum availability must be announced, in_cinemas, or released",
                ));
            }
            Some(Some(value))
        }
    };
    if !definition.has_release_windows && min_availability.is_some() {
        return Err(validation_error(
            scryer_interface_core::refusal::INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED,
            "minAvailability is only valid for movie titles",
        ));
    }

    let use_season_folders = match use_season_folders {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(value) => Some(Some(value)),
    };
    if !definition.has_episodes && use_season_folders.is_some() {
        return Err(validation_error(
            scryer_interface_core::refusal::INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED,
            "useSeasonFolders is only valid for series and anime titles",
        ));
    }

    // A movie has no episodes, so there is no numbering to pin.
    let release_numbering = match release_numbering {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(value) => Some(Some(value.into_domain())),
    };
    if !definition.has_episodes && release_numbering.is_some() {
        return Err(validation_error(
            scryer_interface_core::refusal::INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED,
            "releaseNumbering is only valid for series and anime titles",
        ));
    }

    // Library numbering lays episodes out, so a movie has none to choose.
    let library_numbering = match library_numbering {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(value) => Some(Some(value.into_domain())),
    };
    if !definition.has_episodes && library_numbering.is_some() {
        return Err(validation_error(
            scryer_interface_core::refusal::INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED,
            "libraryNumbering is only valid for series and anime titles",
        ));
    }

    let monitor_selection = match monitor_selection {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(value) => Some(Some(monitor_selection_from_input(value))),
    };
    if !definition.has_episodes && monitor_selection.is_some() {
        return Err(validation_error(
            scryer_interface_core::refusal::INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED,
            "monitorSelection is only valid for series and anime titles",
        ));
    }
    // ADVANCED is meaningless without picks, and picks are meaningless without
    // ADVANCED, so the pair has to agree whenever either half is supplied.
    let requested_monitor_type = match &monitor_type {
        MaybeUndefined::Value(value) => Some(value.into_domain()),
        _ => None,
    };
    if requested_monitor_type == Some(scryer_domain::MonitorType::Advanced) {
        let has_selection = monitor_selection
            .as_ref()
            .and_then(|value| value.as_ref())
            .is_some_and(|selection| !selection.normalized().is_empty());
        if !has_selection {
            return Err(validation_error(
                scryer_interface_core::refusal::INTERFACE_MONITOR_SELECTION_REQUIRED,
                "monitorSelection with at least one season or series movie is required when monitorType is ADVANCED",
            ));
        }
    } else if requested_monitor_type.is_some()
        && monitor_selection
            .as_ref()
            .and_then(|value| value.as_ref())
            .is_some()
    {
        return Err(validation_error(
            scryer_interface_core::refusal::INTERFACE_MONITOR_SELECTION_MODE_INVALID,
            "monitorSelection is only valid when monitorType is ADVANCED",
        ));
    }

    Ok(ResolvedTitleOptionsInput {
        min_availability,
        search_languages: normalize_search_option_list(search_languages, true)?,
        search_aliases: normalize_search_option_list(search_aliases, false)?,
        quality_profile_id: match quality_profile_id {
            MaybeUndefined::Undefined => None,
            MaybeUndefined::Null => Some(None),
            MaybeUndefined::Value(value) => Some(Some(value.to_string())),
        },
        root_folder_id,
        monitor_type: match monitor_type {
            MaybeUndefined::Undefined => None,
            MaybeUndefined::Null => Some(None),
            MaybeUndefined::Value(value) => Some(Some(value.into_domain())),
        },
        use_season_folders,
        metadata_language: match metadata_language {
            MaybeUndefined::Undefined => None,
            MaybeUndefined::Null => Some(None),
            MaybeUndefined::Value(value) => Some(Some(
                scryer_application::normalize_metadata_language_code(&value).ok_or_else(|| {
                    validation_error(
                        scryer_interface_core::refusal::INTERFACE_METADATA_LANGUAGE_UNSUPPORTED,
                        format!(
                            "metadataLanguage must be one of {}",
                            scryer_application::metadata_language_choices()
                        ),
                    )
                })?,
            )),
        },
        monitor_specials: match monitor_specials {
            MaybeUndefined::Undefined => None,
            MaybeUndefined::Null => Some(None),
            MaybeUndefined::Value(value) => Some(Some(value)),
        },
        inter_season_movies: match inter_season_movies {
            MaybeUndefined::Undefined => None,
            MaybeUndefined::Null => Some(None),
            MaybeUndefined::Value(value) => Some(Some(value)),
        },
        filler_policy: maybe_undefined_patch(filler_policy)
            .map(|value| value.map(FillerPolicyValue::into_domain)),
        recap_policy: maybe_undefined_patch(recap_policy)
            .map(|value| value.map(RecapPolicyValue::into_domain)),
        release_numbering,
        library_numbering,
        monitor_selection,
        required_audio_languages: audio_languages.required_audio_languages,
        preferred_audio_languages: audio_languages.preferred_audio_languages,
    })
}

/// Omitted preserves, null clears, a value replaces.
fn maybe_undefined_patch<T>(value: MaybeUndefined<T>) -> Option<Option<T>> {
    match value {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(value) => Some(Some(value)),
    }
}

fn normalize_search_option_list(
    value: MaybeUndefined<Vec<String>>,
    languages: bool,
) -> GqlResult<Option<Option<Vec<String>>>> {
    let values = match value {
        MaybeUndefined::Undefined => return Ok(None),
        MaybeUndefined::Null => return Ok(Some(None)),
        MaybeUndefined::Value(values) => values,
    };
    if languages {
        return scryer_application::normalize_search_languages(values)
            .map(|languages| Some(Some(languages)))
            .map_err(to_gql_error);
    }
    if values.len() > 32 {
        return Err(validation_error(
            scryer_interface_core::refusal::INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED,
            "search options accept at most 32 values",
        ));
    }
    let mut result = Vec::new();
    for value in values {
        let value = value.trim();
        if value.is_empty() || value.chars().count() > 200 || value.chars().any(char::is_control) {
            return Err(validation_error(
                scryer_interface_core::refusal::INTERFACE_SEARCH_ALIAS_INVALID,
                "search aliases must contain 1–200 characters without control characters",
            ));
        }
        let value = value.to_string();
        if !result.contains(&value) {
            result.push(value);
        }
    }
    Ok(Some(Some(result)))
}

async fn manageable_libraries_for_facet(
    app: &AppUseCase,
    actor: &User,
    facet: MediaFacet,
) -> GqlResult<Vec<Library>> {
    app.list_libraries_for_permission(actor, Some(facet), LibraryPermission::ManageTitles)
        .await
        .map_err(to_gql_error)
}

async fn resolve_add_title_options(
    app: &AppUseCase,
    actor: &User,
    facet: MediaFacet,
    library_id: Option<String>,
    options: Option<TitleOptionsInput>,
) -> GqlResult<(Option<String>, Option<ResolvedTitleOptionsInput>)> {
    let Some(options) = options else {
        return Ok((library_id, None));
    };
    let root_folder_id = options.root_folder_id.clone();
    let (library_id, root_folder_id) = match root_folder_id {
        MaybeUndefined::Undefined => (library_id, None),
        MaybeUndefined::Null => (library_id, Some(None)),
        MaybeUndefined::Value(root_folder_id) => {
            let root_folder_id = normalized_root_folder_id(&root_folder_id)?;
            let libraries = manageable_libraries_for_facet(app, actor, facet.clone()).await?;
            let (root_library, root) =
                find_library_root(&libraries, root_folder_id).ok_or_else(|| {
                    validation_error(
                        scryer_interface_core::refusal::INTERFACE_ROOT_FOLDER_NOT_FOUND,
                        "rootFolderId must reference a configured library root",
                    )
                })?;
            if let Some(library_id) = library_id.as_deref()
                && root_library.id != library_id
            {
                return Err(validation_error(
                    scryer_interface_core::refusal::INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH,
                    "rootFolderId must reference a root on the selected library",
                ));
            }
            (
                library_id.or_else(|| Some(root_library.id.clone())),
                root_folder_id_override(root),
            )
        }
    };

    Ok((
        library_id,
        Some(resolved_title_options(&facet, options, root_folder_id)?),
    ))
}

async fn resolve_update_title_options(
    app: &AppUseCase,
    actor: &User,
    title: &Title,
    facet: &MediaFacet,
    options: TitleOptionsInput,
) -> GqlResult<ResolvedTitleOptionsInput> {
    let root_folder_id = options.root_folder_id.clone();
    let root_folder_id = match root_folder_id {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(root_folder_id) => {
            let root_folder_id = normalized_root_folder_id(&root_folder_id)?;
            let libraries = manageable_libraries_for_facet(app, actor, title.facet.clone()).await?;
            let library = libraries
                .iter()
                .find(|library| library.id == title.library_id)
                .ok_or_else(|| {
                    validation_error(
                        scryer_interface_core::refusal::INTERFACE_TITLE_LIBRARY_UNAVAILABLE,
                        "title library is not available for rootFolderId validation",
                    )
                })?;
            let root = library
                .roots
                .iter()
                .find(|root| root.id == root_folder_id)
                .ok_or_else(|| {
                    validation_error(
                        scryer_interface_core::refusal::INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH,
                        "rootFolderId must reference a root on the title library",
                    )
                })?;
            root_folder_id_override(root)
        }
    };

    resolved_title_options(facet, options, root_folder_id)
}

/// The added quality profiles a new title starts with switched off, or
/// `None` when the client sent no choice.
async fn switched_off_profiles_for_add(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    library_id: &str,
    keys: Option<&[String]>,
) -> GqlResult<Option<Vec<scryer_domain::ProfileSlot>>> {
    match keys {
        None => Ok(None),
        Some(keys) => app
            .switched_off_profiles_for_new_title(actor, library_id, keys)
            .await
            .map(Some)
            .map_err(to_gql_error),
    }
}

#[Object]
impl TitleMutations {
    /// Create or reuse a title in an accessible library and return its hydration state.
    async fn add_title(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title metadata, library selection, and optional tri-state title settings."
        )]
        input: AddTitleInput,
    ) -> GqlResult<AddTitleResult> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let facet = input.facet.into_domain();
        let facet_for_default = facet.clone();
        let library_id = input.library_id.clone().map(String::from);
        let options = input.options.clone();
        let (library_id, resolved_options) =
            resolve_add_title_options(&app, &actor, facet, library_id, options).await?;
        let metadata_language_override = resolved_options
            .as_ref()
            .and_then(|options| options.metadata_language.clone());
        let mut options_patch = resolved_options
            .as_ref()
            .map_or_default(ResolvedTitleOptionsInput::to_application_patch);
        let library_id = library_id
            .unwrap_or_else(|| scryer_domain::default_library_id_for_facet(&facet_for_default));
        options_patch.switched_off_profiles = switched_off_profiles_for_add(
            &app,
            &actor,
            &library_id,
            input.disabled_quality_profile_keys.as_deref(),
        )
        .await?;
        let link_same_film = input.link_same_film.clone().map(String::from);
        let request = map_add_input(input, resolved_options)?;
        let result = app
            .add_title_with_options_patch_outcome_in_library(
                &actor,
                request,
                library_id,
                options_patch,
            )
            .await
            .map_err(to_gql_error)?;
        if let Some(language) = metadata_language_override {
            app.set_title_metadata_language_override(&actor, &result.title.id, language)
                .await
                .map_err(to_gql_error)?;
        }
        let (file_link, link_refusal) = match link_same_film {
            Some(series_movie_link_id) => match app
                .link_same_film_files(&actor, &series_movie_link_id, &result.title.id)
                .await
            {
                Ok(record) => (
                    Some(scryer_interface_media::from_film_file_link(&record)),
                    None,
                ),
                Err(error) => (
                    None,
                    Some(scryer_application::film_link_failure_code(&error).to_string()),
                ),
            },
            None => (None, None),
        };

        Ok(AddTitleResult {
            title: from_title(&app, result.title),
            metadata_hydration_state: AddTitleHydrationStateValue::from_application(
                result.metadata_hydration_state,
            ),
            reused_existing_title: result.reused_existing_title,
            reused_queued_download: false,
            download_job_id: None,
            queued_download: None,
            file_link,
            link_refusal,
        })
    }

    /// Create or reuse a title and enqueue a download using the supplied source metadata.
    async fn add_title_and_queue_download(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title metadata, library selection, title settings, and optional source release details."
        )]
        input: AddTitleInput,
    ) -> GqlResult<AddTitleResult> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let source_hint = input.source_hint.clone();
        let source_kind = parse_download_source_kind(input.source_kind);
        let source_title = input.source_title.clone();
        let facet = input.facet.into_domain();
        let facet_for_default = facet.clone();
        let library_id = input.library_id.clone().map(String::from);
        let options = input.options.clone();
        let (library_id, resolved_options) =
            resolve_add_title_options(&app, &actor, facet, library_id, options).await?;
        let metadata_language_override = resolved_options
            .as_ref()
            .and_then(|options| options.metadata_language.clone());
        let mut options_patch = resolved_options
            .as_ref()
            .map_or_default(ResolvedTitleOptionsInput::to_application_patch);
        let library_id = library_id
            .unwrap_or_else(|| scryer_domain::default_library_id_for_facet(&facet_for_default));
        options_patch.switched_off_profiles = switched_off_profiles_for_add(
            &app,
            &actor,
            &library_id,
            input.disabled_quality_profile_keys.as_deref(),
        )
        .await?;
        let request = map_add_input(input, resolved_options)?;
        let queued_release = QueuedReleaseSelection {
            indexer_id: None,
            source_hint,
            source_kind,
            source_title: source_title.clone(),
            source_password: None,
            info_hash_hint: None,
            size_bytes: None,
            seeders: None,
        };
        let result = app
            .add_title_and_queue_download_with_options_patch_outcome_in_library(
                &actor,
                request,
                library_id,
                options_patch,
                queued_release,
            )
            .await
            .map_err(to_gql_error)?;
        if let Some(language) = metadata_language_override {
            app.set_title_metadata_language_override(&actor, &result.title.id, language)
                .await
                .map_err(to_gql_error)?;
        }
        let queued_download = queued_download_payload(
            &result.title,
            result.download_job_id.clone(),
            source_title,
            source_kind,
        );

        Ok(AddTitleResult {
            title: from_title(&app, result.title),
            metadata_hydration_state: AddTitleHydrationStateValue::from_application(
                result.metadata_hydration_state,
            ),
            reused_existing_title: result.reused_existing_title,
            reused_queued_download: result.reused_queued_download,
            download_job_id: Some(result.download_job_id.into()),
            queued_download: Some(queued_download),
            file_link: None,
            link_refusal: None,
        })
    }

    /// Patch title metadata and settings while preserving omitted fields.
    async fn update_title(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title identity and optional metadata or tri-state settings changes.")]
        input: UpdateTitleInput,
    ) -> GqlResult<TitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let UpdateTitleInput {
            title_id,
            name,
            facet,
            tags,
            options,
        } = input;
        let title_id = title_id.to_string();
        let facet = facet.map(MediaFacetValue::into_domain);
        // A `tags` bag replaces the labels and every setting it can carry.
        let mut settings = tags
            .as_deref()
            .map(parse_submitted_title_tags)
            .transpose()?
            .map(scryer_domain::TitleSettingsPatch::from);
        let mut root_folder_id = None;
        let mut metadata_language_override = None;
        let mut monitor_selection_update = None;
        let mut min_availability_override = None;
        let mut audio_languages_update = TitleOptionsPatch::default();
        // The monitor type before the edit and whether it supplied an advanced
        // selection, kept when the edit names a monitor type or selection.
        let mut monitor_policy_edit = None;

        if let Some(options) = options {
            let title = app
                .get_title_for_management(&actor, &title_id)
                .await
                .map_err(to_gql_error)?
                .ok_or_else(|| {
                    to_gql_error(AppError::not_found_reason(
                        scryer_interface_core::refusal::TITLE_NOT_FOUND,
                        format!("title {title_id}"),
                    ))
                })?;
            let target_facet = facet.as_ref().unwrap_or(&title.facet);
            let resolved_options =
                resolve_update_title_options(&app, &actor, &title, target_facet, options).await?;
            root_folder_id = resolved_options.root_folder_id.clone();
            metadata_language_override = resolved_options.metadata_language.clone();
            min_availability_override = resolved_options.min_availability.clone();
            let selection_supplied = matches!(resolved_options.monitor_selection, Some(Some(_)));
            if resolved_options.monitor_type.is_some() || selection_supplied {
                monitor_policy_edit = Some((title.options.monitor_type, selection_supplied));
            }
            // Applied after the tags land: whether the selection is kept or
            // cleared is decided by the monitor type the update just stored.
            monitor_selection_update = Some(resolved_options.monitor_selection.clone());
            audio_languages_update = TitleOptionsPatch {
                required_audio_languages: resolved_options.required_audio_languages.clone(),
                preferred_audio_languages: resolved_options.preferred_audio_languages.clone(),
                ..TitleOptionsPatch::default()
            };
            settings = Some(
                settings
                    .unwrap_or_default()
                    .overlaid_with(resolved_options.to_application_patch().settings_patch()),
            );
        }

        let mut title = app
            .update_title_metadata_with_root_folder_id(
                &actor,
                &title_id,
                name,
                facet,
                settings,
                root_folder_id,
            )
            .await
            .map_err(to_gql_error)?;
        if let Some(monitor_selection) = monitor_selection_update {
            app.set_title_monitor_selection(&actor, &title.id, monitor_selection)
                .await
                .map_err(to_gql_error)?;
        }
        if let Some((previous_monitor_type, selection_supplied)) = monitor_policy_edit {
            title = app
                .apply_title_monitor_type_change(
                    &actor,
                    &title.id,
                    previous_monitor_type,
                    selection_supplied,
                )
                .await
                .map_err(to_gql_error)?;
        }
        if let Some(language) = metadata_language_override {
            app.set_title_metadata_language_override(&actor, &title.id, language)
                .await
                .map_err(to_gql_error)?;
        }
        app.set_title_audio_language_overrides(&actor, &title.id, &audio_languages_update)
            .await
            .map_err(to_gql_error)?;
        if let Some(min_availability) = min_availability_override {
            title = app
                .update_title_min_availability(&actor, &title.id, min_availability)
                .await
                .map_err(to_gql_error)?;
        }
        Ok(from_title(&app, title))
    }

    /// Present one of the title's listed artworks as its poster or
    /// background. The artwork is fetched first and nothing changes unless it
    /// arrives. Same permission as `updateTitle`.
    async fn set_title_artwork(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title, kind and the artwork to present.")] input: SetTitleArtworkInput,
    ) -> GqlResult<TitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title = app
            .set_title_artwork(
                &actor,
                input.title_id.as_str(),
                input.kind.into_application(),
                input.artwork_id.as_str(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_title(&app, title))
    }

    /// Go back to the artwork Scryer picks for the title. Same permission as
    /// `updateTitle`.
    async fn clear_title_artwork_choice(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title and kind whose choice is cleared.")]
        input: ClearTitleArtworkChoiceInput,
    ) -> GqlResult<TitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title = app
            .clear_title_artwork_choice(
                &actor,
                input.title_id.as_str(),
                input.kind.into_application(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_title(&app, title))
    }

    /// Add and remove user tags across a set of titles, returning the updated titles.
    ///
    /// A patch, not a replacement: reserved `scryer:` settings entries are left
    /// exactly as they were, and the merge happens inside the store transaction
    /// so a concurrent title-settings save cannot clobber it. Every title's
    /// library is authorized before the first write, so a set containing one
    /// title the caller cannot manage changes nothing at all.
    async fn update_title_tags(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Titles to patch and the tag labels to add and remove.")]
        input: UpdateTitleTagsInput,
    ) -> GqlResult<Vec<TitlePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_ids = input
            .title_ids
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let add = input.add.unwrap_or_default();
        let remove = input.remove.unwrap_or_default();
        let titles = app
            .update_title_tags(&actor, &title_ids, &add, &remove)
            .await
            .map_err(to_gql_error)?;
        Ok(titles
            .into_iter()
            .map(|title| from_title(&app, title))
            .collect())
    }

    /// Set the primary media file for a movie title.
    async fn set_primary_movie_file(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Movie title identity and media-file identity to make primary.")]
        input: SetPrimaryMovieFileInput,
    ) -> GqlResult<TitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_id = input.title_id.to_string();
        let file_id = input.file_id.to_string();
        let episode_id = input.episode_id.map(|id| id.to_string());
        let title = app
            .set_primary_movie_file(&actor, &title_id, &file_id, episode_id.as_deref())
            .await
            .map_err(to_gql_error)?;
        Ok(from_title(&app, title))
    }

    /// Correct which existing folder a title owns, rescanning it; never moves files.
    ///
    /// Ownership of a folder another title holds is never taken silently: the
    /// default resolution is refused and the caller must choose SWAP or
    /// TAKE_OVER.
    async fn apply_title_folder_change(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title, chosen folder inside its library roots, and how to settle ownership."
        )]
        input: ApplyTitleFolderChangeInput,
    ) -> GqlResult<ChangeTitleFolderPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let resolution =
            folder_match_resolution_into_application(input.resolution.unwrap_or_default());
        let result = app
            .apply_title_folder_change(
                &actor,
                input.title_id.as_str(),
                &input.folder_path,
                resolution,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_change_title_folder_result(result))
    }

    /// Associate a title with a metadata identity and return any hydration or scan result.
    async fn fix_title_match(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title identity and metadata identity used for the rematch.")]
        input: FixTitleMatchInput,
    ) -> GqlResult<FixTitleMatchPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_id = input.title_id.to_string();
        let result = app
            .fix_title_match(&actor, &title_id, input.tvdb_id.as_deref(), input.smg_id)
            .await
            .map_err(to_gql_error)?;

        Ok(FixTitleMatchPayload {
            title: from_title(&app, result.title),
            hydrated: result.hydrated,
            library_scan: result.library_scan.map(from_library_scan_summary),
            warnings: result.warnings,
        })
    }

    /// Delete one title, optionally removing its files after preview confirmation.
    async fn delete_title(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title identity, disk-deletion choice, and optional preview fingerprint and typed confirmation."
        )]
        input: DeleteTitleInput,
    ) -> GqlResult<DeleteTitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_id = input.title_id.to_string();
        let linked = to_linked_film_delete(input.linked_film_choice, input.linked_film_others);
        app.delete_title_with_linked_film(
            &actor,
            &title_id,
            input.delete_files_on_disk.unwrap_or(false),
            input
                .preview_fingerprint
                .map(|preview_fingerprint| DeleteExecutionConfirmation {
                    preview_fingerprint,
                    typed_confirmation: input.typed_confirmation,
                }),
            linked,
        )
        .await
        .map_err(to_gql_error)?;
        Ok(DeleteTitlePayload {
            id: ID::from(title_id),
        })
    }

    /// Accept a background job to delete selected titles and optionally their files.
    async fn delete_titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Title deletion items, optional disk-deletion choice, and typed confirmation."
        )]
        input: DeleteTitlesInput,
    ) -> GqlResult<DeleteTitlesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let linked = to_linked_film_delete(input.linked_film_choice, input.linked_film_others);
        let accepted = app
            .start_delete_titles_job_with_linked_film(
                &actor,
                DeleteTitlesJobRequest {
                    items: input
                        .items
                        .into_iter()
                        .map(|item| DeleteTitlesJobItem {
                            title_id: item.title_id.to_string(),
                            preview_fingerprint: item.preview_fingerprint,
                        })
                        .collect(),
                    delete_files_on_disk: input.delete_files_on_disk.unwrap_or(false),
                    typed_confirmation: input.typed_confirmation,
                },
                linked,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(DeleteTitlesPayload {
            job_run: from_job_run(accepted.job_run),
            accepted_title_ids: accepted
                .accepted_title_ids
                .into_iter()
                .map(Into::into)
                .collect(),
        })
    }

    /// Clear one title release blocklist entry so it can be considered again.
    async fn clear_title_release_blocklist_entry(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title release blocklist entry identity to clear.")] id: ID,
    ) -> GqlResult<ClearTitleReleaseBlocklistEntryPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let id = id.to_string();
        app.clear_title_release_blocklist_entry(&actor, &id)
            .await
            .map_err(to_gql_error)?;
        Ok(ClearTitleReleaseBlocklistEntryPayload { id: ID::from(id) })
    }

    /// Replace a title's monitored state.
    async fn set_title_monitored(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title identity and desired monitored state.")]
        input: SetTitleMonitoredInput,
    ) -> GqlResult<TitlePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let title_id = input.title_id.to_string();
        let title = app
            .set_title_monitored(&actor, &title_id, input.monitored)
            .await
            .map_err(to_gql_error)?;
        Ok(from_title(&app, title))
    }
}

#[cfg(test)]
mod linguistic_option_tests {
    use super::*;

    #[test]
    fn language_options_distinguish_inherit_disabled_and_ordered_values() {
        assert_eq!(
            normalize_search_option_list(MaybeUndefined::Undefined, true).unwrap(),
            None
        );
        assert_eq!(
            normalize_search_option_list(MaybeUndefined::Null, true).unwrap(),
            Some(None)
        );
        assert_eq!(
            normalize_search_option_list(MaybeUndefined::Value(vec![]), true).unwrap(),
            Some(Some(vec![]))
        );
        assert_eq!(
            normalize_search_option_list(
                MaybeUndefined::Value(vec!["sv".into(), "swe".into(), "en".into()]),
                true
            )
            .unwrap(),
            Some(Some(vec!["swe".into(), "eng".into()]))
        );
        for unknown in ["xyz", "@@", "tgl"] {
            let error = normalize_search_option_list(
                MaybeUndefined::Value(vec!["swe".into(), unknown.into()]),
                true,
            )
            .expect_err("a language outside the picker is refused");
            assert!(
                error.message.contains(&format!("\"{unknown}\"")),
                "{}",
                error.message
            );
        }
    }

    #[test]
    fn custom_alias_options_preserve_case_and_reject_control_characters() {
        assert_eq!(
            normalize_search_option_list(
                MaybeUndefined::Value(vec![" Över Atlanten II ".into()]),
                false
            )
            .unwrap(),
            Some(Some(vec!["Över Atlanten II".into()]))
        );
        assert!(
            normalize_search_option_list(MaybeUndefined::Value(vec!["bad\nname".into()]), false)
                .is_err()
        );
    }
}
