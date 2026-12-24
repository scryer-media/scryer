use std::collections::HashMap;

use async_graphql::{Context, ID, Object, Result as GqlResult};
use scryer_application::{
    AppError, AppUseCase, ImageProxyKind, ImageProxyOwnerType, MovieTitleRef, SeriesTitleRef,
    TitleTrailerKind, TitleTrailerSite, TitleWatchAccess, facet_definition_by_id,
};
use scryer_domain::{MediaServerPlaybackEntityKind, User};
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::mappers::{
    from_calendar_episode, from_metadata_credits, parse_iso_date,
};
use scryer_interface_media::types::*;

#[derive(Default)]
pub struct MetadataQueries;

/// The cached backdrop for a looked-up title; a title without one has none,
/// rather than the placeholder an owner alone would be given.
fn title_backdrop_url(
    app: &AppUseCase,
    upstream_url: Option<&str>,
    owner_type: ImageProxyOwnerType,
    owner_id: Option<&str>,
) -> Option<String> {
    let upstream_url = upstream_url.map(str::trim).filter(|url| !url.is_empty())?;
    app.media_image_url(
        Some(upstream_url),
        Some(owner_type),
        owner_id,
        ImageProxyKind::Fanart,
        "w1280",
    )
}

/// Whether a calendar event of the stored facet stands for the title itself
/// rather than for one of its episodes.
fn is_whole_title_event(title_facet: &str) -> bool {
    facet_definition_by_id(title_facet).is_some_and(|definition| !definition.has_episodes)
}

fn external_ratings_payload(
    ratings: Vec<scryer_domain::TitleExternalRating>,
) -> Vec<DiscoveryExternalRatingPayload> {
    ratings
        .into_iter()
        .map(|rating| DiscoveryExternalRatingPayload {
            source: rating.source,
            value: rating.value,
            score: rating.score,
            normalized: rating.normalized,
            votes: rating.votes,
            url: rating.url,
        })
        .collect()
}

fn canonical_tag_names(tags: Vec<scryer_domain::CanonicalMediaTag>) -> Vec<String> {
    tags.into_iter().map(|tag| tag.name).collect()
}

