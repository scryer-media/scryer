//! Mapping between the public-list use cases and their GraphQL types.

use std::collections::BTreeMap;

use graphql_turbo::MaybeUndefined;
use graphql_turbo::resolver_utils::EnumType;
use scryer_application::AppError;
use scryer_application::lists::catalog::{
    ListProviderGroup, ListProviderManifest, ListProviderNote, ListProviderTile, ListSourceParam,
    ListUrlPattern, facet_of,
};
use scryer_application::lists::refusal::{ListReason, refused, refused_with_facts};
use scryer_application::lists::{
    ListExclusionView, ListMembershipPage, ListPreview, ListPreviewItem, ListProviderSettingField,
    ListProviderSettings, ListSourceDraft, MemberListPolicy, NewListExclusionInput,
    PublicListInput, PublicListPatch, TitleListMembership,
};
use scryer_domain::{
    ExternalId, ListCounts, ListExclusionScope, ListFilter, ListMembership, ListRoute,
    ListSubscription, ListSyncRun, ListSyncStatus, MediaRequestOrigin,
};

use super::*;

fn count(value: u64) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

fn facets(values: &[MediaFacet]) -> Vec<MediaFacetValue> {
    values
        .iter()
        .cloned()
        .map(MediaFacetValue::from_domain)
        .collect()
}

fn params_payload(params: &BTreeMap<String, String>) -> Vec<ListParamPayload> {
    params
        .iter()
        .map(|(key, value)| ListParamPayload {
            key: key.clone(),
            value: value.clone(),
        })
        .collect()
}

fn params_from_input(params: Vec<ListParamInput>) -> BTreeMap<String, String> {
    params
        .into_iter()
        .map(|param| (param.key.trim().to_string(), param.value))
        .filter(|(key, _)| !key.is_empty())
        .collect()
}

fn id_or_none(value: Option<ID>) -> Option<String> {
    value
        .map(|id| id.to_string().trim().to_string())
        .filter(|id| !id.is_empty())
}

fn cap_from_input(value: i32) -> Result<u32, AppError> {
    u32::try_from(value).map_err(|_| {
        refused(
            ListReason::SyncCapInvalid,
            "maxPerSync must not be negative",
        )
    })
}

/// A media request's origin. A personal list is named by kind only, so every
/// viewer sees the same projection.
pub fn from_media_request_origin(
    origin: &MediaRequestOrigin,
    public_list_name: Option<String>,
) -> MediaRequestOriginPayload {
    match origin {
        MediaRequestOrigin::Manual => MediaRequestOriginPayload {
            kind: MediaRequestOriginKindValue::Manual,
            public_subscription_id: None,
            public_list_name: None,
        },
        MediaRequestOrigin::PublicList { subscription_id } => MediaRequestOriginPayload {
            kind: MediaRequestOriginKindValue::PublicList,
            public_subscription_id: Some(subscription_id.clone().into()),
            public_list_name,
        },
        MediaRequestOrigin::PersonalList { .. } => MediaRequestOriginPayload {
            kind: MediaRequestOriginKindValue::PersonalList,
            public_subscription_id: None,
            public_list_name: None,
        },
    }
}

fn from_tile(tile: ListProviderTile) -> ListProviderTilePayload {
    ListProviderTilePayload {
        bg: tile.bg,
        ink: tile.ink,
        abbr: tile.abbr,
    }
}

fn from_source_param(param: ListSourceParam) -> ListSourceParamPayload {
    ListSourceParamPayload {
        key: param.key,
        label: param.label,
        param_type: ListSourceParamTypeValue::from_domain(param.param_type),
        options: param.options,
        required: param.required,
    }
}

fn from_group(group: ListProviderGroup) -> ListProviderGroupPayload {
    ListProviderGroupPayload {
        label: group.label,
        auth_badge: ListAuthBadgeValue::from_domain(group.auth_badge),
        items: group
            .items
            .into_iter()
            .map(|item| ListProviderItemPayload {
                id: item.id,
                name: item.name,
                description: item.description,
                kinds: item
                    .kinds
                    .into_iter()
                    .map(|kind| MediaFacetValue::from_domain(facet_of(kind)))
                    .collect(),
                source_type: item.source_type,
                params: item.params.into_iter().map(from_source_param).collect(),
                personal: item.personal,
                default_interval_seconds: i32::try_from(item.default_interval_seconds)
                    .unwrap_or(i32::MAX),
            })
            .collect(),
    }
}

