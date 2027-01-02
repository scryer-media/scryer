use super::*;

pub fn from_discovery_sync_status(status: DiscoverySyncStatus) -> DiscoverySyncStatusPayload {
    DiscoverySyncStatusPayload {
        state: from_discovery_sync_state(status.state),
        pending_context_change_count: Long(status.pending_context_change_count),
    }
}

pub fn from_discovery_sync_state(state: DiscoverySyncStateRecord) -> DiscoverySyncStatePayload {
    DiscoverySyncStatePayload {
        last_success_generation_id: state.last_success_generation_id.map(ID::from),
        last_public_feed_generation_id: state.last_public_feed_generation_id.map(ID::from),
        last_context_snapshot_completed_at: state.last_context_snapshot_completed_at,
        last_incremental_reload_completed_at: state.last_incremental_reload_completed_at,
        last_public_feed_completed_at: state.last_public_feed_completed_at,
        next_context_snapshot_eligible_at: state.next_context_snapshot_eligible_at,
        next_incremental_reload_eligible_at: state.next_incremental_reload_eligible_at,
        next_public_feed_eligible_at: state.next_public_feed_eligible_at,
        updated_at: state.updated_at,
    }
}

const DISCOVERY_HOME_MAX_SECTION_LIMIT: i32 = 100;

fn discovery_home_canonical_tag_keys(
    field_name: &str,
    keys: Option<Vec<String>>,
) -> scryer_application::AppResult<Vec<String>> {
    let keys = keys.unwrap_or_default();
    if keys.iter().any(|key| key.trim().is_empty()) {
        return Err(scryer_application::AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::DiscoveryFilterBlank,
            format!("discovery home {field_name} entries must not be blank"),
        ));
    }
    Ok(keys)
}

fn discovery_home_section_limit(
    field_name: &str,
    value: Option<i32>,
) -> scryer_application::AppResult<usize> {
    match value {
        Some(value) if !(1..=DISCOVERY_HOME_MAX_SECTION_LIMIT).contains(&value) => {
            Err(scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::DiscoveryLimitInvalid,
                format!(
                    "discovery {field_name} must be between 1 and {DISCOVERY_HOME_MAX_SECTION_LIMIT}"
                ),
            ))
        }
        Some(value) => Ok(value as usize),
        None => Ok(25),
    }
}

pub fn discovery_home_query_from_input(
    input: Option<DiscoveryHomeInput>,
) -> scryer_application::AppResult<DiscoveryHomeQuery> {
    let input = input.unwrap_or_default();
    let limit_per_section =
        discovery_home_section_limit("home limitPerSection", input.limit_per_section)?;
    Ok(DiscoveryHomeQuery {
        include_public: input.include_public.unwrap_or(true),
        include_personalized: input.include_personalized.unwrap_or(true),
        include_unresolved: input.include_unresolved.unwrap_or(false),
        limit_per_section,
        filters: discovery_home_filters_from_input(input.filters)?,
        apply_my_hidden_facets: input.apply_my_hidden_facets.unwrap_or(false),
    })
}

fn discovery_home_filters_from_input(
    filters: Option<DiscoveryHomeFiltersInput>,
) -> scryer_application::AppResult<DiscoveryHomeFilters> {
    let filters = filters.unwrap_or_default();
    let minimum_rating = filters.minimum_rating;
    if minimum_rating.is_some_and(|value| !value.is_finite() || !(0.0..=10.0).contains(&value)) {
        return Err(scryer_application::AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::DiscoveryRatingInvalid,
            "discovery home minimumRating must be a finite value between 0 and 10".to_owned(),
        ));
    }
    if let (Some(minimum_year), Some(maximum_year)) = (filters.minimum_year, filters.maximum_year)
        && minimum_year > maximum_year
    {
        return Err(scryer_application::AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::DiscoveryYearsInvalid,
            "discovery home minimumYear must not exceed maximumYear".to_owned(),
        ));
    }
    let genre_tag_keys = discovery_home_canonical_tag_keys("genreTagKeys", filters.genre_tag_keys)?;
    let theme_tag_keys = discovery_home_canonical_tag_keys("themeTagKeys", filters.theme_tag_keys)?;
    let conditions = discovery_conditions_from_input(
        filters.exclude_genre_tag_keys,
        filters.exclude_theme_tag_keys,
        filters.ratings,
        filters.ratings_match,
        filters.ratings_include_unrated,
        filters.values,
        filters.texts,
        filters.numbers,
    )?;

    Ok(DiscoveryHomeFilters {
        content_types: filters
            .content_types
            .unwrap_or_default()
            .into_iter()
            .map(MediaFacetValue::as_scope_id)
            .map(str::to_owned)
            .collect(),
        genre_tag_keys,
        theme_tag_keys,
        studio_slugs: filters.studio_slugs.unwrap_or_default(),
        minimum_year: filters.minimum_year,
        maximum_year: filters.maximum_year,
        minimum_rating,
        anime_films_as_movies: false,
        leave_out_adult: false,
        conditions,
    })
}

pub fn discovery_value_field(value: DiscoveryValueFieldValue) -> DiscoveryValueField {
    match value {
        DiscoveryValueFieldValue::OriginalLanguage => DiscoveryValueField::OriginalLanguage,
        DiscoveryValueFieldValue::Country => DiscoveryValueField::Country,
        DiscoveryValueFieldValue::AgeRating => DiscoveryValueField::AgeRating,
    }
}