fn from_metadata_search_item(
    app: &AppUseCase,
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

/// Fills `presentInLibraryIds` for every result of one search response with
/// one presence read. `groups` pairs each facet with its results.
async fn attach_library_presence(
    app: &AppUseCase,
    actor: &scryer_domain::User,
    groups: Vec<(
        scryer_domain::MediaFacet,
        Vec<scryer_application::RichMetadataSearchItem>,
    )>,
) -> GqlResult<Vec<Vec<MetadataSearchItemPayload>>> {
    let presence = {
        let items = groups
            .iter()
            .flat_map(|(facet, results)| {
                results
                    .iter()
                    .map(move |item| (facet.clone(), item.external_ids.as_slice()))
            })
            .collect::<Vec<_>>();
        app.metadata_search_library_presence(actor, &items)
            .await
            .map_err(to_gql_error)?
    };
    let mut presence = presence.into_iter();
    Ok(groups
        .into_iter()
        .map(|(_, results)| {
            results
                .into_iter()
                .map(|item| {
                    let mut payload = from_metadata_search_item(app, item);
                    payload.present_in_library_ids = presence
                        .next()
                        .unwrap_or_default()
                        .into_iter()
                        .map(ID::from)
                        .collect();
                    payload
                })
                .collect()
        })
        .collect())
}

#[allow(clippy::too_many_arguments)]
#[Object]
impl MetadataQueries {
    /// Search provider metadata for one facet, returning at most 100 results.
    async fn search_metadata(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Provider search text.")] query: String,
        #[graphql(
            name = "type",
            desc = "Facet to search, exposed as the GraphQL `type` argument."
        )]
        type_hint: MediaFacetValue,
        #[graphql(
            default = 25,
            desc = "Result count, defaulting to 25 and clamped to the range 1 through 100."
        )]
        limit: i32,
        #[graphql(
            default_with = "\"eng\".to_string()",
            desc = "Metadata language, defaulting to `eng`."
        )]
        language: String,
        #[graphql(desc = "Optional release-year hint passed to the provider.")] year: Option<i32>,
    ) -> GqlResult<Vec<MetadataSearchItemPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let limit = limit.clamp(1, 100);
        let results = app
            .search_metadata(
                &actor,
                &query,
                type_hint.as_scope_id(),
                limit,
                &language,
                year,
            )
            .await
            .map_err(to_gql_error)?;
        if ctx.look_ahead().field("presentInLibraryIds").exists()
            && let Some(facet) = scryer_domain::MediaFacet::parse(type_hint.as_scope_id())
        {
            return Ok(
                attach_library_presence(&app, &actor, vec![(facet, results)])
                    .await?
                    .into_iter()
                    .flatten()
                    .collect(),
            );
        }
        Ok(results
            .into_iter()
            .map(|item| from_metadata_search_item(&app, item))
            .collect())
    }

    /// Search provider metadata across movie, series, and anime facets.
    async fn search_metadata_multi(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Provider search text.")] query: String,
        #[graphql(
            default = 25,
            desc = "Result count, defaulting to 25 and clamped to the range 1 through 100."
        )]
        limit: i32,
        #[graphql(
            default_with = "\"eng\".to_string()",
            desc = "Metadata language, defaulting to `eng`."
        )]
        language: String,
    ) -> GqlResult<MetadataSearchMultiPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let limit = limit.clamp(1, 100);
        let result = app
            .search_metadata_multi(&actor, &query, limit, &language)
            .await
            .map_err(to_gql_error)?;
        let lookahead = ctx.look_ahead();
        if ["movies", "series", "anime"]
            .into_iter()
            .any(|group| lookahead.field(group).field("presentInLibraryIds").exists())
        {
            let mut groups = attach_library_presence(
                &app,
                &actor,
                vec![
                    (scryer_domain::MediaFacet::Movie, result.movies),
                    (scryer_domain::MediaFacet::Series, result.series),
                    (scryer_domain::MediaFacet::Anime, result.anime),
                ],
            )
            .await?
            .into_iter();
            return Ok(MetadataSearchMultiPayload {
                movies: groups.next().unwrap_or_default(),
                series: groups.next().unwrap_or_default(),
                anime: groups.next().unwrap_or_default(),
            });
        }
        Ok(MetadataSearchMultiPayload {
            movies: result
                .movies
                .into_iter()
                .map(|item| from_metadata_search_item(&app, item))
                .collect(),
            series: result
                .series
                .into_iter()
                .map(|item| from_metadata_search_item(&app, item))
                .collect(),
            anime: result
                .anime
                .into_iter()
                .map(|item| from_metadata_search_item(&app, item))
                .collect(),
        })
    }

    /// Fetch one movie metadata record by a supplied identity and language.
    async fn metadata_movie(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Movie identity and optional metadata language, which defaults to `eng`."
        )]
        input: MetadataMovieInput,
    ) -> GqlResult<MetadataMoviePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let parse_optional_id = |value: Option<String>, field: &str| {
            value
                .filter(|value| !value.trim().is_empty())
                .map(|value| {
                    value.parse().map_err(|_| {
                        to_gql_error(AppError::validation_refused(
                            scryer_interface_core::refusal::INTERFACE_METADATA_ID_INVALID,
                            format!("invalid {field} id"),
                        ))
                    })
                })
                .transpose()
        };
        let movie_ref = MovieTitleRef {
            smg_id: input.smg_id,
            tvdb_id: parse_optional_id(input.tvdb_id, "tvdb")?,
            tmdb_id: input.tmdb_id,
            imdb_id: input.imdb_id.filter(|value| !value.trim().is_empty()),
        };
        let language = input.language.unwrap_or_else(|| "eng".to_string());
        let selection = ctx.look_ahead();
        let wants_credits = selection.field("credits").exists();
        let wants_trailers = selection.field("trailers").exists();
        let wants_watch_providers = selection.field("watchProviders").exists();
        let movie = app
            .get_metadata_movie_by_ref(&actor, &movie_ref, &language)
            .await
            .map_err(to_gql_error)?;
        let trailers =
            title_trailers_payload(&app, &actor, wants_trailers, movie.smg_id, &language).await?;
        let watch_providers = title_watch_providers_payload(
            &app,
            &actor,
            wants_watch_providers,
            movie.smg_id,
            &language,
        )
        .await?;
        let tvdb_id = movie.tvdb_id.map_or_default(|id| id.to_string());
        let owner_id = movie
            .smg_id
            .map(|id| id.to_string())
            .or_else(|| movie.tvdb_id.map(|id| id.to_string()))
            .or_else(|| movie.tmdb_id.map(|id| id.to_string()))
            .or_else(|| (!movie.imdb_id.trim().is_empty()).then(|| movie.imdb_id.clone()));
        let poster_url = app
            .media_image_url(
                Some(movie.poster_url.as_str()),
                Some(ImageProxyOwnerType::MetadataMovie),
                owner_id.as_deref(),
                ImageProxyKind::Poster,
                "w250",
            )
            .unwrap_or_default();
        let background_url = title_backdrop_url(
            &app,
            movie.background_url.as_deref(),
            ImageProxyOwnerType::MetadataMovie,
            owner_id.as_deref(),
        );
        let credits = if wants_credits {
            from_metadata_credits(
                &app,
                ImageProxyOwnerType::MetadataMovie,
                owner_id.as_deref(),
                movie.credits,
            )
        } else {
            Vec::new()
        };
        Ok(MetadataMoviePayload {
            credits,
            trailers,
            watch_providers,
            background_url,
            external_ratings: external_ratings_payload(movie.ratings.external_ratings),
            genres_and_themes: canonical_tag_names(movie.canonical_tags),
            tvdb_id,
            smg_id: movie.smg_id,
            tmdb_id: movie.tmdb_id,
            name: movie.name,
            slug: movie.slug,
            year: movie.year,
            status: movie.content_status,
            overview: movie.overview,
            poster_url,
            language: movie.language,
            runtime_minutes: movie.runtime_minutes,
            sort_title: movie.sort_title,
            imdb_id: movie.imdb_id,
            studio: movie.studio,
            tmdb_release_date: parse_iso_date(movie.tmdb_release_date),
        })
    }

    /// Fetch one series metadata record, optionally including its episode list.
    async fn metadata_series(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Series identity (SMG, TVDB, TMDB or IMDb), language, and whether episode metadata should be included, defaulting to true."
        )]
        input: MetadataSeriesInput,
    ) -> GqlResult<MetadataSeriesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let tvdb_id = input
            .tvdb_id
            .filter(|value| !value.trim().is_empty())
            .map(|value| {
                value.trim().parse::<i64>().map_err(|_| {
                    to_gql_error(AppError::validation_refused(
                        scryer_interface_core::refusal::INTERFACE_METADATA_ID_INVALID,
                        "invalid tvdb id",
                    ))
                })
            })
            .transpose()?;
        // A numeric id that is not positive names nothing; reject it rather
        // than send it to the gateway or silently read it as absent.
        for (name, id) in [
            ("smg id", input.smg_id),
            ("tvdb id", tvdb_id),
            ("tmdb id", input.tmdb_id),
        ] {
            if id.is_some_and(|id| id <= 0) {
                return Err(to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::INTERFACE_METADATA_ID_INVALID,
                    format!("{name} must be positive"),
                )));
            }
        }
        let series_ref = SeriesTitleRef {
            smg_id: input.smg_id,
            tvdb_id,
            tmdb_id: input.tmdb_id,
            imdb_id: input.imdb_id.filter(|value| !value.trim().is_empty()),
            ..Default::default()
        };
        let include_episodes = input.include_episodes.unwrap_or(true);
        let language = input.language.unwrap_or_else(|| "eng".to_string());
        let selection = ctx.look_ahead();
        let wants_credits = selection.field("credits").exists();
        let wants_trailers = selection.field("trailers").exists();
        let wants_watch_providers = selection.field("watchProviders").exists();
        let series = app
            .get_metadata_series_by_ref(&actor, &series_ref, &language, include_episodes)
            .await
            .map_err(to_gql_error)?;
        let trailers =
            title_trailers_payload(&app, &actor, wants_trailers, series.smg_id, &language).await?;
        let watch_providers = title_watch_providers_payload(
            &app,
            &actor,
            wants_watch_providers,
            series.smg_id,
            &language,
        )
        .await?;
        let series_tvdb_id = (series.tvdb_id > 0).then_some(series.tvdb_id);
        let series_owner_id = series
            .smg_id
            .or(series_tvdb_id)
            .or(series.tmdb_id)
            .map_or_default(|id| id.to_string());
        let poster_url = app
            .media_image_url(
                Some(series.poster_url.as_str()),
                Some(ImageProxyOwnerType::MetadataSeries),
                Some(&series_owner_id),
                ImageProxyKind::Poster,
                "w250",
            )
            .expect("metadata series image registration with an owner always returns a URL");
        let episodes = if include_episodes {
            series
                .episodes
                .into_iter()
                .map(|e| {
                    let episode_tvdb_id = (e.tvdb_id > 0).then_some(e.tvdb_id);
                    let owner_id = match (episode_tvdb_id, e.tmdb_id) {
                        (Some(id), _) => id.to_string(),
                        (None, Some(id)) => format!("tmdb:{id}"),
                        (None, None) => format!(
                            "{series_owner_id}:s{}e{}",
                            e.season_number, e.episode_number
                        ),
                    };
                    let image_url = app.media_image_url(
                        Some(e.image_url.as_str()),
                        Some(ImageProxyOwnerType::MetadataEpisode),
                        Some(&owner_id),
                        ImageProxyKind::EpisodeStill,
                        "w300",
                    )
                    .expect("metadata episode image registration with an owner always returns a URL");
                    MetadataEpisodePayload {
                        tvdb_id: episode_tvdb_id.map_or_default(|id| id.to_string()),
                        tmdb_id: e.tmdb_id,
                        episode_number: e.episode_number,
                        season_number: e.season_number,
                        name: e.name,
                        aired: parse_iso_date(Some(e.aired)),
                        runtime_minutes: e.runtime_minutes,
                        is_filler: e.is_filler,
                        image_url,
                    }
                })
                .collect()
        } else {
            vec![]
        };

        let background_url = title_backdrop_url(
            &app,
            series.background_url.as_deref(),
            ImageProxyOwnerType::MetadataSeries,
            Some(&series_owner_id),
        );
        let credits = if wants_credits {
            from_metadata_credits(
                &app,
                ImageProxyOwnerType::MetadataSeries,
                Some(&series_owner_id),
                series.credits,
            )
        } else {
            Vec::new()
        };
        Ok(MetadataSeriesPayload {
            credits,
            trailers,
            watch_providers,
            background_url,
            external_ratings: external_ratings_payload(series.ratings.external_ratings),
            genres_and_themes: canonical_tag_names(series.canonical_tags),
            tvdb_id: series_tvdb_id.map_or_default(|id| id.to_string()),
            smg_id: series.smg_id,
            tmdb_id: series.tmdb_id,
            name: series.name,
            sort_name: series.sort_name,
            slug: series.slug,
            year: series.year,
            status: series.content_status,
            first_aired: parse_iso_date(Some(series.first_aired)),
            overview: series.overview,
            network: series.network,
            runtime_minutes: series.runtime_minutes,
            poster_url,
            country: series.country,
            aliases: series.aliases,
            seasons: series
                .seasons
                .into_iter()
                .map(|s| MetadataSeasonPayload {
                    // A series TVDB does not have has no TVDB season ids; like the
                    // series and its episodes, that reads as an empty string.
                    tvdb_id: if s.tvdb_id > 0 {
                        s.tvdb_id.to_string()
                    } else {
                        String::new()
                    },
                    tmdb_id: s.tmdb_id,
                    number: s.number,
                    label: s.label,
                    episode_type: s.episode_type,
                })
                .collect(),
            episodes,
            anime_movies: series
                .anime_movies
                .into_iter()
                .map(|movie| MetadataAnimeMoviePayload {
                    external_ids: metadata_anime_movie_external_ids(&movie),
                    name: movie.name,
                    year: movie.year,
                    association_confidence: movie.association_confidence,
                    continuity_status: movie.continuity_status,
                    placement: movie.placement,
                })
                .collect(),
        })
    }

    /// List calendar episodes between two dates, optionally restricted to libraries.
    async fn calendar_episodes(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Start date of the calendar range.")] start_date: Date,
        #[graphql(desc = "End date of the calendar range.")] end_date: Date,
        #[graphql(
            desc = "Optional library IDs; omitted, null, or an empty list includes all accessible libraries."
        )]
        library_ids: Option<Vec<ID>>,
        #[graphql(
            desc = "Optional conditions narrowing what the calendar shows; null shows every entry. The calendar feed is not affected."
        )]
        filter: Option<CalendarFilterInput>,
    ) -> GqlResult<Vec<CalendarEpisodePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let start_date = start_date.to_iso_string();
        let end_date = end_date.to_iso_string();
        let library_ids =
            library_ids.map(|ids| ids.into_iter().map(String::from).collect::<Vec<String>>());
        let filter =
            scryer_interface_media::mappers::title_catalog_filter::calendar_filter_from_input(
                filter,
            )
            .map_err(to_gql_error)?;
        let episodes = app
            .list_calendar_episodes(&actor, &start_date, &end_date, library_ids, filter)
            .await
            .map_err(to_gql_error)?;
        if episodes.is_empty() {
            return Ok(Vec::new());
        }

        // Availability and playback links are read only when the query
        // selects them.
        let selection = ctx.look_ahead();
        let wants_availability = selection.field("mediaAvailability").exists();
        let wants_playback_links = selection.field("playbackLinks").exists();

        // A movie event is keyed by its title, not an episode, so its
        // availability comes from the title's own file, read below.
        let mut episode_ids = episodes
            .iter()
            .filter(|episode| wants_availability && !is_whole_title_event(&episode.title_facet))
            .map(|episode| episode.id.clone())
            .collect::<Vec<_>>();
        episode_ids.sort_unstable();
        episode_ids.dedup();
        let mut availability_by_episode = app
            .list_episode_media_availability_for_episodes(&actor, &episode_ids)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(|availability| (availability.episode_id.clone(), availability))
            .collect::<HashMap<_, _>>();
        // One read for every movie on the page: a movie with a usable primary
        // file is available, and any other keeps the fallback for its
        // monitoring.
        let mut movie_title_ids = episodes
            .iter()
            .filter(|episode| wants_availability && is_whole_title_event(&episode.title_facet))
            .map(|episode| episode.title_id.clone())
            .collect::<Vec<_>>();
        movie_title_ids.sort_unstable();
        movie_title_ids.dedup();
        if !movie_title_ids.is_empty() {
            for summary in app
                .list_title_movie_media_summaries(&actor, &movie_title_ids)
                .await
                .map_err(to_gql_error)?
            {
                let event_id = format!("movie:{}", summary.title_id);
                availability_by_episode.insert(
                    event_id.clone(),
                    scryer_application::EpisodeMediaAvailability {
                        title_id: summary.title_id,
                        episode_id: event_id,
                        state: scryer_application::EpisodeMediaAvailabilityState::Available,
                        primary_quality_label: summary.resolution.map(calendar_movie_quality_label),
                    },
                );
            }
        }

        let playback_entities = episodes
            .iter()
            .filter(|_| wants_playback_links)
            .map(|episode| {
                if is_whole_title_event(&episode.title_facet) {
                    (
                        MediaServerPlaybackEntityKind::Title,
                        episode.title_id.clone(),
                    )
                } else {
                    (MediaServerPlaybackEntityKind::Episode, episode.id.clone())
                }
            })
            .collect::<Vec<_>>();
        let mut playback_links_by_entity = app
            .media_server_playback_links_for_authorized_entities(&actor, &playback_entities)
            .await
            .map_err(to_gql_error)?;

        let mut payloads = Vec::with_capacity(episodes.len());
        for episode in episodes {
            let availability = availability_by_episode.remove(&episode.id);
            let entity_key = if is_whole_title_event(&episode.title_facet) {
                (
                    MediaServerPlaybackEntityKind::Title,
                    episode.title_id.clone(),
                )
            } else {
                (MediaServerPlaybackEntityKind::Episode, episode.id.clone())
            };
            let playback_links = playback_links_by_entity
                .remove(&entity_key)
                .unwrap_or_default()
                .into_iter()
                .map(|link| MediaServerPlaybackLinkPayload {
                    connection_id: link.connection_id.into(),
                    display_name: link.display_name,
                    provider: MediaServerProviderValue::from_domain(link.provider),
                    href: link.href,
                })
                .collect();
            payloads.push(from_calendar_episode(
                &app,
                episode,
                availability,
                playback_links,
            ));
        }
        Ok(payloads)
    }
}