fn from_note(note: ListProviderNote) -> ListProviderNotePayload {
    ListProviderNotePayload {
        tone: ListNoteToneValue::from_domain(note.tone),
        text_key: note.text_key,
    }
}

fn from_url_pattern(pattern: ListUrlPattern) -> ListUrlPatternPayload {
    ListUrlPatternPayload {
        pattern: pattern.pattern,
        source_type: pattern.source_type,
        captures: pattern
            .captures
            .into_iter()
            .map(|capture| ListUrlPatternCapturePayload {
                group: capture.group,
                param: capture.param,
            })
            .collect(),
    }
}

pub fn from_list_provider(manifest: ListProviderManifest) -> ListProviderPayload {
    ListProviderPayload {
        provider_type: manifest.provider_type,
        name: manifest.name,
        summary: manifest.summary,
        blurb: manifest.blurb,
        tile: manifest.tile.map(from_tile),
        coverage: facets(&manifest.coverage),
        groups: manifest.groups.into_iter().map(from_group).collect(),
        notes: manifest.notes.into_iter().map(from_note).collect(),
        url_patterns: manifest
            .url_patterns
            .into_iter()
            .map(from_url_pattern)
            .collect(),
        config_fields: manifest
            .config_fields
            .into_iter()
            .map(|field| ListProviderSettingFieldPayload {
                value: None,
                ..from_list_provider_setting_field(field)
            })
            .collect(),
        member_key: manifest.member_key.map(|key| ListMemberKeyPayload {
            label: key.label,
            help_text: key.help_text,
            help_url: key.help_url,
            approval: key.approval,
        }),
    }
}

fn from_list_provider_setting_field(
    field: ListProviderSettingField,
) -> ListProviderSettingFieldPayload {
    ListProviderSettingFieldPayload {
        key: field.key,
        label: field.label,
        help_text: field.help_text,
        field_type: PluginConfigFieldTypeValue::from_domain(field.field_type),
        required: field.required,
        secret: field.secret,
        is_set: field.is_set,
        value: if field.secret { None } else { field.value },
        options: field
            .options
            .into_iter()
            .map(|option| PluginConfigFieldOptionPayload {
                value: option.value,
                label: option.label,
                config_overrides: option
                    .config_overrides
                    .into_iter()
                    .map(|(key, value)| PluginConfigFieldOverridePayload { key, value })
                    .collect(),
            })
            .collect(),
    }
}

pub fn from_list_provider_settings(settings: ListProviderSettings) -> ListProviderSettingsPayload {
    ListProviderSettingsPayload {
        provider_type: settings.provider_type,
        fields: settings
            .fields
            .into_iter()
            .map(from_list_provider_setting_field)
            .collect(),
    }
}

/// Setting changes keyed by setting key. A later change to the same key
/// wins; a blank key is dropped.
pub fn list_provider_setting_changes_from_input(
    changes: Vec<ListProviderSettingChangeInput>,
) -> BTreeMap<String, Option<String>> {
    changes
        .into_iter()
        .map(|change| (change.key.trim().to_string(), change.value))
        .filter(|(key, _)| !key.is_empty())
        .collect()
}

pub fn from_title_list_membership(membership: TitleListMembership) -> TitleListMembershipPayload {
    TitleListMembershipPayload {
        subscription_id: membership.subscription_id.into(),
        name: membership.name,
        state: ListMembershipStateValue::from_domain(membership.state),
        added_by_list: membership.added_by_list,
        left_at: membership.left_at,
    }
}

fn from_route(route: ListRoute) -> ListRoutePayload {
    ListRoutePayload {
        kind: MediaFacetValue::from_domain(route.kind),
        library_id: route.library_id.into(),
        quality_profile_id: route.quality_profile_id.map(Into::into),
        root_folder_id: route.root_folder_id.map(Into::into),
        monitor_type: route.monitor_type,
        min_availability: route.min_availability,
        use_season_folders: route.use_season_folders,
        release_numbering: route.release_numbering,
        tags: route.tags,
        required_audio_languages: route.required_audio_languages,
        preferred_audio_languages: route.preferred_audio_languages,
    }
}