/// The filter builder's conditions, with the catalog's limits and refusals.
#[allow(clippy::too_many_arguments)]
fn discovery_conditions_from_input(
    exclude_genre_tag_keys: Option<Vec<String>>,
    exclude_theme_tag_keys: Option<Vec<String>>,
    ratings: Option<Vec<TitleCatalogRatingConditionInput>>,
    ratings_match: Option<TitleCatalogMatchValue>,
    ratings_include_unrated: Option<bool>,
    values: Option<Vec<DiscoveryValueConditionInput>>,
    texts: Option<Vec<DiscoveryTextConditionInput>>,
    numbers: Option<Vec<DiscoveryNumberConditionInput>>,
) -> scryer_application::AppResult<DiscoveryConditions> {
    use super::condition_inputs::{
        MAX_CONDITIONS_PER_KIND, bounded_values, check_count, comparison, rating_condition,
        text_operator, text_value,
    };
    let numbers = numbers.unwrap_or_default();
    check_count("numbers", &numbers, MAX_CONDITIONS_PER_KIND)?;
    let number_conditions = numbers
        .into_iter()
        .map(|input| {
            Ok(DiscoveryNumberCondition {
                field: match input.field {
                    DiscoveryNumberFieldValue::MinimumAge => DiscoveryNumberField::MinimumAge,
                    DiscoveryNumberFieldValue::CertificationLevel => {
                        DiscoveryNumberField::CertificationLevel
                    }
                },
                comparison: comparison(
                    "number condition",
                    input.operator,
                    input.value,
                    input.maximum,
                    1e6,
                )?,
            })
        })
        .collect::<scryer_application::AppResult<Vec<_>>>()?;
    let ratings = ratings.unwrap_or_default();
    check_count("ratings", &ratings, MAX_CONDITIONS_PER_KIND)?;
    let values = values.unwrap_or_default();
    check_count("values", &values, MAX_CONDITIONS_PER_KIND)?;
    let texts = texts.unwrap_or_default();
    check_count("texts", &texts, MAX_CONDITIONS_PER_KIND)?;

    let mut value_conditions = Vec::with_capacity(values.len());
    for input in values {
        let include = bounded_values(
            "value include",
            input.include.unwrap_or_default(),
            scryer_interface_core::refusal::InterfaceReason::DiscoveryFilterBlank,
        )?;
        let exclude = bounded_values(
            "value exclude",
            input.exclude.unwrap_or_default(),
            scryer_interface_core::refusal::InterfaceReason::DiscoveryFilterBlank,
        )?;
        // Both lists empty keeps every title.
        if include.is_empty() && exclude.is_empty() {
            continue;
        }
        value_conditions.push(DiscoveryValueCondition {
            field: discovery_value_field(input.field),
            include,
            exclude,
        });
    }
    let mut text_conditions = Vec::with_capacity(texts.len());
    for input in texts {
        let (operator, negate) = text_operator(input.operator);
        text_conditions.push(DiscoveryTextCondition {
            field: match input.field {
                DiscoveryTextFieldValue::Title => DiscoveryTextField::Title,
                DiscoveryTextFieldValue::OriginalTitle => DiscoveryTextField::OriginalTitle,
            },
            operator,
            value: text_value(
                &input.value,
                scryer_interface_core::refusal::InterfaceReason::DiscoveryFilterBlank,
            )?,
            negate,
        });
    }
    Ok(DiscoveryConditions {
        exclude_genre_tag_keys: bounded_values(
            "excludeGenreTagKeys",
            exclude_genre_tag_keys.unwrap_or_default(),
            scryer_interface_core::refusal::InterfaceReason::DiscoveryFilterBlank,
        )?,
        exclude_theme_tag_keys: bounded_values(
            "excludeThemeTagKeys",
            exclude_theme_tag_keys.unwrap_or_default(),
            scryer_interface_core::refusal::InterfaceReason::DiscoveryFilterBlank,
        )?,
        ratings: ratings
            .into_iter()
            .map(rating_condition)
            .collect::<Result<_, _>>()?,
        ratings_match_any: ratings_match == Some(TitleCatalogMatchValue::Any),
        ratings_keep_unrated: ratings_include_unrated.unwrap_or(false),
        values: value_conditions,
        texts: text_conditions,
        numbers: number_conditions,
    })
}

pub fn discovery_home_filter_options_query_from_input(
    input: Option<DiscoveryHomeFilterOptionsInput>,
) -> DiscoveryHomeQuery {
    let input = input.unwrap_or_default();
    DiscoveryHomeQuery {
        include_public: input.include_public.unwrap_or(true),
        include_personalized: input.include_personalized.unwrap_or(true),
        include_unresolved: input.include_unresolved.unwrap_or(false),
        filters: DiscoveryHomeFilters {
            content_types: input
                .content_types
                .unwrap_or_default()
                .into_iter()
                .map(MediaFacetValue::as_scope_id)
                .map(str::to_owned)
                .collect(),
            ..DiscoveryHomeFilters::default()
        },
        ..DiscoveryHomeQuery::default()
    }
}

pub fn discovery_items_query_from_input(
    input: Option<DiscoveryItemsInput>,
) -> scryer_application::AppResult<DiscoveryItemsQuery> {
    let input = input.unwrap_or_default();
    let section = match input.section_id {
        Some(section_id) if section_id.trim().is_empty() => {
            return Err(scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::DiscoverySectionBlank,
                "discovery items sectionId must not be blank".to_owned(),
            ));
        }
        Some(section_id) => Some(DiscoverySectionItemsQuery {
            section_id: section_id.trim().to_owned(),
            rail_limit: discovery_home_section_limit(
                "items sectionRailLimit",
                input.section_rail_limit,
            )?,
            filters: discovery_home_filters_from_input(input.home_filters)?,
            sort: input.sort.map_or_default(discovery_section_sort),
            hide_requested: input.hide_requested.unwrap_or(false),
        }),
        None => None,
    };
    Ok(DiscoveryItemsQuery {
        query: input.query,
        target_keys: Vec::new(),
        target_kinds: input.target_kinds.unwrap_or_default(),
        sources: input.sources.unwrap_or_default(),
        relation_types: input.relation_types.unwrap_or_default(),
        relation_subtypes: input.relation_subtypes.unwrap_or_default(),
        genres: input.genres.unwrap_or_default(),
        status_tags: input.status_tags.unwrap_or_default(),
        facet_terms: input.facet_terms.unwrap_or_default(),
        include_owned: input.include_owned.unwrap_or(false),
        include_unresolved: input.include_unresolved.unwrap_or(false),
        include_public: input.include_public.unwrap_or(false),
        apply_my_hidden_facets: input.apply_my_hidden_facets.unwrap_or(false),
        limit: input.limit.map(|value| value.max(1) as usize).unwrap_or(50),
        offset: input.offset.map_or_default(|value| value.max(0) as usize),
        section,
    })
}

