use crate::mappers::ExplanationSelection;
use crate::types::*;
use graphql_turbo::{Context, ID, Result as GqlResult};
use scryer_interface_core::{
    actor_from_ctx, app_from_ctx, loaders::loaders_from_ctx, to_gql_error,
};

/// The permissions stored on a user's own account, from the request's shared
/// load when there is one.

pub(crate) async fn user_own_permissions(
    ctx: &Context<'_>,
    user_id: &ID,
) -> GqlResult<Option<scryer_domain::PermissionSet>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return loaders
            .user_own_authorization
            .load_one(user_id.to_string())
            .await
            .map_err(Into::into);
    }
    Ok(app_from_ctx(ctx)?
        .user_permission_sets(std::slice::from_ref(&**user_id))
        .await
        .map_err(to_gql_error)?
        .remove(user_id.as_str())
        .map(|sets| sets.own))
}

/// A title's quality profiles from the request's shared load, or null when the
/// title is not visible to the caller.

pub(crate) async fn title_quality_profiles(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Option<std::sync::Arc<Vec<scryer_application::TitleQualityProfileView>>>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return loaders
            .title_quality_profiles
            .load_one(title_id.to_string())
            .await
            .map_err(Into::into);
    }
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    Ok(app
        .title_quality_profiles(&actor, &[title_id.to_string()])
        .await
        .map_err(to_gql_error)?
        .remove(title_id)
        .map(std::sync::Arc::new))
}

/// The quality profile `key` names on a title.

pub(crate) async fn quality_profile_assignment(
    ctx: &Context<'_>,
    title_id: &str,
    key: &scryer_domain::ProfileSlot,
) -> GqlResult<QualityProfileAssignmentPayload> {
    let profiles = title_quality_profiles(ctx, title_id).await?;
    Ok(QualityProfileAssignmentPayload::from_title_profiles(
        key,
        profiles.as_deref().map(Vec::as_slice),
    ))
}

/// Name both sides of each pairing from one batched title read.

pub fn from_film_file_link(record: &scryer_application::FilmFileLink) -> FilmFileLinkPayload {
    FilmFileLinkPayload {
        state: match record.state {
            scryer_application::FilmFileLinkState::Linked => FilmFileLinkStateValue::Linked,
            scryer_application::FilmFileLinkState::Broken => FilmFileLinkStateValue::Broken,
        },
        reason: record.reason.clone(),
        linked_at: record.linked_at.clone(),
    }
}

pub async fn same_film_pairing_payloads(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    pairings: Vec<scryer_application::SameFilmPairing>,
    with_file_links: bool,
) -> GqlResult<Vec<SameFilmPairingPayload>> {
    if pairings.is_empty() {
        return Ok(Vec::new());
    }
    let mut ids = pairings
        .iter()
        .flat_map(|pairing| {
            std::iter::once(pairing.series_title_id.clone()).chain(pairing.movie_title_id.clone())
        })
        .collect::<Vec<_>>();
    ids.sort();
    ids.dedup();
    let titles = app
        .get_titles_by_ids(actor, &ids)
        .await
        .map_err(to_gql_error)?
        .into_iter()
        .map(|title| (title.id.clone(), title))
        .collect::<std::collections::HashMap<_, _>>();
    let file_links = if with_file_links {
        let mut series_ids = pairings
            .iter()
            .map(|pairing| pairing.series_title_id.clone())
            .filter(|id| titles.contains_key(id))
            .collect::<Vec<_>>();
        series_ids.sort();
        series_ids.dedup();
        app.film_file_links_for_titles(&series_ids)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(|record| (record.series_movie_link_id.clone(), record))
            .collect::<std::collections::HashMap<_, _>>()
    } else {
        std::collections::HashMap::new()
    };
    Ok(pairings
        .into_iter()
        .filter_map(|pairing| {
            let series = titles.get(&pairing.series_title_id)?;
            let movie = match pairing.movie_title_id.as_ref() {
                Some(id) => Some(titles.get(id)?),
                None => None,
            };
            let file_link = file_links
                .get(&pairing.series_movie_link_id)
                .filter(|record| {
                    pairing.movie_title_id.as_deref() == Some(record.movie_title_id.as_str())
                })
                .map(from_film_file_link);
            Some(SameFilmPairingPayload {
                tmdb_id: pairing.tmdb_id,
                series_movie_link_id: ID::from(pairing.series_movie_link_id),
                series_title_id: ID::from(series.id.clone()),
                series_title_name: series.name.clone(),
                series_title_facet: MediaFacetValue::from_domain(series.facet.clone()),
                movie_title_id: movie.map(|movie| ID::from(movie.id.clone())),
                movie_title_name: movie.map(|movie| movie.name.clone()),
                movie_title_facet: movie
                    .map(|movie| MediaFacetValue::from_domain(movie.facet.clone())),
                file_link,
            })
        })
        .collect())
}