fn route_from_input(input: ListRouteInput) -> Result<ListRoute, AppError> {
    let library_id = input.library_id.to_string().trim().to_string();
    if library_id.is_empty() {
        return Err(refused(
            ListReason::RouteLibraryRequired,
            "a list route needs a library",
        ));
    }
    let (required_audio_languages, preferred_audio_languages) =
        scryer_application::validated_title_audio_overrides(
            input.required_audio_languages,
            input.preferred_audio_languages,
        )
        .map_err(|error| {
            // The rejected code travels on as the settings refusal's fact.
            refused_with_facts(
                ListReason::RouteAudioLanguageUnknown,
                "a list route names an audio language Scryer does not know",
                error.refusal_facts().to_vec(),
            )
        })?;
    Ok(ListRoute {
        kind: input.kind.into_domain(),
        library_id,
        quality_profile_id: id_or_none(input.quality_profile_id),
        root_folder_id: id_or_none(input.root_folder_id),
        monitor_type: input.monitor_type.trim().to_string(),
        min_availability: input.min_availability,
        use_season_folders: input.use_season_folders,
        release_numbering: input.release_numbering,
        tags: input.tags,
        required_audio_languages,
        preferred_audio_languages,
    })
}

/// The one-value list naming an option, spelled as the schema spells the enum.
fn option_name<T: EnumType>(option: T) -> Vec<String> {
    vec![option.name().to_owned()]
}

/// The option a value names; `None` for a value the schema enum does not have.
fn option_named<T: EnumType>(name: &str) -> Option<T> {
    T::NAMES
        .iter()
        .zip(T::VALUES)
        .find(|(option, _)| **option == name)
        .map(|(_, value)| *value)
}

fn from_filter(filter: ListFilter) -> ListFilterPayload {
    let empty = |kind| ListFilterPayload {
        facet: None,
        match_any: false,
        minimums: Vec::new(),
        unresolved_labels: Vec::new(),
        kind,
        scale: None,
        value: None,
        from: None,
        to: None,
        values: Vec::new(),
    };
    match filter {
        ListFilter::MonitorSpecials { facet, enabled } => ListFilterPayload {
            facet: Some(MediaFacetValue::from_domain(facet)),
            values: vec![enabled.to_string()],
            ..empty(ListFilterKindValue::MonitorSpecials)
        },
        ListFilter::FillerPolicy { facet, skip } => ListFilterPayload {
            facet: Some(MediaFacetValue::from_domain(facet)),
            values: option_name(if skip {
                FillerPolicyValue::SkipFiller
            } else {
                FillerPolicyValue::DownloadAll
            }),
            ..empty(ListFilterKindValue::FillerPolicy)
        },
        ListFilter::RecapPolicy { facet, skip } => ListFilterPayload {
            facet: Some(MediaFacetValue::from_domain(facet)),
            values: option_name(if skip {
                RecapPolicyValue::SkipRecap
            } else {
                RecapPolicyValue::DownloadAll
            }),
            ..empty(ListFilterKindValue::RecapPolicy)
        },
        ListFilter::Ratings {
            facet,
            match_any,
            minimums,
        } => ListFilterPayload {
            facet: Some(MediaFacetValue::from_domain(facet)),
            match_any,
            minimums: minimums
                .into_iter()
                .map(|minimum| ListRatingMinimumPayload {
                    source: minimum.source,
                    value: minimum.value,
                })
                .collect(),
            ..empty(ListFilterKindValue::Ratings)
        },
        ListFilter::ExcludeCanonicalTags {
            facet,
            keys,
            unresolved_labels,
        } => ListFilterPayload {
            facet: Some(MediaFacetValue::from_domain(facet)),
            values: keys,
            unresolved_labels,
            ..empty(ListFilterKindValue::ExcludeCanonicalTags)
        },
        ListFilter::ExcludeAdult { facet } => ListFilterPayload {
            facet: Some(MediaFacetValue::from_domain(facet)),
            ..empty(ListFilterKindValue::ExcludeAdult)
        },
        ListFilter::RatingAtLeast { scale, value } => ListFilterPayload {
            scale: Some(scale),
            value: Some(value),
            ..empty(ListFilterKindValue::RatingAtLeast)
        },
        ListFilter::ReleaseYear { from, to } => ListFilterPayload {
            from,
            to,
            ..empty(ListFilterKindValue::ReleaseYear)
        },
        ListFilter::ExcludeGenres { genres } => ListFilterPayload {
            values: genres,
            ..empty(ListFilterKindValue::ExcludeGenres)
        },
        ListFilter::Format { formats } => ListFilterPayload {
            values: formats,
            ..empty(ListFilterKindValue::Format)
        },
        ListFilter::Language { languages } => ListFilterPayload {
            values: languages,
            ..empty(ListFilterKindValue::Language)
        },
        ListFilter::SkipOnMyStreamingServices => {
            empty(ListFilterKindValue::SkipOnMyStreamingServices)
        }
        ListFilter::ReleasedOnly => empty(ListFilterKindValue::ReleasedOnly),
        ListFilter::DirectorCreditsOnly => empty(ListFilterKindValue::DirectorCreditsOnly),
        ListFilter::NotSequelWithoutBase => empty(ListFilterKindValue::NotSequelWithoutBase),
    }
}