fn discovery_section_sort(value: DiscoverySectionSortValue) -> DiscoverySectionSort {
    match value {
        DiscoverySectionSortValue::Relevance => DiscoverySectionSort::Relevance,
        DiscoverySectionSortValue::Popularity => DiscoverySectionSort::Popularity,
        DiscoverySectionSortValue::Rating => DiscoverySectionSort::Rating,
        DiscoverySectionSortValue::ReleaseDate => DiscoverySectionSort::ReleaseDate,
        DiscoverySectionSortValue::Title => DiscoverySectionSort::Title,
    }
}

fn from_discovery_browse_label(label: DiscoveryBrowseLabel) -> DiscoveryBrowseLabelPayload {
    DiscoveryBrowseLabelPayload {
        family: match label.family {
            DiscoveryBrowseLabelFamily::Genre => DiscoveryBrowseLabelFamilyValue::Genre,
            DiscoveryBrowseLabelFamily::Theme => DiscoveryBrowseLabelFamilyValue::Theme,
        },
        label_key: label.label_key,
        section_id: label.section_id,
        title: label.title,
        item_count: Long(label.item_count),
    }
}

pub fn discovery_item_detail_query_from_input(
    input: DiscoveryItemDetailInput,
) -> DiscoveryItemDetailQuery {
    DiscoveryItemDetailQuery {
        target_key: input.target_key,
        include_unresolved: input.include_unresolved.unwrap_or(true),
        look_up_facet: input.look_up_facet.map(|facet| facet.into_domain()),
    }
}

pub fn catalog_discovery_query_from_input(input: CatalogDiscoveryInput) -> CatalogDiscoveryQuery {
    CatalogDiscoveryQuery {
        facet: input.facet.into_domain(),
        library_ids: input
            .library_ids
            .unwrap_or_default()
            .into_iter()
            .map(|id| id.to_string())
            .collect(),
        include_unresolved: input.include_unresolved.unwrap_or(true),
        limit_per_group: input
            .limit_per_group
            .map(|value| value.max(1) as usize)
            .unwrap_or(12),
        max_groups: input
            .max_groups
            .map(|value| value.max(1) as usize)
            .unwrap_or(6),
    }
}

pub fn from_discovery_home(app: &AppUseCase, result: DiscoveryHomeResult) -> DiscoveryHomePayload {
    DiscoveryHomePayload {
        status: from_discovery_sync_status(result.status),
        hero_item: result.hero_item.map(|item| from_discovery_item(app, item)),
        public_sections: result
            .public_sections
            .into_iter()
            .map(|section| from_discovery_section(app, section))
            .collect(),
        personalized_sections: result
            .personalized_sections
            .into_iter()
            .map(|section| from_discovery_section(app, section))
            .collect(),
        complete_collection: result
            .complete_collection
            .map(|section| from_discovery_section(app, section)),
        facets: result
            .facets
            .into_iter()
            .map(from_discovery_facet)
            .collect(),
        browse_labels: result
            .browse_labels
            .into_iter()
            .map(from_discovery_browse_label)
            .collect(),
        can_view_personalized: result.can_view_personalized,
    }
}

pub fn from_discovery_home_cards(
    app: &AppUseCase,
    result: DiscoveryHomeResult,
) -> scryer_application::AppResult<DiscoveryHomeCardsPayload> {
    let hero_item = result
        .hero_item
        .map(|item| from_discovery_home_hero(app, item))
        .transpose()?;
    let public_sections = result
        .public_sections
        .into_iter()
        .map(|section| from_discovery_home_section(app, section))
        .collect::<scryer_application::AppResult<Vec<_>>>()?;
    let personalized_sections = result
        .personalized_sections
        .into_iter()
        .map(|section| from_discovery_home_section(app, section))
        .collect::<scryer_application::AppResult<Vec<_>>>()?;
    let complete_collection = result
        .complete_collection
        .map(|section| from_discovery_home_section(app, section))
        .transpose()?;
    let browse_labels = result
        .browse_labels
        .into_iter()
        .map(from_discovery_browse_label)
        .collect();

    Ok(DiscoveryHomeCardsPayload {
        status: from_discovery_sync_status(result.status),
        hero_item,
        public_sections,
        personalized_sections,
        complete_collection,
        browse_labels,
        can_view_personalized: result.can_view_personalized,
    })
}

pub fn from_discovery_home_filter_options(
    options: DiscoveryHomeFilterOptions,
) -> DiscoveryHomeFilterOptionsPayload {
    DiscoveryHomeFilterOptionsPayload {
        genres: options
            .genres
            .into_iter()
            .map(|option| CanonicalTagFilterOptionPayload {
                key: option.key,
                name: option.name,
            })
            .collect(),
        themes: options
            .themes
            .into_iter()
            .map(|option| CanonicalTagFilterOptionPayload {
                key: option.key,
                name: option.name,
            })
            .collect(),
        studio_slugs: options.studio_slugs,
    }
}

pub fn from_discovery_items_result(
    app: &AppUseCase,
    result: DiscoveryItemsResult,
) -> scryer_application::AppResult<DiscoveryItemsPayload> {
    let generation_ids = result.generation_ids;
    let section = result
        .section
        .map(|section| {
            from_discovery_home_section(app, section).map(|payload| DiscoveryHomeSectionPayload {
                generation_ids: generation_ids.clone(),
                ..payload
            })
        })
        .transpose()?;
    Ok(DiscoveryItemsPayload {
        items: result
            .items
            .into_iter()
            .map(|item| from_discovery_item(app, item))
            .collect(),
        total_count: Long(result.total_count),
        can_view_personalized: result.can_view_personalized,
        section,
    })
}

