use crate::context::to_gql_error;
use crate::mappers::monitor_selection_from_input;
use crate::mutation::titles::*;
use crate::types::*;
use crate::utils::ResolvedTitleOptionsInput;
use graphql_turbo::{Context, ID, MaybeUndefined, Result as GqlResult};
use scryer_application::{AppError, AppUseCase, TitleOptionsPatch};
use scryer_domain::{Library, LibraryPermission, LibraryRoot, MediaFacet, Title, User};

/// Read only when the caller selects it.
pub(crate) async fn automatic_search_available(ctx: &Context<'_>, app: &AppUseCase) -> bool {
    ctx.look_ahead().field("automaticSearchAvailable").exists()
        && app.automatic_search_available().await
}

pub(crate) fn queued_download_payload(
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

pub(crate) fn validation_error(
    reason: scryer_interface_core::refusal::InterfaceReason,
    message: impl Into<String>,
) -> graphql_turbo::Error {
    to_gql_error(AppError::validation_refused(reason, message))
}

pub(crate) fn normalized_root_folder_id(root_folder_id: &ID) -> GqlResult<&str> {
    let value = root_folder_id.as_ref().trim();
    if value.is_empty() {
        return Err(validation_error(
            scryer_interface_core::refusal::InterfaceReason::RootFolderRequired,
            "rootFolderId cannot be empty",
        ));
    }
    Ok(value)
}

pub(crate) fn find_library_root<'a>(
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

pub(crate) fn root_folder_id_override(root: &LibraryRoot) -> Option<Option<String>> {
    Some(Some(root.id.clone()))
}

pub(crate) fn resolved_title_options(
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
                    scryer_interface_core::refusal::InterfaceReason::MinimumAvailabilityInvalid,
                    "minimum availability must be announced, in_cinemas, or released",
                ));
            }
            Some(Some(value))
        }
    };
    if !definition.has_release_windows && min_availability.is_some() {
        return Err(validation_error(
            scryer_interface_core::refusal::InterfaceReason::MinimumAvailabilityFacetUnsupported,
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
            scryer_interface_core::refusal::InterfaceReason::SeasonFoldersFacetUnsupported,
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
            scryer_interface_core::refusal::InterfaceReason::ReleaseNumberingFacetUnsupported,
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
            scryer_interface_core::refusal::InterfaceReason::LibraryNumberingFacetUnsupported,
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
            scryer_interface_core::refusal::InterfaceReason::MonitorSelectionFacetUnsupported,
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
                scryer_interface_core::refusal::InterfaceReason::MonitorSelectionRequired,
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
            scryer_interface_core::refusal::InterfaceReason::MonitorSelectionModeInvalid,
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
                        scryer_interface_core::refusal::InterfaceReason::MetadataLanguageUnsupported,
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

pub(crate) fn normalize_search_option_list(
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
            scryer_interface_core::refusal::InterfaceReason::SearchOptionsLimitExceeded,
            "search options accept at most 32 values",
        ));
    }
    let mut result = Vec::new();
    for value in values {
        let value = value.trim();
        if value.is_empty() || value.chars().count() > 200 || value.chars().any(char::is_control) {
            return Err(validation_error(
                scryer_interface_core::refusal::InterfaceReason::SearchAliasInvalid,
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

pub(crate) async fn manageable_libraries_for_facet(
    app: &AppUseCase,
    actor: &User,
    facet: MediaFacet,
) -> GqlResult<Vec<Library>> {
    app.list_libraries_for_permission(actor, Some(facet), LibraryPermission::ManageTitles)
        .await
        .map_err(to_gql_error)
}

pub(crate) async fn resolve_add_title_options(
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
                        scryer_interface_core::refusal::InterfaceReason::RootFolderNotFound,
                        "rootFolderId must reference a configured library root",
                    )
                })?;
            if let Some(library_id) = library_id.as_deref()
                && root_library.id != library_id
            {
                return Err(validation_error(
                    scryer_interface_core::refusal::InterfaceReason::RootFolderLibraryMismatch,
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

pub(crate) async fn resolve_update_title_options(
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
                        scryer_interface_core::refusal::InterfaceReason::TitleLibraryUnavailable,
                        "title library is not available for rootFolderId validation",
                    )
                })?;
            let root = library
                .roots
                .iter()
                .find(|root| root.id == root_folder_id)
                .ok_or_else(|| {
                    validation_error(
                        scryer_interface_core::refusal::InterfaceReason::RootFolderLibraryMismatch,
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
pub(crate) async fn switched_off_profiles_for_add(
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