fn filter_from_input(input: ListFilterInput) -> Result<ListFilter, AppError> {
    let values = || {
        input
            .values
            .iter()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>()
    };
    Ok(match input.kind {
        ListFilterKindValue::MonitorSpecials
        | ListFilterKindValue::FillerPolicy
        | ListFilterKindValue::RecapPolicy => {
            let facet = input
                .facet
                .ok_or_else(|| {
                    AppError::validation_refused(
                        scryer_interface_core::refusal::InterfaceReason::ListFacetRequired,
                        "episode policies need a facet",
                    )
                })?
                .into_domain();
            let selected = values();
            let definition = scryer_application::facet_definition(&facet);
            if selected.len() != 1 || !definition.has_episodes {
                return Err(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ListEpisodePolicyInvalid,
                    "episode policies need one value and a series or anime facet",
                ));
            }
            let choice = selected[0].as_str();
            let policy = match input.kind {
                ListFilterKindValue::MonitorSpecials => choice
                    .parse()
                    .ok()
                    .map(|enabled| ListFilter::MonitorSpecials { facet, enabled }),
                ListFilterKindValue::FillerPolicy if definition.has_filler_policies => {
                    option_named(choice).map(|policy| ListFilter::FillerPolicy {
                        facet,
                        skip: match policy {
                            FillerPolicyValue::SkipFiller => true,
                            FillerPolicyValue::DownloadAll => false,
                        },
                    })
                }
                ListFilterKindValue::RecapPolicy if definition.has_filler_policies => {
                    option_named(choice).map(|policy| ListFilter::RecapPolicy {
                        facet,
                        skip: match policy {
                            RecapPolicyValue::SkipRecap => true,
                            RecapPolicyValue::DownloadAll => false,
                        },
                    })
                }
                _ => None,
            };
            policy.ok_or_else(|| {
                AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ListEpisodePolicyInvalid,
                    "invalid episode policy for this facet",
                )
            })?
        }
        ListFilterKindValue::Ratings => {
            let facet = input
                .facet
                .ok_or_else(|| {
                    AppError::validation_refused(
                        scryer_interface_core::refusal::InterfaceReason::ListFacetRequired,
                        "ratings need a facet",
                    )
                })?
                .into_domain();
            if input.minimums.len() > 32 {
                return Err(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ListRatingLimitExceeded,
                    "too many rating minimums",
                ));
            }
            let minimums = input
                .minimums
                .into_iter()
                .map(|minimum| {
                    let (source, scale) =
                        scryer_application::lists::evaluate::rating_source(&minimum.source)
                            .ok_or_else(|| {
                                AppError::validation_refused(scryer_interface_core::refusal::InterfaceReason::ListRatingSourceUnsupported,"unsupported rating source")
                            })?;
                    if !minimum.value.is_finite() || !(0.0..=scale).contains(&minimum.value) {
                        return Err(AppError::validation_refused(scryer_interface_core::refusal::InterfaceReason::ListRatingOutOfRange,
                            "rating minimum is outside its source scale",
                        ));
                    }
                    Ok(scryer_domain::ListRatingMinimum {
                        source: source.into(),
                        value: minimum.value,
                    })
                })
                .collect::<Result<Vec<_>, AppError>>()?;
            ListFilter::Ratings {
                facet,
                match_any: input.match_any,
                minimums,
            }
        }
        ListFilterKindValue::ExcludeCanonicalTags => {
            let keys = values();
            if keys.len() > 10_000
                || keys.iter().any(|key| {
                    key.len() > 256
                        || !(key.starts_with("canonical:genre:")
                            || key.starts_with("canonical:theme:"))
                })
                || input.unresolved_labels.len() > 10_000
                || input
                    .unresolved_labels
                    .iter()
                    .any(|label| label.len() > 256)
            {
                return Err(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ListExclusionsInvalid,
                    "invalid canonical exclusions",
                ));
            }
            ListFilter::ExcludeCanonicalTags {
                facet: input
                    .facet
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            scryer_interface_core::refusal::InterfaceReason::ListFacetRequired,
                            "canonical exclusions need a facet",
                        )
                    })?
                    .into_domain(),
                keys,
                unresolved_labels: input.unresolved_labels,
            }
        }
        ListFilterKindValue::ExcludeAdult => ListFilter::ExcludeAdult {
            facet: input
                .facet
                .ok_or_else(|| {
                    AppError::validation_refused(
                        scryer_interface_core::refusal::InterfaceReason::ListFacetRequired,
                        "the adult exclusion needs a facet",
                    )
                })?
                .into_domain(),
        },
        ListFilterKindValue::RatingAtLeast => {
            let scale = input
                .scale
                .as_deref()
                .map(str::trim)
                .filter(|scale| !scale.is_empty())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        scryer_interface_core::refusal::InterfaceReason::ListRatingScaleRequired,
                        "a rating filter needs a scale",
                    )
                })?;
            let value = input
                .value
                .filter(|value| value.is_finite())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        scryer_interface_core::refusal::InterfaceReason::ListRatingValueRequired,
                        "a rating filter needs a value",
                    )
                })?;
            ListFilter::RatingAtLeast {
                scale: scale.to_string(),
                value,
            }
        }
        ListFilterKindValue::ReleaseYear => ListFilter::ReleaseYear {
            from: input.from,
            to: input.to,
        },
        ListFilterKindValue::ExcludeGenres => ListFilter::ExcludeGenres { genres: values() },
        ListFilterKindValue::Format => ListFilter::Format { formats: values() },
        ListFilterKindValue::Language => ListFilter::Language {
            languages: values()
                .into_iter()
                .map(|language| {
                    scryer_application::normalize_search_language_code(&language).ok_or_else(|| {
                        AppError::validation_refused(
                            scryer_interface_core::refusal::InterfaceReason::ListLanguageUnsupported,
                            "unsupported original language",
                        )
                    })
                })
                .collect::<Result<Vec<_>, _>>()?,
        },
        ListFilterKindValue::SkipOnMyStreamingServices => ListFilter::SkipOnMyStreamingServices,
        ListFilterKindValue::ReleasedOnly => ListFilter::ReleasedOnly,
        ListFilterKindValue::DirectorCreditsOnly => ListFilter::DirectorCreditsOnly,
        ListFilterKindValue::NotSequelWithoutBase => ListFilter::NotSequelWithoutBase,
    })
}