pub fn from_catalog_discovery(
    app: &AppUseCase,
    result: CatalogDiscoveryResult,
) -> CatalogDiscoveryPayload {
    CatalogDiscoveryPayload {
        can_view_personalized: result.can_view_personalized,
        groups: result
            .groups
            .into_iter()
            .map(|group| from_catalog_discovery_group(app, group))
            .collect(),
    }
}

fn from_catalog_discovery_group(
    app: &AppUseCase,
    group: CatalogDiscoveryGroup,
) -> CatalogDiscoveryGroupPayload {
    CatalogDiscoveryGroupPayload {
        id: group.id,
        kind: from_catalog_discovery_group_kind(group.kind),
        surface: from_catalog_discovery_surface(group.surface),
        label_value: group.label_value,
        label_key: group.label_key,
        total_count: Long(group.total_count),
        items: group
            .items
            .into_iter()
            .map(|item| from_discovery_item(app, item))
            .collect(),
    }
}

fn from_catalog_discovery_group_kind(
    kind: CatalogDiscoveryGroupKind,
) -> CatalogDiscoveryGroupKindValue {
    match kind {
        CatalogDiscoveryGroupKind::PublicTop => CatalogDiscoveryGroupKindValue::PublicTop,
        CatalogDiscoveryGroupKind::PublicSection => CatalogDiscoveryGroupKindValue::PublicSection,
        CatalogDiscoveryGroupKind::GenreAffinity => CatalogDiscoveryGroupKindValue::GenreAffinity,
        CatalogDiscoveryGroupKind::ThemeAffinity => CatalogDiscoveryGroupKindValue::ThemeAffinity,
        CatalogDiscoveryGroupKind::Acclaimed => CatalogDiscoveryGroupKindValue::Acclaimed,
        CatalogDiscoveryGroupKind::CompleteCollection => {
            CatalogDiscoveryGroupKindValue::CompleteCollection
        }
        CatalogDiscoveryGroupKind::Fallback => CatalogDiscoveryGroupKindValue::Fallback,
    }
}

fn from_catalog_discovery_surface(
    surface: CatalogDiscoverySurface,
) -> CatalogDiscoverySurfaceValue {
    match surface {
        CatalogDiscoverySurface::Public => CatalogDiscoverySurfaceValue::Public,
        CatalogDiscoverySurface::Personalized => CatalogDiscoverySurfaceValue::Personalized,
    }
}

pub(super) fn from_discovery_section_seed(
    seed: DiscoverySectionSeed,
) -> DiscoverySectionSeedPayload {
    DiscoverySectionSeedPayload {
        title_id: ID::from(seed.title_id),
        title: seed.title,
        facet: MediaFacetValue::from_domain(seed.facet),
    }
}

/// The typed form of a stored section type, unknown ones left out.
fn discovery_section_kind(section_type: &str) -> Option<DiscoverySectionKindValue> {
    use scryer_application::DiscoverySectionKind as Kind;
    let kind = Kind::parse(section_type)?;
    Some(match kind {
        Kind::TrendingNow => DiscoverySectionKindValue::TrendingNow,
        Kind::PopularRightNow => DiscoverySectionKindValue::PopularRightNow,
        Kind::PopularForYou => DiscoverySectionKindValue::PopularForYou,
        Kind::PopularMovies => DiscoverySectionKindValue::PopularMovies,
        Kind::PopularSeries => DiscoverySectionKindValue::PopularSeries,
        Kind::UpcomingMovies => DiscoverySectionKindValue::UpcomingMovies,
        Kind::UpcomingSeries => DiscoverySectionKindValue::UpcomingSeries,
        Kind::UpcomingNextSeason => DiscoverySectionKindValue::UpcomingNextSeason,
        Kind::HypeFromYourLibrary => DiscoverySectionKindValue::HypeFromYourLibrary,
        Kind::UpcomingYouMayLike => DiscoverySectionKindValue::UpcomingYouMayLike,
        Kind::BecauseOfYourLibrary => DiscoverySectionKindValue::BecauseOfYourLibrary,
        Kind::CompleteTheCollection => DiscoverySectionKindValue::CompleteTheCollection,
        Kind::PopularWithAnimeFans => DiscoverySectionKindValue::PopularWithAnimeFans,
        Kind::AnimeThisWeek => DiscoverySectionKindValue::AnimeThisWeek,
        Kind::AnimeSeasonStandouts => DiscoverySectionKindValue::AnimeSeasonStandouts,
        Kind::MostAnticipatedAnime => DiscoverySectionKindValue::MostAnticipatedAnime,
        Kind::EvergreenPopular => DiscoverySectionKindValue::EvergreenPopular,
        Kind::TopRatedForYou => DiscoverySectionKindValue::TopRatedForYou,
        Kind::NewOnStreaming => DiscoverySectionKindValue::NewOnStreaming,
        Kind::NewOnPhysical => DiscoverySectionKindValue::NewOnPhysical,
        Kind::Curated => DiscoverySectionKindValue::Curated,
        Kind::FromYourWatchlist => DiscoverySectionKindValue::FromYourWatchlist,
        Kind::BecauseYouWatched => DiscoverySectionKindValue::BecauseYouWatched,
        Kind::BecauseYouLikeTag => DiscoverySectionKindValue::BecauseYouLikeTag,
        Kind::BecauseYouLikeGenre => DiscoverySectionKindValue::BecauseYouLikeGenre,
        Kind::TopMoviesThisWeek => DiscoverySectionKindValue::TopMoviesThisWeek,
        Kind::TopSeriesThisWeek => DiscoverySectionKindValue::TopSeriesThisWeek,
        Kind::TopAnimeThisWeek => DiscoverySectionKindValue::TopAnimeThisWeek,
        Kind::TopRated => DiscoverySectionKindValue::TopRated,
        Kind::ForYou => DiscoverySectionKindValue::ForYou,
        Kind::BrowseGenre => DiscoverySectionKindValue::BrowseGenre,
        Kind::BrowseTheme => DiscoverySectionKindValue::BrowseTheme,
        Kind::BrowseAll => DiscoverySectionKindValue::BrowseAll,
        Kind::BecauseYouHave => DiscoverySectionKindValue::BecauseYouHave,
        Kind::MoviesForYou => DiscoverySectionKindValue::MoviesForYou,
        Kind::SeriesForYou => DiscoverySectionKindValue::SeriesForYou,
        Kind::AnimeForYou => DiscoverySectionKindValue::AnimeForYou,
    })
}