/// A movie's stored resolution as the calendar labels it: `1080P` reads
/// `1080p`, as an episode's does; any other quality name is kept as stored.
fn calendar_movie_quality_label(resolution: String) -> String {
    match resolution.strip_suffix('P') {
        Some(lines) if !lines.is_empty() && lines.bytes().all(|byte| byte.is_ascii_digit()) => {
            format!("{lines}p")
        }
        _ => resolution,
    }
}

/// Provider identifiers for a companion anime movie, in the same source order
/// the domain uses to derive a movie's canonical selection key.
fn metadata_anime_movie_external_ids(
    movie: &scryer_application::AnimeMovie,
) -> Vec<ExternalIdPayload> {
    [
        ("tvdb", movie.movie_tvdb_id.map(|id| id.to_string())),
        ("tmdb", movie.movie_tmdb_id.map(|id| id.to_string())),
        ("imdb", movie.movie_imdb_id.clone()),
        ("anidb", movie.movie_anidb_id.map(|id| id.to_string())),
        ("mal", movie.movie_mal_id.map(|id| id.to_string())),
    ]
    .into_iter()
    .filter_map(|(source, value)| {
        let value = value?.trim().to_string();
        (!value.is_empty()).then(|| ExternalIdPayload {
            source: source.to_string(),
            kind: None,
            value,
        })
    })
    .collect()
}