fn routes_from_input(routes: Vec<ListRouteInput>) -> Result<Vec<ListRoute>, AppError> {
    routes.into_iter().map(route_from_input).collect()
}

pub fn filters_from_input(filters: Vec<ListFilterInput>) -> Result<Vec<ListFilter>, AppError> {
    filters.into_iter().map(filter_from_input).collect()
}

#[cfg(test)]
mod episode_policy_tests {
    use super::*;

    #[test]
    fn list_episode_policy_transport_round_trips_and_rejects_invalid_facets() {
        for filter in [
            ListFilter::MonitorSpecials {
                facet: MediaFacet::Series,
                enabled: false,
            },
            ListFilter::MonitorSpecials {
                facet: MediaFacet::Anime,
                enabled: true,
            },
            ListFilter::FillerPolicy {
                facet: MediaFacet::Anime,
                skip: true,
            },
            ListFilter::RecapPolicy {
                facet: MediaFacet::Anime,
                skip: false,
            },
        ] {
            let payload = from_filter(filter.clone());
            let input = ListFilterInput {
                facet: payload.facet,
                kind: payload.kind,
                values: payload.values,
                match_any: false,
                minimums: vec![],
                unresolved_labels: vec![],
                scale: None,
                value: None,
                from: None,
                to: None,
            };
            assert_eq!(filter_from_input(input.clone()).unwrap(), filter);
            assert!(
                filter_from_input(ListFilterInput {
                    facet: Some(MediaFacetValue::Movie),
                    ..input.clone()
                })
                .is_err()
            );
            if matches!(
                filter,
                ListFilter::FillerPolicy { .. } | ListFilter::RecapPolicy { .. }
            ) {
                assert!(
                    filter_from_input(ListFilterInput {
                        facet: Some(MediaFacetValue::Series),
                        ..input
                    })
                    .is_err()
                );
            }
        }
    }