#[cfg(test)]
mod section_kind_tests {
    use super::*;

    #[test]
    fn a_section_kind_is_the_stored_type_or_null() {
        for kind in scryer_application::DiscoverySectionKind::ALL {
            let value = discovery_section_kind(kind.as_str()).expect("a known section type");
            assert_eq!(
                graphql_turbo::resolver_utils::enum_value(value),
                graphql_turbo::Value::Enum(graphql_turbo::Name::new(kind.as_str()))
            );
        }
        assert_eq!(discovery_section_kind("SOMETHING_NEWER"), None);
    }
}

pub fn from_discovery_section(
    app: &AppUseCase,
    section: DiscoverySectionResult,
) -> DiscoverySectionPayload {
    DiscoverySectionPayload {
        section_id: section.section_id,
        kind: discovery_section_kind(&section.section_type),
        section_type: section.section_type,
        title: section.title,
        surface: section.surface,
        label_key: section.label_key,
        seed: section.seed.map(from_discovery_section_seed),
        total_count: Long(section.total_count),
        items: section
            .items
            .into_iter()
            .map(|item| from_discovery_item(app, item))
            .collect(),
    }
}

pub(super) fn discovery_home_media_facet(
    value: &str,
    field_name: &str,
) -> scryer_application::AppResult<MediaFacetValue> {
    MediaFacetValue::parse(value).ok_or_else(|| {
        scryer_application::AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::DiscoveryFacetUnsupported,
            format!("discovery home {field_name} must be a supported media facet: {value}"),
        )
    })
}

fn from_discovery_home_section(
    app: &AppUseCase,
    section: DiscoverySectionResult,
) -> scryer_application::AppResult<DiscoveryHomeSectionPayload> {
    let surface = discovery_surface_value(&section.surface)?;
    let items = section
        .items
        .into_iter()
        .map(|item| from_discovery_home_card(app, item))
        .collect::<scryer_application::AppResult<Vec<_>>>()?;

    Ok(DiscoveryHomeSectionPayload {
        section_id: section.section_id,
        kind: discovery_section_kind(&section.section_type),
        section_type: section.section_type,
        title: section.title,
        surface,
        label_key: section.label_key,
        seed: section.seed.map(from_discovery_section_seed),
        total_count: Long(section.total_count),
        items,
        generation_ids: Vec::new(),
    })
}

pub(super) fn discovery_surface_value(
    value: &str,
) -> scryer_application::AppResult<DiscoverySurfaceValue> {
    let surface = match value {
        "public" => DiscoverySurfaceValue::Public,
        "personalized" => DiscoverySurfaceValue::Personalized,
        "mixed" => DiscoverySurfaceValue::Mixed,
        value => {
            return Err(scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::DiscoverySurfaceUnsupported,
                format!("discovery home section has an unsupported surface: {value}"),
            ));
        }
    };
    Ok(surface)
}

fn from_discovery_home_card(
    app: &AppUseCase,
    item: DiscoveryItemRecord,
) -> scryer_application::AppResult<DiscoveryHomeCardPayload> {
    let target_kind = discovery_home_media_facet(&item.target_kind, "card targetKind")?;
    let content_type = discovery_home_media_facet(
        item.content_type
            .as_deref()
            .unwrap_or(item.target_kind.as_str()),
        "card contentType",
    )?;

    let (poster_url, _) = discovery_image_urls(app, &item);
    Ok(DiscoveryHomeCardPayload {
        id: item.id.into(),
        target_key: item.target_key,
        target_kind,
        display_title: item.display_title,
        original_title: item.original_title,
        sort_title: item.sort_title,
        year: item.year,
        poster_url,
        content_type,
        is_adult: item.is_adult,
        owned_in_input: item.owned_in_input,
        top_reason: item.top_reason.map(from_discovery_top_reason),
    })
}

fn from_discovery_home_hero(
    app: &AppUseCase,
    item: DiscoveryItemRecord,
) -> scryer_application::AppResult<DiscoveryHomeHeroPayload> {
    let target_kind = discovery_home_media_facet(&item.target_kind, "hero targetKind")?;
    let content_type = discovery_home_media_facet(
        item.content_type
            .as_deref()
            .unwrap_or(item.target_kind.as_str()),
        "hero contentType",
    )?;

    let (poster_url, background_url) = discovery_image_urls(app, &item);
    Ok(DiscoveryHomeHeroPayload {
        id: item.id.into(),
        target_key: item.target_key,
        target_kind,
        display_title: item.display_title,
        original_title: item.original_title,
        sort_title: item.sort_title,
        year: item.year,
        poster_url,
        background_url,
        overview: item.overview,
        content_type,
        is_adult: item.is_adult,
        rating: item.rating,
        rating_sources: item.rating_sources,
        external_ratings: item
            .external_ratings
            .into_iter()
            .map(|rating| DiscoveryExternalRatingPayload {
                source: rating.source,
                value: rating.value,
                score: rating.score,
                normalized: rating.normalized,
                votes: rating.votes,
                url: rating.url,
            })
            .collect(),
        genre_tags: item
            .canonical_tags
            .into_iter()
            .filter(|tag| tag.category.eq_ignore_ascii_case("genre"))
            .map(|tag| CanonicalMediaTagPayload {
                key: tag.key,
                category: tag.category,
                name: tag.name,
                confidence: tag.confidence,
                sources: tag.sources,
                source_tag_keys: tag.source_tag_keys,
                is_adult: tag.is_adult,
                is_spoiler: tag.is_spoiler,
            })
            .collect(),
        matched_subject_count: item.matched_subject_count,
        owned_in_input: item.owned_in_input,
    })
}