/// What a release-decisions page query reads: the total is counted only for
/// `totalCount` or `hasMore`, and explanations are parsed only for the item
/// fields that read them.

#[derive(Clone, Copy, Debug)]
pub(crate) struct ReleaseDecisionsPageSelection {
    pub(crate) total: bool,
    pub(crate) explanation: ExplanationSelection,
}

impl ReleaseDecisionsPageSelection {
    pub(crate) fn of(ctx: &Context<'_>) -> Self {
        let look_ahead = ctx.look_ahead();
        let items = look_ahead.field("items");
        Self {
            total: look_ahead.field("totalCount").exists() || look_ahead.field("hasMore").exists(),
            explanation: ExplanationSelection::of(items),
        }
    }
}

/// The explanation fields a resolver returning one wanted item reads from its
/// latest decision.

pub(crate) fn wanted_item_explanation_selection(ctx: &Context<'_>) -> ExplanationSelection {
    ExplanationSelection::of(ctx.look_ahead().field("latestReleaseDecision"))
}

pub(crate) fn from_media_server_playback_link(
    link: scryer_application::MediaServerPlaybackLink,
) -> MediaServerPlaybackLinkPayload {
    MediaServerPlaybackLinkPayload {
        connection_id: link.connection_id.into(),
        display_name: link.display_name,
        provider: MediaServerProviderValue::from_domain(link.provider),
        href: link.href,
        app_href: link.app_href,
    }
}

/// A title's stored content ratings, through the request's loader when there is one, so
/// sibling fields and titles in a list share one read.

pub(crate) async fn title_content_ratings(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Vec<scryer_application::ContentRating>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return Ok(loaders
            .content_ratings
            .load_one(title_id.to_string())
            .await?
            .unwrap_or_default());
    }
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    Ok(app
        .list_title_content_ratings(&actor, &[title_id.to_string()])
        .await
        .map_err(to_gql_error)?
        .into_iter()
        .next()
        .map_or_default(|(_, ratings)| ratings))
}

/// A title's episode progress counts, through the request's loader when there is
/// one, so sibling count fields and titles in a list share one read.

pub(crate) async fn title_episode_progress(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Option<scryer_application::TitleEpisodeProgressSummary>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return loaders
            .episode_progress_summary
            .load_one(title_id.to_string())
            .await
            .map_err(Into::into);
    }
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    Ok(app
        .list_title_episode_progress_summaries(&actor, &[title_id.to_string()])
        .await
        .map_err(to_gql_error)?
        .into_iter()
        .find(|summary| summary.title_id == title_id))
}

/// A title's countable episode counts: specials and unnamed, TBA or undated
/// placeholder episodes left out. Null when the title has none.