    #[test]
    fn episode_policy_values_keep_their_wire_names_and_refuse_unknown_ones() {
        let policy = |kind, value: &str| {
            filter_from_input(ListFilterInput {
                facet: Some(MediaFacetValue::Anime),
                kind,
                values: vec![value.to_string()],
                match_any: false,
                minimums: vec![],
                unresolved_labels: vec![],
                scale: None,
                value: None,
                from: None,
                to: None,
            })
        };
        for (kind, value) in [
            (ListFilterKindValue::FillerPolicy, "SKIP_FILLER"),
            (ListFilterKindValue::FillerPolicy, "DOWNLOAD_ALL"),
            (ListFilterKindValue::RecapPolicy, "SKIP_RECAP"),
            (ListFilterKindValue::RecapPolicy, "DOWNLOAD_ALL"),
        ] {
            let filter = policy(kind, value).expect("a policy value");
            assert_eq!(from_filter(filter).values, [value]);
        }
        for (kind, value) in [
            (ListFilterKindValue::FillerPolicy, "SKIP_RECAP"),
            (ListFilterKindValue::FillerPolicy, "skip_filler"),
            (ListFilterKindValue::RecapPolicy, "SKIP_FILLER"),
            (ListFilterKindValue::MonitorSpecials, "yes"),
        ] {
            assert_eq!(
                policy(kind, value).unwrap_err().validation_reason(),
                Some(
                    scryer_interface_core::refusal::InterfaceReason::ListEpisodePolicyInvalid
                        .code()
                ),
                "{value}"
            );
        }
    }

    #[test]
    fn a_route_with_an_unknown_audio_language_names_the_rejected_code() {
        let error = route_from_input(ListRouteInput {
            kind: MediaFacetValue::Movie,
            library_id: graphql_turbo::ID::from("library-movie"),
            quality_profile_id: None,
            root_folder_id: None,
            monitor_type: String::new(),
            min_availability: None,
            use_season_folders: None,
            release_numbering: None,
            tags: vec![],
            required_audio_languages: None,
            preferred_audio_languages: Some(vec!["en".to_string(), " @@ ".to_string()]),
        })
        .expect_err("an unknown code is refused");
        assert_eq!(
            error.validation_reason(),
            Some(ListReason::RouteAudioLanguageUnknown.code())
        );
        assert_eq!(
            error.refusal_facts(),
            &[scryer_application::RefusalFact::new(
                scryer_application::error_reasons::settings::AUDIO_LANGUAGE_FACT,
                "@@",
            )]
        );
    }

    #[test]
    fn list_adult_exclusion_transport_round_trips_and_needs_a_facet() {
        for facet in [MediaFacet::Anime, MediaFacet::Series, MediaFacet::Movie] {
            let filter = ListFilter::ExcludeAdult { facet };
            let payload = from_filter(filter.clone());
            assert!(payload.kind == ListFilterKindValue::ExcludeAdult);
            assert!(payload.values.is_empty());
            let input = ListFilterInput {
                facet: payload.facet,
                kind: payload.kind,
                values: payload.values,
                match_any: false,
                minimums: vec![],
                unresolved_labels: vec![],
                scale: None,
                value: None,
                from: None,
                to: None,
            };
            assert_eq!(filter_from_input(input.clone()).unwrap(), filter);
            assert!(
                filter_from_input(ListFilterInput {
                    facet: None,
                    ..input
                })
                .is_err()
            );
        }
        // The stored form is the tagged filter, so a saved list reads back.
        let stored = serde_json::to_value(ListFilter::ExcludeAdult {
            facet: MediaFacet::Anime,
        })
        .unwrap();
        assert_eq!(stored["filter"], "exclude_adult");
        assert_eq!(
            serde_json::from_value::<ListFilter>(stored).unwrap(),
            ListFilter::ExcludeAdult {
                facet: MediaFacet::Anime
            }
        );
    }
}

fn from_sync_status(sync: ListSyncStatus) -> ListSyncStatusPayload {
    ListSyncStatusPayload {
        state: ListSyncStateValue::from_domain(sync.state),
        last_at: sync.last_at,
        next_at: sync.next_at,
        error_message: sync.error_message,
        error_at: sync.error_at,
        paused_until: sync.paused_until,
    }
}

fn from_counts(counts: ListCounts) -> ListCountsPayload {
    ListCountsPayload {
        total: count(counts.total),
        in_library: count(counts.in_library),
        added: count(counts.added),
        requested: count(counts.requested),
        held: count(counts.held),
        filtered: count(counts.filtered),
        excluded: count(counts.excluded),
        unresolved: count(counts.unresolved),
    }
}