fn discovery_image_urls(
    app: &AppUseCase,
    item: &DiscoveryItemRecord,
) -> (Option<String>, Option<String>) {
    let (owner_type, owner_id) = item
        .resolved_title_id
        .as_deref()
        .map(|title_id| (ImageProxyOwnerType::Title, title_id))
        .unwrap_or((ImageProxyOwnerType::Discovery, item.id.as_str()));
    let poster_source =
        preferred_discovery_poster_source(item.poster_path.as_deref(), item.poster_url.as_deref());
    let poster = app.media_image_url(
        poster_source.as_deref(),
        Some(owner_type),
        Some(owner_id),
        ImageProxyKind::Poster,
        "w250",
    );
    let background = app.media_image_url(
        item.background_url.as_deref(),
        Some(owner_type),
        Some(owner_id),
        ImageProxyKind::Fanart,
        "w1280",
    );
    (poster, background)
}

pub(super) fn preferred_discovery_poster_source(
    poster_path: Option<&str>,
    poster_url: Option<&str>,
) -> Option<String> {
    let tmdb_source = poster_path.and_then(|value| {
        let value = value.trim();
        if value.starts_with("https://image.tmdb.org/")
            || value.starts_with("http://image.tmdb.org/")
        {
            Some(value.to_string())
        } else if value.starts_with('/') && !value.starts_with("//") {
            Some(format!("https://image.tmdb.org/t/p/original{value}"))
        } else {
            None
        }
    });

    tmdb_source.or_else(|| {
        poster_url
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    })
}

pub fn from_discovery_item(app: &AppUseCase, item: DiscoveryItemRecord) -> DiscoveryItemPayload {
    let (poster_url, background_url) = discovery_image_urls(app, &item);
    DiscoveryItemPayload {
        id: item.id.into(),
        target_key: item.target_key,
        target_kind: item.target_kind,
        resolved: item.resolved,
        resolved_title_id: item.resolved_title_id.map(ID::from),
        display_title: item.display_title,
        original_title: item.original_title,
        sort_title: item.sort_title,
        year: item.year,
        poster_url,
        background_url,
        overview: item.overview,
        content_type: item.content_type,
        canonical_tags: item
            .canonical_tags
            .into_iter()
            .map(|tag| CanonicalMediaTagPayload {
                key: tag.key,
                category: tag.category,
                name: tag.name,
                confidence: tag.confidence,
                sources: tag.sources,
                source_tag_keys: tag.source_tag_keys,
                is_adult: tag.is_adult,
                is_spoiler: tag.is_spoiler,
            })
            .collect(),
        is_adult: item.is_adult,
        content_ratings: item
            .content_ratings
            .into_iter()
            .map(|rating| DiscoveryContentRatingPayload {
                country: rating.country,
                certifications: rating
                    .certifications
                    .into_iter()
                    .map(|certification| DiscoveryContentCertificationPayload {
                        value: certification.value,
                        source: certification.source,
                        release_type: certification.release_type,
                    })
                    .collect(),
                age_rating: rating.age_rating,
                age_rating_source: rating.age_rating_source,
            })
            .collect(),
        rating: item.rating,
        rating_sources: item.rating_sources,
        external_ratings: item
            .external_ratings
            .into_iter()
            .map(|rating| DiscoveryExternalRatingPayload {
                source: rating.source,
                value: rating.value,
                score: rating.score,
                normalized: rating.normalized,
                votes: rating.votes,
                url: rating.url,
            })
            .collect(),
        external_ids: item
            .external_ids
            .into_iter()
            .map(|external_id| DiscoveryExternalIdPayload {
                source: external_id.source,
                kind: external_id.kind,
                id: external_id.id,
                key: external_id.key,
            })
            .collect(),
        status_tags: item.status_tags,
        source_tags: item
            .source_tags
            .into_iter()
            .flat_map(|tag| {
                tag.name
                    .into_iter()
                    .chain(tag.category)
                    .chain(tag.values)
                    .collect::<Vec<_>>()
            })
            .collect(),
        sources: item.sources,
        best_source: item.best_source,
        relation_types: item.relation_types,
        relation_subtypes: item.relation_subtypes,
        source_count: item.source_count,
        edge_count: item.edge_count,
        relation_count: item.relation_count,
        source_subject_count: item.source_subject_count,
        rank_score: item.rank_score,
        top_reason: item.top_reason.map(from_discovery_top_reason),
        matched_subject_titles: item.matched_subject_titles,
        matched_subject_count: item.matched_subject_count,
        tmdb_collection_id: item.tmdb_collection_id,
        tmdb_collection_name: item.tmdb_collection_name,
        owned_in_input: item.owned_in_input,
        studio_slug: item.studio_slug,
        person_ids: item.person_ids,
        facet_terms: item.facet_terms,
        context_terms: item.context_terms,
        group_id: None,
    }
}

/// The wire value of a discovery item's top reason.
pub fn from_discovery_top_reason(
    reason: scryer_application::DiscoveryTopReason,
) -> DiscoveryTopReasonValue {
    use scryer_application::DiscoveryTopReason as Reason;
    match reason {
        Reason::DirectRelation => DiscoveryTopReasonValue::DirectRelation,
        Reason::AudienceOverlap => DiscoveryTopReasonValue::AudienceOverlap,
        Reason::SameCollection => DiscoveryTopReasonValue::SameCollection,
        Reason::SharedCollectionOrCreators => DiscoveryTopReasonValue::SharedCollectionOrCreators,
        Reason::SimilarTaste => DiscoveryTopReasonValue::SimilarTaste,
        Reason::SharedGenresAndTags => DiscoveryTopReasonValue::SharedGenresAndTags,
        Reason::SimilarStory => DiscoveryTopReasonValue::SimilarStory,
        Reason::Popular => DiscoveryTopReasonValue::Popular,
        Reason::Charting => DiscoveryTopReasonValue::Charting,
        Reason::NewRelease => DiscoveryTopReasonValue::NewRelease,
        Reason::Curated => DiscoveryTopReasonValue::Curated,
    }
}

