use crate::*;
use graphql_turbo::{ID, Result as GqlResult};
use scryer_application::{
    AppUseCase, ImageProxyKind, ImageProxyOwnerType, TitleTrailerKind, TitleTrailerSite,
    TitleWatchAccess, facet_definition_by_id,
};
use scryer_domain::User;
use scryer_interface_core::to_gql_error;

/// The cached backdrop for a looked-up title; a title without one has none,
/// rather than the placeholder an owner alone would be given.

pub(crate) fn title_backdrop_url(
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

pub(crate) fn is_whole_title_event(title_facet: &str) -> bool {
    facet_definition_by_id(title_facet).is_some_and(|definition| !definition.has_episodes)
}

pub(crate) fn external_ratings_payload(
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

pub(crate) fn canonical_tag_names(tags: Vec<scryer_domain::CanonicalMediaTag>) -> Vec<String> {
    tags.into_iter().map(|tag| tag.name).collect()
}

pub(crate) fn from_metadata_search_item(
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

pub(crate) async fn attach_library_presence(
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

/// A movie's stored resolution as the calendar labels it: `1080P` reads
/// `1080p`, as an episode's does; any other quality name is kept as stored.

pub(crate) fn calendar_movie_quality_label(resolution: String) -> String {
    match resolution.strip_suffix('P') {
        Some(lines) if !lines.is_empty() && lines.bytes().all(|byte| byte.is_ascii_digit()) => {
            format!("{lines}p")
        }
        _ => resolution,
    }
}

/// Provider identifiers for a companion anime movie, in the same source order
/// the domain uses to derive a movie's canonical selection key.

pub(crate) fn metadata_anime_movie_external_ids(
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

pub(crate) async fn title_watch_providers_payload(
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

pub(crate) async fn title_trailers_payload(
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