/// A public subscription as the use case already redacted it for the viewer.
pub fn from_list_subscription(subscription: ListSubscription) -> ListSubscriptionPayload {
    ListSubscriptionPayload {
        id: subscription.id.into(),
        scope: ListScopeValue::from_domain(subscription.scope),
        name: subscription.name,
        provider_url: subscription.provider_url,
        source: ListSourcePayload {
            params: params_payload(&subscription.source.params),
            provider: subscription.source.provider,
            source_type: subscription.source.source_type,
        },
        kinds: facets(&subscription.kinds),
        enabled: subscription.enabled,
        mode: ListModeValue::from_domain(subscription.mode),
        routes: subscription.routes.into_iter().map(from_route).collect(),
        filters: subscription.filters.into_iter().map(from_filter).collect(),
        max_per_sync: subscription
            .max_per_sync
            .map(|cap| i32::try_from(cap).unwrap_or(i32::MAX)),
        on_leave: ListOnLeaveValue::from_domain(subscription.on_leave),
        interval_seconds: i32::try_from(subscription.interval_seconds).unwrap_or(i32::MAX),
        sync: from_sync_status(subscription.sync),
        counts: from_counts(subscription.counts),
        created_at: subscription.created_at,
        updated_at: subscription.updated_at,
        account_id: subscription.credential_id.map(Into::into),
    }
}

fn from_membership(row: ListMembership) -> ListMembershipPayload {
    ListMembershipPayload {
        series_movie_link_id: row
            .series_movie
            .and_then(|target| target.link_id)
            .map(Into::into),
        item_key: row.item_key,
        rank: row.rank.map(|rank| i32::try_from(rank).unwrap_or(i32::MAX)),
        season: row.season,
        kind: MediaFacetValue::from_domain(row.kind),
        state: ListMembershipStateValue::from_domain(row.state),
        state_reason: row.state_reason,
        display_title: row.display_title,
        year: row.year,
        smg_title_id: row.smg_title_id,
        external_ids: row
            .external_ids
            .into_iter()
            .map(|id| ExternalIdPayload {
                source: id.source,
                kind: id.kind,
                value: id.value,
            })
            .collect(),
        title_id: row.title_id.map(Into::into),
        request_id: row.request_id.map(Into::into),
        added_by_list: row.added_by_list,
        first_seen_at: row.first_seen_at,
        last_seen_at: row.last_seen_at,
    }
}

pub fn from_list_membership_page(page: ListMembershipPage) -> ListMembershipPagePayload {
    ListMembershipPagePayload {
        total_count: count(page.total_count),
        items: page.items.into_iter().map(from_membership).collect(),
    }
}

pub fn from_list_sync_run(run: ListSyncRun) -> ListSyncRunPayload {
    ListSyncRunPayload {
        id: run.id.into(),
        started_at: run.started_at,
        finished_at: run.finished_at,
        outcome: ListSyncRunOutcomeValue::from_domain(run.outcome),
        counts: from_counts(run.counts),
        error_message: run.error_message,
    }
}

fn from_preview_item(item: ListPreviewItem) -> ListPreviewItemPayload {
    let facts = item.facts.unwrap_or_default();
    ListPreviewItemPayload {
        canonical_smg_id: item.canonical_smg_id,
        series_movie_parent_smg_id: item
            .series_movie
            .as_ref()
            .map(|target| target.parent_smg_id),
        external_ratings: facts
            .ratings
            .into_iter()
            .map(|rating| crate::types::DiscoveryExternalRatingPayload {
                source: rating.source,
                value: rating.value,
                score: rating.score,
                normalized: rating.normalized,
                votes: rating.votes,
                url: rating.url,
            })
            .collect(),
        genres_and_themes: facts.canonical_names,
        original_language: facts.original_language,
        release_date: facts.release_date.map(Date),
        display_title: item.display_title.unwrap_or_else(|| item.item_key.clone()),
        item_key: item.item_key,
        year: item.year,
        kind: item.kind.map(MediaFacetValue::from_domain),
        poster_url: item.poster_url.map(preview_poster_url),
    }
}

/// A previewed title's poster is loaded by the browser from where it is
/// published, at the size a poster is shown rather than the original.
fn preview_poster_url(url: String) -> String {
    scryer_application::image_upstream_variant_url(&url, ImageProxyKind::Poster, "w250")
        .unwrap_or(url)
}

pub fn from_list_preview(preview: ListPreview) -> ListPreviewPayload {
    ListPreviewPayload {
        recognized: preview.recognized,
        params: params_payload(&preview.params),
        provider: preview.provider,
        source_type: preview.source_type,
        name: preview.name,
        kinds: facets(&preview.kinds),
        total: count(preview.total),
        in_library: count(preview.in_library),
        filtered: count(preview.filtered),
        excluded: count(preview.excluded),
        unresolved: count(preview.unresolved),
        would_add: preview
            .would_add
            .into_iter()
            .map(from_preview_item)
            .collect(),
    }
}