fn from_discovery_rank_component_kind(
    kind: scryer_application::DiscoveryRankComponentKind,
) -> DiscoveryRankComponentKindValue {
    use DiscoveryRankComponentKindValue as Value;
    use scryer_application::DiscoveryRankComponentKind as Kind;
    match kind {
        Kind::RelatedScore => Value::RelatedScore,
        Kind::RelatedEdge => Value::RelatedEdge,
        Kind::RelatedStructural => Value::RelatedStructural,
        Kind::RelatedTaste => Value::RelatedTaste,
        Kind::RelatedOverlap => Value::RelatedOverlap,
        Kind::RelatedSemantic => Value::RelatedSemantic,
        Kind::RelatedPopularity => Value::RelatedPopularity,
        Kind::RelatedEvidence => Value::RelatedEvidence,
        Kind::TasteNarrative => Value::TasteNarrative,
        Kind::TasteExperience => Value::TasteExperience,
        Kind::TasteGrade => Value::TasteGrade,
        Kind::TasteTierWeight => Value::TasteTierWeight,
        Kind::DiversifySlot => Value::DiversifySlot,
        Kind::DiversifyObjective => Value::DiversifyObjective,
        Kind::DiversifyMaxRedundancy => Value::DiversifyMaxRedundancy,
        Kind::DiversifyRedundantWith => Value::DiversifyRedundantWith,
        Kind::BaseRank => Value::BaseRank,
        Kind::Assertion => Value::Assertion,
        Kind::PopularityDiscount => Value::PopularityDiscount,
        Kind::CollectionMemberRank => Value::CollectionMemberRank,
        Kind::ChartHeat => Value::ChartHeat,
        Kind::MalStatisticsTotal => Value::MalStatisticsTotal,
        Kind::MalStatisticsPlanToWatch => Value::MalStatisticsPlanToWatch,
        Kind::MalStatisticsDroppedPenalty => Value::MalStatisticsDroppedPenalty,
        Kind::MatchConfidence => Value::MatchConfidence,
        Kind::ReleaseWindow => Value::ReleaseWindow,
        Kind::Curated => Value::Curated,
        Kind::Unknown => Value::Unknown,
    }
}

fn from_discovery_rank_component_source(
    source: scryer_application::DiscoveryRankComponentSource,
) -> DiscoveryRankComponentSourceValue {
    use DiscoveryRankComponentSourceValue as Value;
    use scryer_application::DiscoveryRankComponentSource as Source;
    match source {
        Source::Target => Value::Target,
        Source::TmdbCollection => Value::TmdbCollection,
        Source::Anidb => Value::Anidb,
        Source::Anilist => Value::Anilist,
        Source::Mal => Value::Mal,
        Source::Tmdb => Value::Tmdb,
        Source::Tvdb => Value::Tvdb,
        Source::Trakt => Value::Trakt,
        Source::Other => Value::Other,
    }
}

/// Map what a title shows beyond its discovery item. Portraits are registered
/// against the metadata owner the gateway's title is.
pub fn from_discovery_title_media(
    app: &AppUseCase,
    media: scryer_application::DiscoveryTitleMedia,
) -> DiscoveryTitleMediaPayload {
    let owner_type = match media.entity {
        scryer_application::MetadataEntity::Movie => ImageProxyOwnerType::MetadataMovie,
        scryer_application::MetadataEntity::Series => ImageProxyOwnerType::MetadataSeries,
    };
    let owner_id = media.smg_title_id.map(|id| id.to_string());
    DiscoveryTitleMediaPayload {
        slug: media.slug,
        status: media.status,
        runtime_minutes: media.runtime_minutes,
        studio: media.studio,
        season_count: media.season_count,
        certification_label: media.certification_label,
        credits: from_metadata_credits(app, owner_type, owner_id.as_deref(), media.credits),
        trailers: from_title_trailers(media.trailers),
        watch_providers: from_title_watch_providers(media.watch_providers),
    }
}

/// The wire form of one item's rank components.
pub fn from_discovery_rank_components(
    components: Vec<scryer_application::DiscoveryRankComponent>,
) -> Vec<DiscoveryRankComponentPayload> {
    components
        .into_iter()
        .map(|component| DiscoveryRankComponentPayload {
            kind: from_discovery_rank_component_kind(component.kind),
            source: component.source.map(from_discovery_rank_component_source),
            value: component.value,
        })
        .collect()
}

pub fn from_discovery_dismissal_outcome(
    outcome: scryer_application::DiscoveryDismissalOutcome,
) -> DismissMyDiscoveryItemsPayload {
    DismissMyDiscoveryItemsPayload {
        dismissed_target_keys: outcome.dismissed_target_keys,
        unknown_target_keys: outcome.unknown_target_keys,
    }
}

pub fn from_discovery_dismissal_page(
    page: scryer_application::DiscoveryDismissalPage,
) -> DismissedDiscoveryItemPagePayload {
    DismissedDiscoveryItemPagePayload {
        total_count: graph_int(page.total_count),
        items: page
            .items
            .into_iter()
            .map(|item| DismissedDiscoveryItemPayload {
                target_key: item.target_key,
                facet: MediaFacetValue::from_domain(item.facet),
                display_title: item.display_title,
                year: item.year,
                dismissed_at: item.dismissed_at,
            })
            .collect(),
    }
}