/// Where a title can be watched, read from the gateway only when the
/// operation selects it. A title with no gateway id has nothing to ask for.
async fn title_watch_providers_payload(
    app: &AppUseCase,
    actor: &User,
    wanted: bool,
    smg_title_id: Option<i64>,
    language: &str,
) -> GqlResult<Vec<TitleWatchProviderPayload>> {
    let Some(smg_title_id) = smg_title_id.filter(|_| wanted) else {
        return Ok(Vec::new());
    };
    let providers = app
        .get_metadata_title_watch_providers(actor, smg_title_id, language)
        .await
        .map_err(to_gql_error)?;
    Ok(providers
        .into_iter()
        .map(|provider| TitleWatchProviderPayload {
            provider_id: provider.provider_id,
            name: provider.name,
            access: match provider.access {
                TitleWatchAccess::Stream => TitleWatchAccessValue::Stream,
                TitleWatchAccess::Rent => TitleWatchAccessValue::Rent,
                TitleWatchAccess::Buy => TitleWatchAccessValue::Buy,
            },
        })
        .collect())
}

/// The trailers of a title outside or inside the library, read from the
/// gateway only when the operation selects them. A title with no gateway id
/// has none to ask for.
async fn title_trailers_payload(
    app: &AppUseCase,
    actor: &User,
    wanted: bool,
    smg_title_id: Option<i64>,
    language: &str,
) -> GqlResult<Vec<TitleTrailerPayload>> {
    let Some(smg_title_id) = smg_title_id.filter(|_| wanted) else {
        return Ok(Vec::new());
    };
    let trailers = app
        .get_metadata_title_trailers(actor, smg_title_id, language)
        .await
        .map_err(to_gql_error)?;
    Ok(trailers
        .into_iter()
        .map(|trailer| TitleTrailerPayload {
            site: match trailer.site {
                TitleTrailerSite::Youtube => TitleTrailerSiteValue::Youtube,
                TitleTrailerSite::Vimeo => TitleTrailerSiteValue::Vimeo,
                TitleTrailerSite::Dailymotion => TitleTrailerSiteValue::Dailymotion,
                TitleTrailerSite::Other => TitleTrailerSiteValue::Other,
            },
            key: trailer.key,
            url: trailer.url,
            language: trailer.language,
            name: trailer.name,
            kind: trailer.kind.map(|kind| match kind {
                TitleTrailerKind::Trailer => TitleTrailerKindValue::Trailer,
                TitleTrailerKind::Teaser => TitleTrailerKindValue::Teaser,
            }),
            official: trailer.official,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::is_whole_title_event;

    #[test]
    fn only_a_movie_event_stands_for_its_title() {
        assert!(is_whole_title_event("movie"));
        assert!(!is_whole_title_event("series"));
        assert!(!is_whole_title_event("anime"));
        // A facet Scryer does not know keeps being read as an episode.
        assert!(!is_whole_title_event("Movie"));
        assert!(!is_whole_title_event("other"));
    }
}