pub fn from_list_exclusion(view: ListExclusionView) -> ListExclusionPayload {
    let exclusion = view.exclusion;
    ListExclusionPayload {
        id: exclusion.id.into(),
        kind: MediaFacetValue::from_domain(exclusion.kind),
        external_ids: exclusion
            .external_ids
            .into_iter()
            .map(|id| ExternalIdPayload {
                source: id.source,
                kind: id.kind,
                value: id.value,
            })
            .collect(),
        display_title: exclusion.display_title,
        year: exclusion.year,
        scope: ListExclusionScopeValue::from_domain(&exclusion.scope),
        subscription_id: exclusion
            .scope
            .subscription_id()
            .map(|id| id.to_string().into()),
        subscription_name: view.subscription_name,
        created_at: exclusion.created_at,
    }
}

pub fn from_member_list_policy(entry: MemberListPolicy) -> MemberListPolicyPayload {
    MemberListPolicyPayload {
        user: ListMemberPayload {
            id: entry.user.id.into(),
            username: entry.user.username,
        },
        policy: ListPolicyValue::from_domain(entry.policy),
        list_requests_last_30d: count(entry.list_requests_last_30d),
    }
}

pub fn list_source_draft_from_input(input: ListSourceInput) -> ListSourceDraft {
    ListSourceDraft {
        preview_filters: Vec::new(),
        preview_kinds: None,
        preview_max_per_sync: None,
        credential_id: input.credential_id.map(|id| id.to_string()),
        provider: input.provider,
        source_type: input.source_type,
        params: params_from_input(input.params),
        url: input.url,
    }
}

/// A public follow. A personal scope is refused here: personal lists are
/// followed through the member's own surface.
pub fn public_list_input_from_input(
    input: SubscribeListInput,
) -> Result<PublicListInput, AppError> {
    if input.scope != ListScopeValue::Public {
        return Err(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::ListNotPublic,
            "only public lists can be followed here",
        ));
    }
    Ok(PublicListInput {
        provider: input.provider,
        source_type: input.source_type,
        params: params_from_input(input.params),
        url: input.url,
        name: input.name,
        kinds: input.kinds.map(|kinds| {
            kinds
                .into_iter()
                .map(MediaFacetValue::into_domain)
                .collect()
        }),
        mode: input.mode.into_domain(),
        routes: routes_from_input(input.routes)?,
        filters: filters_from_input(input.filters)?,
        max_per_sync: input.max_per_sync.map(cap_from_input).transpose()?,
        on_leave: input.on_leave.into_domain(),
    })
}

pub fn public_list_patch_from_input(
    input: UpdateListSubscriptionInput,
) -> Result<PublicListPatch, AppError> {
    let max_per_sync = match input.max_per_sync {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(cap) => Some(Some(cap_from_input(cap)?)),
    };
    Ok(PublicListPatch {
        name: input.name,
        kinds: input.kinds.map(|kinds| {
            kinds
                .into_iter()
                .map(MediaFacetValue::into_domain)
                .collect()
        }),
        mode: input.mode.map(ListModeValue::into_domain),
        routes: input.routes.map(routes_from_input).transpose()?,
        filters: input.filters.map(filters_from_input).transpose()?,
        max_per_sync,
        on_leave: input.on_leave.map(ListOnLeaveValue::into_domain),
    })
}

pub fn list_exclusion_input_from_input(
    input: AddListExclusionInput,
) -> Result<NewListExclusionInput, AppError> {
    let scope = match input.scope {
        ListExclusionScopeValue::AllLists => ListExclusionScope::AllLists,
        ListExclusionScopeValue::List => ListExclusionScope::List {
            subscription_id: id_or_none(input.subscription_id).ok_or_else(|| {
                AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ListExclusionTargetRequired,
                    "a list exclusion needs its list",
                )
            })?,
        },
    };
    Ok(NewListExclusionInput {
        kind: input.kind.into_domain(),
        external_ids: input
            .external_ids
            .into_iter()
            .map(|id| ExternalId {
                source: id.source,
                kind: id.kind,
                value: id.value,
            })
            .collect(),
        display_title: input.display_title,
        year: input.year,
        scope,
    })
}

#[cfg(test)]
#[path = "lists_tests.rs"]
mod tests;