pub fn from_discovery_neighbors(
    app: &AppUseCase,
    view: scryer_application::DiscoveryNeighborsView,
) -> DiscoveryNeighborsPayload {
    DiscoveryNeighborsPayload {
        items: view
            .items
            .into_iter()
            .map(|neighbor| DiscoveryItemPayload {
                group_id: neighbor.group_id.map(graph_int),
                ..from_discovery_item(app, neighbor.item)
            })
            .collect(),
        groups: view
            .groups
            .into_iter()
            .map(|group| DiscoveryNeighborGroup {
                id: graph_int(group.id),
                label_key: group.label_key,
                label: group.label,
                medoid: group.medoid,
                size: graph_int(group.size),
            })
            .collect(),
    }
}

pub fn from_discovery_facet(facet: DiscoveryFacetRecord) -> DiscoveryFacetPayload {
    DiscoveryFacetPayload {
        name: facet.facet_name,
        value: facet.facet_value,
        smg_count: facet.smg_count.map(Long),
        local_count: facet.local_count.map(Long),
    }
}

pub fn discovery_neighbors_query_from_input(
    input: DiscoveryNeighborsInput,
) -> scryer_application::DiscoveryNeighborsQuery {
    scryer_application::DiscoveryNeighborsQuery {
        target_key: input.target_key,
        facet: input.facet.into_domain(),
        limit: input.limit.map_or(
            scryer_application::DISCOVERY_NEIGHBORS_DEFAULT_LIMIT,
            i64::from,
        ),
    }
}

pub fn discovery_collection_members_query_from_input(
    input: DiscoveryCollectionMembersInput,
) -> scryer_application::DiscoveryCollectionMembersQuery {
    scryer_application::DiscoveryCollectionMembersQuery {
        target_key: input.target_key,
        facet: input.facet.into_domain(),
        limit: input.limit.map_or(
            scryer_application::DISCOVERY_COLLECTION_MEMBERS_DEFAULT_LIMIT,
            i64::from,
        ),
    }
}

pub fn library_graph_query_from_input(
    input: LibraryGraphInput,
) -> scryer_application::LibraryGraphQuery {
    scryer_application::LibraryGraphQuery {
        facet: input.facet.into_domain(),
        library_ids: input
            .library_ids
            .unwrap_or_default()
            .into_iter()
            .map(|id| id.to_string())
            .collect(),
        known_view_key: input.known_view_key,
    }
}

fn graph_int(value: i64) -> i32 {
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

pub fn from_library_graph(view: scryer_application::LibraryGraphView) -> LibraryGraph {
    LibraryGraph {
        generated_at: view.generated_at,
        view_key: view.view_key,
        nodes: view
            .nodes
            .into_iter()
            .map(|node| LibraryGraphNode {
                subject_key: node.subject_key,
                target_key: node.target_key,
                cluster_id: graph_int(node.cluster_id),
            })
            .collect(),
        edges: view
            .edges
            .into_iter()
            .map(|edge| LibraryGraphEdge {
                from: edge.from,
                to: edge.to,
                weight: edge.weight,
                kinds: edge.kinds,
            })
            .collect(),
        clusters: view
            .clusters
            .into_iter()
            .map(|cluster| LibraryGraphCluster {
                id: graph_int(cluster.id),
                label_key: cluster.label_key,
                label: cluster.label,
                medoid: cluster.medoid,
                size: graph_int(cluster.size),
            })
            .collect(),
        subject_count: graph_int(view.subject_count),
        truncated: view.truncated,
        unchanged: view.unchanged,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section_input(section_id: &str) -> DiscoveryItemsInput {
        DiscoveryItemsInput {
            section_id: Some(section_id.to_owned()),
            ..DiscoveryItemsInput::default()
        }
    }

    #[test]
    fn section_items_input_carries_the_section_and_its_defaults() {
        let query = discovery_items_query_from_input(Some(DiscoveryItemsInput {
            sort: Some(DiscoverySectionSortValue::ReleaseDate),
            hide_requested: Some(true),
            section_rail_limit: Some(18),
            home_filters: Some(DiscoveryHomeFiltersInput {
                minimum_year: Some(1990),
                ..DiscoveryHomeFiltersInput::default()
            }),
            ..section_input(" because_you_like_genre_drama ")
        }))
        .expect("a section request should map");
        let section = query.section.expect("the section is carried");
        assert_eq!(section.section_id, "because_you_like_genre_drama");
        assert_eq!(section.rail_limit, 18);
        assert_eq!(section.sort, DiscoverySectionSort::ReleaseDate);
        assert!(section.hide_requested);
        assert_eq!(section.filters.minimum_year, Some(1990));

        let defaults = discovery_items_query_from_input(Some(section_input("for_you")))
            .expect("defaults should map")
            .section
            .expect("the section is carried");
        assert_eq!(defaults.rail_limit, 25);
        assert_eq!(defaults.sort, DiscoverySectionSort::Relevance);
        assert!(!defaults.hide_requested);

        let plain = discovery_items_query_from_input(None).expect("no input should map");
        assert!(plain.section.is_none());
    }

    #[test]
    fn section_items_input_refuses_with_codes() {
        let blank = discovery_items_query_from_input(Some(section_input("  ")))
            .expect_err("a blank section id is refused");
        assert_eq!(
            blank.validation_reason(),
            Some(scryer_interface_core::refusal::InterfaceReason::DiscoverySectionBlank.code())
        );
        let limit = discovery_items_query_from_input(Some(DiscoveryItemsInput {
            section_rail_limit: Some(0),
            ..section_input("for_you")
        }))
        .expect_err("an out-of-range rail limit is refused");
        assert_eq!(
            limit.validation_reason(),
            Some(scryer_interface_core::refusal::InterfaceReason::DiscoveryLimitInvalid.code())
        );
        let years = discovery_items_query_from_input(Some(DiscoveryItemsInput {
            home_filters: Some(DiscoveryHomeFiltersInput {
                minimum_year: Some(2000),
                maximum_year: Some(1990),
                ..DiscoveryHomeFiltersInput::default()
            }),
            ..section_input("for_you")
        }))
        .expect_err("inverted years are refused");
        assert_eq!(
            years.validation_reason(),
            Some(scryer_interface_core::refusal::InterfaceReason::DiscoveryYearsInvalid.code())
        );
    }
}