pub(crate) async fn title_countable_episode_progress(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Option<scryer_application::TitleEpisodeProgressSummary>> {
    Ok(title_episode_progress(ctx, title_id)
        .await?
        .filter(|summary| summary.total_episodes > 0))
}

/// A collection's episode progress counts, through the request's loader when
/// there is one.

pub(crate) async fn collection_episode_progress(
    ctx: &Context<'_>,
    title_id: &str,
    collection_id: &str,
) -> GqlResult<Option<scryer_application::CollectionEpisodeProgressSummary>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return loaders
            .collection_episode_progress
            .load_one((title_id.to_string(), collection_id.to_string()))
            .await
            .map_err(Into::into);
    }
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    Ok(app
        .list_collection_episode_progress_summaries(&actor, &[title_id.to_string()])
        .await
        .map_err(to_gql_error)?
        .into_iter()
        .find(|summary| summary.collection_id == collection_id))
}

/// Whether the caller holds privileged access to `library_id`. Nested fields
/// that expose acquisition state answer empty or null without it, so pages a
/// viewer can open keep loading.

pub(crate) async fn caller_has_privileged_access(
    ctx: &Context<'_>,
    library_id: &str,
) -> GqlResult<bool> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    app.has_privileged_library_access(&actor, library_id)
        .await
        .map_err(to_gql_error)
}

impl LibraryPayload {
    /// Both request-profile fields read one resolution per library per request.
    pub(crate) async fn request_quality_profile_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<scryer_application::RequestQualityProfileSettings> {
        if let Some(loaders) = loaders_from_ctx(ctx)
            && let Some(outcome) = loaders
                .request_quality_profile_settings
                .load_one(self.id.to_string())
                .await?
        {
            return outcome;
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.request_quality_profile_settings_for_library(&actor, self.id.as_ref())
            .await
            .map_err(to_gql_error)
    }
}

impl LibraryPayload {
    /// Both inherited audio fields read one batched resolution per request.
    pub(crate) async fn audio_language_defaults(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<scryer_application::LibraryAudioLanguageDefaults> {
        if let Some(loaders) = loaders_from_ctx(ctx)
            && let Some(outcome) = loaders
                .library_audio_language_defaults
                .load_one(self.id.to_string())
                .await?
        {
            return outcome;
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.library_audio_language_defaults(&actor, std::slice::from_ref(&*self.id))
            .await
            .map_err(to_gql_error)?
            .remove(self.id.as_str())
            .unwrap_or_else(|| {
                Err(scryer_application::AppError::not_found_reason(
                    scryer_application::SettingsReason::LibraryNotFound,
                    format!("library {}", self.id.as_str()),
                ))
            })
            .map_err(to_gql_error)
    }
}

impl TitlePayload {
    /// The title's own preferred audio languages, shared by the three fields
    /// that read them so one request loads each title once.
    pub(crate) async fn preferred_audio_override(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<Vec<String>>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            return loaders
                .preferred_audio_override
                .load_one(self.id.to_string())
                .await
                .map_err(Into::into);
        }
        app_from_ctx(ctx)?
            .load_title_preferred_audio_override(self.id.as_ref())
            .await
            .map_err(to_gql_error)
    }
}

/// Whether the caller may see what is stored on this account rather than
/// only what checks use.

pub(crate) async fn stored_permissions_visible(
    ctx: &Context<'_>,
    account_id: &ID,
) -> GqlResult<bool> {
    let actor = actor_from_ctx(ctx)?;
    app_from_ctx(ctx)?
        .may_read_stored_permissions(&actor, account_id.as_str())
        .await
        .map_err(to_gql_error)
}

impl EpisodePayload {
    /// The episode's files as the caller may see them. The request's loader
    /// reads them once for every field, and every episode, that asks.
    pub(crate) async fn live_media_files(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<scryer_application::TitleMediaFile>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            return Ok(loaders
                .episode_media_files
                .load_one((self.title_id.to_string(), self.id.to_string()))
                .await?
                .unwrap_or_default());
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            app.list_episode_media_files(&actor, self.title_id.as_ref(), self.id.as_ref())
                .await
                .map_err(to_gql_error)
        })
        .await
    }
}
