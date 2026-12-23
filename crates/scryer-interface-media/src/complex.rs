use async_graphql::{ComplexObject, Context, ID, Result as GqlResult};
use scryer_application::{
    AcquisitionScopeStatesQuery, ImageProxyKind, ImageProxyOwnerType, ReleaseDecisionsQuery,
};
use scryer_interface_core::{
    actor_from_ctx, app_from_ctx, loaders::loaders_from_ctx, to_gql_error,
};

use crate::mappers::{
    ExplanationSelection, fallback_episode_media_availability, from_collection,
    from_discovery_item, from_download_queue_item, from_episode, from_episode_media_availability,
    from_library_settings, from_pending_release, from_release_decision_selecting,
    from_series_movie_link, from_submission_scope, from_title, from_title_credit,
    from_title_list_membership, from_title_media_file, from_title_rating_summary,
    from_wanted_item_selecting,
};
use crate::types::*;

const RELATION_PAGE_MAX_LIMIT: i32 = 300;

/// The permissions stored on a user's own account, from the request's shared
/// load when there is one.
async fn user_own_permissions(
    ctx: &Context<'_>,
    user_id: &ID,
) -> GqlResult<Option<scryer_domain::PermissionSet>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return loaders
            .user_own_authorization
            .load_one(user_id.to_string())
            .await;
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
async fn title_quality_profiles(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Option<std::sync::Arc<Vec<scryer_application::TitleQualityProfileView>>>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return loaders
            .title_quality_profiles
            .load_one(title_id.to_string())
            .await;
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
async fn quality_profile_assignment(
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
struct ReleaseDecisionsPageSelection {
    total: bool,
    explanation: ExplanationSelection,
}

impl ReleaseDecisionsPageSelection {
    fn of(ctx: &Context<'_>) -> Self {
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
fn wanted_item_explanation_selection(ctx: &Context<'_>) -> ExplanationSelection {
    ExplanationSelection::of(ctx.look_ahead().field("latestReleaseDecision"))
}

fn from_media_server_playback_link(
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

fn title_scope_from_facet(facet: MediaFacetValue) -> ContentScopeValue {
    match facet {
        MediaFacetValue::Movie => ContentScopeValue::Movie,
        MediaFacetValue::Series => ContentScopeValue::Series,
        MediaFacetValue::Anime => ContentScopeValue::Anime,
    }
}

/// A title's stored content ratings, through the request's loader when there is one, so
/// sibling fields and titles in a list share one read.
async fn title_content_ratings(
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
async fn title_episode_progress(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Option<scryer_application::TitleEpisodeProgressSummary>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return loaders
            .episode_progress_summary
            .load_one(title_id.to_string())
            .await;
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
async fn title_countable_episode_progress(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Option<scryer_application::TitleEpisodeProgressSummary>> {
    Ok(title_episode_progress(ctx, title_id)
        .await?
        .filter(|summary| summary.total_episodes > 0))
}

/// A collection's episode progress counts, through the request's loader when
/// there is one.
async fn collection_episode_progress(
    ctx: &Context<'_>,
    title_id: &str,
    collection_id: &str,
) -> GqlResult<Option<scryer_application::CollectionEpisodeProgressSummary>> {
    if let Some(loaders) = loaders_from_ctx(ctx) {
        return loaders
            .collection_episode_progress
            .load_one((title_id.to_string(), collection_id.to_string()))
            .await;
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
async fn caller_has_privileged_access(ctx: &Context<'_>, library_id: &str) -> GqlResult<bool> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    app.has_privileged_library_access(&actor, library_id)
        .await
        .map_err(to_gql_error)
}

fn relation_page_limit(limit: i32) -> i32 {
    limit.clamp(1, RELATION_PAGE_MAX_LIMIT)
}

fn relation_page_offset(offset: i32) -> i32 {
    offset.max(0)
}

#[ComplexObject]
impl MovieEntityPayload {
    /// Cast and crew cached during the movie's latest metadata hydration.
    async fn credits(&self, ctx: &Context<'_>) -> GqlResult<Vec<TitleCreditPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let movie_entity_id = self.id.to_string();
        app.movie_entity_credits(&actor, self.permission_title_id.as_ref(), &movie_entity_id)
            .await
            .map(|credits| {
                credits
                    .into_iter()
                    .map(|credit| {
                        crate::mappers::from_movie_entity_credit(&app, &movie_entity_id, credit)
                    })
                    .collect()
            })
            .map_err(to_gql_error)
    }
}

impl LibraryPayload {
    /// Both request-profile fields read one resolution per library per request.
    async fn request_quality_profile_settings(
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
    async fn audio_language_defaults(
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
                    scryer_application::error_reasons::settings::LIBRARY_NOT_FOUND,
                    format!("library {}", self.id.as_str()),
                ))
            })
            .map_err(to_gql_error)
    }
}

#[ComplexObject]
impl LibraryPayload {
    /// Whether the background full-hash job reads this library's files. Off,
    /// a file's full hash is read only when something needs it, one file at a
    /// time. Readable by anyone who can see the library.
    async fn full_hash_backfill_enabled(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let enabled = match loaders_from_ctx(ctx) {
            Some(loaders) => {
                loaders
                    .library_full_hash_backfill
                    .load_one(self.id.to_string())
                    .await?
            }
            None => app_from_ctx(ctx)?
                .library_full_hash_backfill_enabled(std::slice::from_ref(&*self.id))
                .await
                .map_err(to_gql_error)?
                .remove(self.id.as_str()),
        };
        enabled.ok_or_else(|| {
            to_gql_error(scryer_application::AppError::not_found_reason(
                scryer_application::error_reasons::settings::LIBRARY_NOT_FOUND,
                format!("library {}", self.id.as_str()),
            ))
        })
    }

    /// Required audio languages a new title in this library inherits: the
    /// library's own, else its facet's. An empty list requires none. The
    /// `original` token stays unresolved. Readable by anyone who can see the
    /// library.
    async fn inherited_required_audio_languages(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<String>> {
        Ok(self.audio_language_defaults(ctx).await?.required)
    }

    /// Preferred audio languages, in order, a new title in this library
    /// inherits: the library's own, else its facet's. The `original` token
    /// stays unresolved. Readable by anyone who can see the library.
    async fn inherited_preferred_audio_languages(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<String>> {
        Ok(self.audio_language_defaults(ctx).await?.preferred)
    }

    /// Initial monitoring choice for new titles, readable by authorized requesters.
    async fn default_monitor_type(&self, ctx: &Context<'_>) -> GqlResult<String> {
        if let Some(loaders) = loaders_from_ctx(ctx)
            && let Some(outcome) = loaders
                .default_monitor_type
                .load_one(self.id.to_string())
                .await?
        {
            return outcome;
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.default_monitor_type_for_library(&actor, self.id.as_ref())
            .await
            .map_err(to_gql_error)
    }

    /// Effective title quality-profile ID for this library; requires title-management or catalog-settings access.
    async fn quality_profile_id(&self, ctx: &Context<'_>) -> GqlResult<ID> {
        if let Some(loaders) = loaders_from_ctx(ctx)
            && let Some(outcome) = loaders
                .title_quality_profile_id
                .load_one(self.id.to_string())
                .await?
        {
            return outcome.map(Into::into);
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.title_quality_profile_id_for_library(&actor, self.id.as_ref())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Quality-profile IDs currently allowed for requests in this library; access requires request, title-management, or relevant application permission.
    async fn request_quality_profile_ids(&self, ctx: &Context<'_>) -> GqlResult<Vec<ID>> {
        let settings = self.request_quality_profile_settings(ctx).await?;
        Ok(settings.profile_ids.into_iter().map(Into::into).collect())
    }

    /// Default request quality-profile ID, selected from the library's effective allowed profiles.
    async fn request_quality_profile_default_id(&self, ctx: &Context<'_>) -> GqlResult<ID> {
        let settings = self.request_quality_profile_settings(ctx).await?;
        Ok(settings.default_profile_id.into())
    }

    /// Effective library settings; requires library-management permission.
    async fn settings(&self, ctx: &Context<'_>) -> GqlResult<LibrarySettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_library_settings(&actor, self.id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(from_library_settings(settings))
    }
}

impl TitlePayload {
    /// The title's own preferred audio languages, shared by the three fields
    /// that read them so one request loads each title once.
    async fn preferred_audio_override(&self, ctx: &Context<'_>) -> GqlResult<Option<Vec<String>>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            return loaders
                .preferred_audio_override
                .load_one(self.id.to_string())
                .await;
        }
        app_from_ctx(ctx)?
            .load_title_preferred_audio_override(self.id.as_ref())
            .await
            .map_err(to_gql_error)
    }
}

#[ComplexObject]
impl UserGroupMembershipPayload {
    /// The group with its permissions, read once for every membership the
    /// query lists; null if the group was deleted meanwhile.
    async fn group(&self, ctx: &Context<'_>) -> GqlResult<Option<PermissionGroupPayload>> {
        let group = match loaders_from_ctx(ctx) {
            Some(loaders) => {
                loaders
                    .permission_groups
                    .load_one(self.group_id.to_string())
                    .await?
            }
            None => app_from_ctx(ctx)?
                .permission_groups_by_ids(std::slice::from_ref(&self.group_id.to_string()))
                .await
                .map_err(to_gql_error)?
                .pop(),
        };
        Ok(group.map(crate::mappers::from_permission_group))
    }
}

/// Whether the caller may see what is stored on this account rather than
/// only what checks use.
async fn stored_permissions_visible(ctx: &Context<'_>, account_id: &ID) -> GqlResult<bool> {
    let actor = actor_from_ctx(ctx)?;
    app_from_ctx(ctx)?
        .may_read_stored_permissions(&actor, account_id.as_str())
        .await
        .map_err(to_gql_error)
}

#[ComplexObject]
impl UserPayload {
    /// Application-wide permissions stored on the user's own account, without
    /// what their groups grant. The user editor reads and saves these;
    /// `appPermissions` is what checks use.
    async fn own_app_permissions(&self, ctx: &Context<'_>) -> GqlResult<Vec<AppPermissionValue>> {
        if !stored_permissions_visible(ctx, &self.id).await? {
            return Ok(Vec::new());
        }
        Ok(user_own_permissions(ctx, &self.id)
            .await?
            .map(|permissions| crate::mappers::own_app_permission_values(&permissions))
            .unwrap_or_default())
    }

    /// Library rows stored on the user's own account, without what their
    /// groups grant. The user editor reads and saves these;
    /// `libraryPermissions` is what checks use.
    async fn own_library_permissions(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<UserLibraryPermissionGrantPayload>> {
        if !stored_permissions_visible(ctx, &self.id).await? {
            return Ok(Vec::new());
        }
        Ok(user_own_permissions(ctx, &self.id)
            .await?
            .map(|permissions| crate::mappers::own_library_permission_payloads(&permissions))
            .unwrap_or_default())
    }

    /// The groups the user belongs to, one entry per group and source,
    /// ordered by group name.
    async fn groups(&self, ctx: &Context<'_>) -> GqlResult<Vec<UserGroupMembershipPayload>> {
        if !stored_permissions_visible(ctx, &self.id).await? {
            return Ok(Vec::new());
        }
        let memberships = match loaders_from_ctx(ctx) {
            Some(loaders) => {
                loaders
                    .user_group_memberships
                    .load_one(self.id.to_string())
                    .await?
            }
            None => app_from_ctx(ctx)?
                .permission_group_memberships_for_users(std::slice::from_ref(&*self.id))
                .await
                .map_err(to_gql_error)?
                .remove(self.id.as_str()),
        };
        Ok(memberships
            .unwrap_or_default()
            .into_iter()
            .map(crate::mappers::from_user_group_membership)
            .collect())
    }

    /// Media servers this user has an active, verified account link to, such
    /// as the server whose login created the account. Listed in link-creation
    /// order, earliest first. Pending invites and disabled links are not
    /// listed.
    async fn linked_media_servers(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<ExternalAccountProviderValue>> {
        let providers = match loaders_from_ctx(ctx) {
            Some(loaders) => {
                loaders
                    .linked_media_servers
                    .load_one(self.id.to_string())
                    .await?
            }
            None => app_from_ctx(ctx)?
                .users_linked_media_servers(std::slice::from_ref(&*self.id))
                .await
                .map_err(to_gql_error)?
                .remove(self.id.as_str()),
        };
        Ok(providers
            .unwrap_or_default()
            .into_iter()
            .map(ExternalAccountProviderValue::from_domain)
            .collect())
    }
}

#[ComplexObject]
impl TitlePayload {
    /// The title's quality profiles: the main one first, then each quality
    /// profile its library adds, including those the title switched off.
    async fn quality_profiles(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TitleQualityProfilePayload>> {
        let profiles = title_quality_profiles(ctx, self.id.as_str()).await?;
        Ok(profiles
            .map(|profiles| profiles.iter().cloned().map(Into::into).collect())
            .unwrap_or_default())
    }

    /// Effective movie availability for the instance's configured market and delay.
    async fn movie_availability(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<MovieAvailabilityPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let projection = app
            .get_movie_availability_for_title(&actor, self.id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(projection.map(crate::mappers::from_movie_availability_projection))
    }

    /// Provider-native playback links for this title, when an exact catalog mapping exists.
    async fn playback_links(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<MediaServerPlaybackLinkPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.media_server_playback_links(
            &actor,
            scryer_domain::MediaServerPlaybackEntityKind::Title,
            self.id.as_ref(),
        )
        .await
        .map(|links| {
            links
                .into_iter()
                .map(from_media_server_playback_link)
                .collect()
        })
        .map_err(to_gql_error)
    }

    /// Effective target quality-profile label for the title.
    async fn quality_tier(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders
                .effective_quality_summary
                .load_one(self.id.to_string())
                .await?;
            return Ok(summary.map(|summary| summary.quality_tier));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let id = self.id.to_string();
            let summaries = app
                .list_title_effective_quality_summaries(&actor, std::slice::from_ref(&id))
                .await
                .map_err(to_gql_error)?;
            Ok(summaries
                .into_iter()
                .find(|summary| summary.title_id == id)
                .map(|summary| summary.quality_tier))
        })
        .await
    }

    /// Lowest live media-file quality tier for the title.
    async fn current_quality_tier(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders
                .quality_summary
                .load_one(self.id.to_string())
                .await?;
            return Ok(summary.map(|summary| summary.quality_tier));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let id = self.id.to_string();
            let summaries = app
                .list_title_quality_summaries(&actor, std::slice::from_ref(&id))
                .await
                .map_err(to_gql_error)?;
            Ok(summaries
                .into_iter()
                .find(|summary| summary.title_id == id)
                .map(|summary| summary.quality_tier))
        })
        .await
    }

    /// Aggregated media-file size in bytes for the title.
    async fn size_bytes(&self, ctx: &Context<'_>) -> GqlResult<Option<Long>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders
                .media_size_summary
                .load_one(self.id.to_string())
                .await?;
            return Ok(summary.map(|summary| Long::from(summary.total_size_bytes)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let id = self.id.to_string();
            let summaries = app
                .list_title_media_size_summaries(&actor, std::slice::from_ref(&id))
                .await
                .map_err(to_gql_error)?;
            Ok(summaries
                .into_iter()
                .find(|summary| summary.title_id == id)
                .map(|summary| Long::from(summary.total_size_bytes)))
        })
        .await
    }

    /// Episodes with a file, excluding specials and unnamed, TBA or undated placeholder episodes.
    async fn episodes_owned(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(title_countable_episode_progress(ctx, self.id.as_str())
            .await?
            .map(|summary| summary.owned_episodes))
    }

    /// Monitored episodes, excluding specials and unnamed, TBA or undated placeholder episodes.
    async fn episodes_monitored(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(title_countable_episode_progress(ctx, self.id.as_str())
            .await?
            .map(|summary| summary.monitored_episodes))
    }

    /// Episodes, excluding specials and unnamed, TBA or undated placeholder episodes.
    async fn episodes_total(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(title_countable_episode_progress(ctx, self.id.as_str())
            .await?
            .map(|summary| summary.total_episodes))
    }

    /// Episodes with a file, specials included. The numerator of the series
    /// progress, over `episodesExpected`.
    async fn episodes_on_disk(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(title_episode_progress(ctx, self.id.as_str())
            .await?
            .map(|summary| summary.episodes_on_disk))
    }

    /// Episodes expected on disk, specials included: each episode that has a
    /// file, or that is monitored and has aired. Progress is
    /// `episodesOnDisk / episodesExpected`, complete when this is 0.
    async fn episodes_expected(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(title_episode_progress(ctx, self.id.as_str())
            .await?
            .map(|summary| summary.episodes_expected))
    }

    /// Every episode record of the title, specials and placeholders included.
    async fn episode_records_total(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(title_episode_progress(ctx, self.id.as_str())
            .await?
            .map(|summary| summary.episode_records_total))
    }

    /// Primary movie media resolution.
    async fn media_resolution(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders
                .movie_media_summary
                .load_one(self.id.to_string())
                .await?;
            return Ok(summary.and_then(|summary| summary.resolution));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let id = self.id.to_string();
            let summaries = app
                .list_title_movie_media_summaries(&actor, std::slice::from_ref(&id))
                .await
                .map_err(to_gql_error)?;
            Ok(summaries
                .into_iter()
                .find(|summary| summary.title_id == id)
                .and_then(|summary| summary.resolution))
        })
        .await
    }

    /// Primary movie media HDR format.
    async fn media_hdr(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders
                .movie_media_summary
                .load_one(self.id.to_string())
                .await?;
            return Ok(summary.and_then(|summary| summary.hdr_format));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let id = self.id.to_string();
            let summaries = app
                .list_title_movie_media_summaries(&actor, std::slice::from_ref(&id))
                .await
                .map_err(to_gql_error)?;
            Ok(summaries
                .into_iter()
                .find(|summary| summary.title_id == id)
                .and_then(|summary| summary.hdr_format))
        })
        .await
    }

    /// Primary movie media audio codec.
    async fn media_audio_codec(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders
                .movie_media_summary
                .load_one(self.id.to_string())
                .await?;
            return Ok(summary.and_then(|summary| summary.audio_codec));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let id = self.id.to_string();
            let summaries = app
                .list_title_movie_media_summaries(&actor, std::slice::from_ref(&id))
                .await
                .map_err(to_gql_error)?;
            Ok(summaries
                .into_iter()
                .find(|summary| summary.title_id == id)
                .and_then(|summary| summary.audio_codec))
        })
        .await
    }

    /// Name of the title's library when it is visible to the caller, otherwise null.
    async fn library_name(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let library = loaders
                .library
                .load_one(self.library_id.to_string())
                .await?;
            return Ok(library.map(|library| library.name));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let library_id = self.library_id.to_string();
            let libraries = app
                .list_libraries_for_permission(&actor, None, scryer_domain::LibraryPermission::View)
                .await
                .map_err(to_gql_error)?;
            Ok(libraries
                .into_iter()
                .find(|library| library.id == library_id)
                .map(|library| library.name))
        })
        .await
    }

    /// Stable slug of the title's caller-visible library, otherwise null.
    async fn library_slug(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let library = loaders
                .library
                .load_one(self.library_id.to_string())
                .await?;
            return Ok(library.map(|library| library.slug));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let library_id = self.library_id.to_string();
            let libraries = app
                .list_libraries_for_permission(&actor, None, scryer_domain::LibraryPermission::View)
                .await
                .map_err(to_gql_error)?;
            Ok(libraries
                .into_iter()
                .find(|library| library.id == library_id)
                .map(|library| library.slug))
        })
        .await
    }

    /// Aggregated title ratings; the rating is null and source lists are empty when no rating exists.
    async fn ratings(&self, ctx: &Context<'_>) -> GqlResult<TitleRatingPayload> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders.ratings.load_one(self.id.to_string()).await?;
            return Ok(summary.map(from_title_rating_summary).unwrap_or_else(|| {
                TitleRatingPayload {
                    rating: None,
                    rating_sources: Vec::new(),
                    external_ratings: Vec::new(),
                }
            }));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            app.title_ratings(&actor, self.id.as_ref())
                .await
                .map(from_title_rating_summary)
                .map_err(to_gql_error)
        })
        .await
    }

    /// Content ratings from the title's last metadata refresh, one entry per
    /// country in the provider's order. Empty until the title is refreshed.
    async fn content_ratings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<DiscoveryContentRatingPayload>> {
        let ratings = title_content_ratings(ctx, self.id.as_ref()).await?;
        Ok(crate::mappers::content_rating_payloads(&ratings))
    }

    /// US certification label, such as `PG-13`, or null when the title has
    /// none. It is chosen the way the `certification_label` request rule fact
    /// chooses it, from the ratings stored at the last metadata refresh.
    async fn certification_label(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        let ratings = title_content_ratings(ctx, self.id.as_ref()).await?;
        Ok(scryer_application::request_rules::content_ratings_us_certification_label(&ratings))
    }

    /// Public lists this title is on or has left, lists it is still on
    /// first. Personal lists are never included.
    async fn list_memberships(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TitleListMembershipPayload>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let memberships = loaders
                .list_memberships_for_title
                .load_one(self.id.to_string())
                .await?
                .unwrap_or_default();
            return Ok(memberships
                .into_iter()
                .map(from_title_list_membership)
                .collect());
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title_id = self.id.to_string();
            let mut by_title = app
                .public_list_memberships_for_titles(&actor, std::slice::from_ref(&title_id))
                .await
                .map_err(to_gql_error)?;
            Ok(by_title
                .remove(&title_id)
                .unwrap_or_default()
                .into_iter()
                .map(from_title_list_membership)
                .collect())
        })
        .await
    }

    /// Cast and crew cached from this title's last metadata hydration, ordered
    /// by billing rank. Reads the local cache only; hydration refills it.
    async fn credits(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Credit kinds to include, e.g. [\"actor\", \"voice_actor\"] for cast. \
                    Omit or leave empty for every cached kind."
        )]
        kinds: Option<Vec<String>>,
        #[graphql(
            desc = "Maximum credits to return; defaults to 15 and clamps to 0 through 50.",
            default = 15
        )]
        limit: i32,
    ) -> GqlResult<Vec<TitleCreditPayload>> {
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title_id = self.id.as_ref();
            let credits = app
                .title_credits(&actor, title_id, kinds.as_deref(), i64::from(limit))
                .await
                .map_err(to_gql_error)?;
            Ok(credits
                .into_iter()
                .map(|credit| from_title_credit(&app, title_id, credit))
                .collect())
        })
        .await
    }

    /// Discovery items related to this title, limited to the requested count.
    async fn more_like_this(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Maximum related items to return; defaults to 12 and clamps to 0 through 100.",
            default = 12
        )]
        limit: i32,
    ) -> GqlResult<Vec<DiscoveryItemPayload>> {
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let items = app
                .title_more_like_this(&actor, self.id.as_ref(), i64::from(limit.clamp(0, 100)))
                .await
                .map_err(to_gql_error)?;
            Ok(items
                .into_iter()
                .map(|item| from_discovery_item(&app, item))
                .collect())
        })
        .await
    }

    /// Absolute root-folder path for this title, or null when the caller lacks management access to its library.
    async fn root_folder_path(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let library_id = self.library_id.to_string();
            // Rows on a page share a handful of libraries, so the batched
            // library read replaces one library read per row. A loader miss
            // or failure falls back to the direct read, which reports it.
            let load_library = || async {
                Ok(match loaders_from_ctx(ctx) {
                    Some(loaders) => loaders.library.load_one(library_id).await.ok().flatten(),
                    None => None,
                })
            };
            app.title_root_folder_path_for_viewer_loading(
                &actor,
                self.root_folder_id.as_ref(),
                self.library_id.as_ref(),
                &self.facet.into_domain(),
                load_library,
            )
            .await
            .map_err(to_gql_error)
        })
        .await
    }

    /// Whether renaming is turned on for this title's media type. Rename preview
    /// and rename requests for the title are refused while this is false.
    async fn rename_enabled(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        Box::pin(async move {
            app_from_ctx(ctx)?
                .resolve_rename_enabled(&self.facet.into_domain())
                .await
                .map_err(to_gql_error)
        })
        .await
    }

    /// Explicit metadata-language override, or null when the global default is inherited.
    async fn metadata_language_override(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            return loaders
                .title_metadata_language_override
                .load_one(self.id.to_string())
                .await;
        }
        Box::pin(async move {
            app_from_ctx(ctx)?
                .title_metadata_language_override(self.id.as_ref())
                .await
                .map_err(to_gql_error)
        })
        .await
    }

    /// Metadata language after applying title and library overrides.
    async fn effective_metadata_language(&self, ctx: &Context<'_>) -> GqlResult<String> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            if let Some(language) = loaders
                .title_metadata_language_override
                .load_one(self.id.to_string())
                .await?
            {
                return Ok(language);
            }
            if let Some(language) = loaders
                .library_metadata_language_override
                .load_one(self.library_id.to_string())
                .await?
            {
                return Ok(language);
            }
            return Ok(loaders
                .global_metadata_language
                .load_one("metadata-language".to_owned())
                .await?
                .unwrap_or_else(|| "eng".to_owned()));
        }
        Box::pin(async move {
            app_from_ctx(ctx)?
                .effective_metadata_language_for_title(self.id.as_ref())
                .await
                .map_err(to_gql_error)
        })
        .await
    }

    /// Whether this title inherits metadata language from its library or the global default.
    async fn inherits_metadata_language(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            return Ok(loaders
                .title_metadata_language_override
                .load_one(self.id.to_string())
                .await?
                .is_none());
        }
        Box::pin(async move {
            Ok(app_from_ctx(ctx)?
                .title_metadata_language_override(self.id.as_ref())
                .await
                .map_err(to_gql_error)?
                .is_none())
        })
        .await
    }

    /// Explicit season-folder override, or null when library/facet settings are inherited.
    async fn use_season_folders_override(&self) -> Option<bool> {
        (self.facet != MediaFacetValue::Movie)
            .then_some(self.use_season_folders)
            .flatten()
    }

    /// Whether this title uses season folders after applying inheritance.
    async fn effective_use_season_folders(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        if self.facet == MediaFacetValue::Movie {
            return Ok(true);
        }
        if let Some(use_season_folders) = self.use_season_folders {
            return Ok(use_season_folders);
        }
        if let Some(loaders) = loaders_from_ctx(ctx) {
            if let Some(use_season_folders) = loaders
                .library_use_season_folders_override
                .load_one(self.library_id.to_string())
                .await?
            {
                return Ok(use_season_folders);
            }
            return Ok(loaders
                .facet_use_season_folders_override
                .load_one(self.facet.into_domain().as_str().to_owned())
                .await?
                .unwrap_or(true));
        }
        Box::pin(async move {
            app_from_ctx(ctx)?
                .effective_use_season_folders_for_title(self.id.as_ref())
                .await
                .map_err(to_gql_error)
        })
        .await
    }

    /// Whether this title inherits the season-folder setting from its library or facet.
    async fn inherits_use_season_folders(&self) -> bool {
        self.facet == MediaFacetValue::Movie || self.use_season_folders.is_none()
    }

    /// Filler policy after applying the title override or library/facet default.
    async fn effective_filler_policy(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<FillerPolicyValue>> {
        if self.facet != MediaFacetValue::Anime {
            return Ok(None);
        }
        if let Some(policy) = self.filler_policy {
            return Ok(Some(policy));
        }
        app_from_ctx(ctx)?
            .effective_filler_policy_for_title(self.id.as_ref())
            .await
            .map(|policy| policy.and_then(|policy| FillerPolicyValue::from_app_str(&policy)))
            .map_err(to_gql_error)
    }

    /// Recap policy after applying the title override or library/facet default.
    async fn effective_recap_policy(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<RecapPolicyValue>> {
        if self.facet != MediaFacetValue::Anime {
            return Ok(None);
        }
        if let Some(policy) = self.recap_policy {
            return Ok(Some(policy));
        }
        app_from_ctx(ctx)?
            .effective_recap_policy_for_title(self.id.as_ref())
            .await
            .map(|policy| policy.and_then(|policy| RecapPolicyValue::from_app_str(&policy)))
            .map_err(to_gql_error)
    }

    /// Title-specific required audio-language override, or null when the facet setting is inherited.
    async fn required_audio_languages_override(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<Vec<String>>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            return loaders
                .required_audio_override
                .load_one(self.id.to_string())
                .await;
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            app.load_title_required_audio_override(self.id.as_ref())
                .await
                .map_err(to_gql_error)
        })
        .await
    }

    /// Configured audio requirements after title, library, and facet inheritance.
    /// The `original` token remains unresolved in this configuration field.
    async fn effective_required_audio_languages(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<String>> {
        Box::pin(async move {
            let override_languages = if let Some(loaders) = loaders_from_ctx(ctx) {
                loaders
                    .required_audio_override
                    .load_one(self.id.to_string())
                    .await?
            } else {
                app_from_ctx(ctx)?
                    .load_title_required_audio_override(self.id.as_ref())
                    .await
                    .map_err(to_gql_error)?
            };
            if let Some(languages) = override_languages {
                return Ok(languages);
            }
            app_from_ctx(ctx)?
                .resolve_required_audio_languages(
                    None,
                    Some(self.library_id.as_ref()),
                    Some(title_scope_from_facet(self.facet).as_scope_id()),
                )
                .await
                .map_err(to_gql_error)
        })
        .await
    }

    /// Whether the title uses the facet-level required audio-language setting without an override.
    async fn inherits_required_audio_languages(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            return Ok(loaders
                .required_audio_override
                .load_one(self.id.to_string())
                .await?
                .is_none());
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            Ok(app
                .load_title_required_audio_override(self.id.as_ref())
                .await?
                .is_none())
        })
        .await
    }

    /// Title-specific preferred audio languages, in order, or null when the library's and then the facet's are inherited.
    /// The `original` token remains unresolved in this configuration field.
    async fn preferred_audio_languages_override(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<Vec<String>>> {
        self.preferred_audio_override(ctx).await
    }

    /// Preferred audio languages, in order, after title, library, and facet inheritance.
    /// The `original` token remains unresolved in this configuration field.
    async fn effective_preferred_audio_languages(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<String>> {
        Box::pin(async move {
            if let Some(languages) = self.preferred_audio_override(ctx).await? {
                return Ok(languages);
            }
            app_from_ctx(ctx)?
                .resolve_preferred_audio_languages(
                    None,
                    Some(self.library_id.as_ref()),
                    Some(title_scope_from_facet(self.facet).as_scope_id()),
                )
                .await
                .map_err(to_gql_error)
        })
        .await
    }

    /// Whether the title inherits its library's and then its facet's preferred audio languages.
    async fn inherits_preferred_audio_languages(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        Ok(self.preferred_audio_override(ctx).await?.is_none())
    }

    /// Collections belonging to this title, or an empty list when none are available.
    async fn collections(&self, ctx: &Context<'_>) -> GqlResult<Vec<CollectionPayload>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let collections = loaders
                .collections_for_title
                .load_one(self.id.to_string())
                .await?
                .unwrap_or_default();
            return Ok(collections.into_iter().map(from_collection).collect());
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let collections = app
                .list_collections(&actor, self.id.as_ref())
                .await
                .map_err(to_gql_error)?;
            Ok(collections.into_iter().map(from_collection).collect())
        })
        .await
    }

    /// Series-movie links for this title, or an empty list when none exist.
    async fn series_movie_links(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<SeriesMovieLinkPayload>> {
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let links = loaders
                .series_movie_links_for_title
                .load_one(self.id.to_string())
                .await?
                .unwrap_or_default();
            return Ok(links
                .into_iter()
                .map(|link| from_series_movie_link(&image_app, link))
                .collect());
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let links = app
                .list_series_movie_links(&actor, self.id.as_ref())
                .await
                .map_err(to_gql_error)?;
            Ok(links
                .into_iter()
                .map(|link| from_series_movie_link(&app, link))
                .collect())
        })
        .await
    }

    /// Where this title's film is tracked twice, matched by TMDB movie id: for
    /// a movie, the series movies of shows that hold the same film; for a
    /// series, the movie titles that hold one of its series movies. Titles the
    /// caller cannot view are left out.
    async fn same_film_elsewhere(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<SameFilmPairingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let pairings = app
            .same_film_pairings_for_title(&actor, self.id.as_ref())
            .await
            .map_err(to_gql_error)?;
        let with_file_links = ctx.look_ahead().field("fileLink").exists();
        same_film_pairing_payloads(&app, &actor, pairings, with_file_links).await
    }

    /// Media files for this title that are visible to the caller, or an empty list when none are available.
    async fn media_files(&self, ctx: &Context<'_>) -> GqlResult<Vec<TitleMediaFilePayload>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let files = loaders
                .media_files_for_title
                .load_one(self.id.to_string())
                .await?
                .unwrap_or_default();
            return Ok(files.into_iter().map(from_title_media_file).collect());
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let files = app
                .list_title_media_files(&actor, self.id.as_ref())
                .await
                .map_err(to_gql_error)?;
            Ok(files.into_iter().map(from_title_media_file).collect())
        })
        .await
    }

    /// Wanted scopes for this title, optionally filtered by status and returned as a page without a total count.
    async fn wanted_items(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Optional wanted status filter; omitted includes all statuses.")]
        status: Option<WantedStatusValue>,
        #[graphql(
            desc = "Page size; defaults to 50 and clamps to 1 through 300.",
            default = 50
        )]
        limit: i32,
        #[graphql(
            desc = "Zero-based page offset; defaults to 0 and negative values become 0.",
            default = 0
        )]
        offset: i32,
    ) -> GqlResult<WantedItemsPagePayload> {
        Box::pin(async move {
            if !caller_has_privileged_access(ctx, self.library_id.as_ref()).await? {
                return Ok(WantedItemsPagePayload { items: Vec::new() });
            }
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let limit = relation_page_limit(limit);
            let offset = relation_page_offset(offset);
            let selection = ExplanationSelection::of(
                ctx.look_ahead()
                    .field("items")
                    .field("latestReleaseDecision"),
            );
            let (items, _total_count) = app
                .list_acquisition_scope_states(
                    &actor,
                    AcquisitionScopeStatesQuery {
                        statuses: status
                            .map(|value| value.as_str().to_string())
                            .into_iter()
                            .collect(),
                        media_types: Vec::new(),
                        title_id: Some(self.id.to_string()),
                        library_ids: Vec::new(),
                        title_search: None,
                        latest_decision_codes: Vec::new(),
                        mismatch_recovery_eligible_only: false,
                        limit: i64::from(limit),
                        offset: i64::from(offset),
                        // The page carries no total.
                        skip_total: true,
                    },
                )
                .await
                .map_err(to_gql_error)?;
            Ok(WantedItemsPagePayload {
                items: items
                    .into_iter()
                    .map(|item| from_wanted_item_selecting(item, selection))
                    .collect::<scryer_application::AppResult<Vec<_>>>()
                    .map_err(to_gql_error)?,
            })
        })
        .await
    }

    /// Release decisions for this title with a total count and continuation flag.
    async fn release_decisions(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Page size; defaults to 50 and clamps to 1 through 300.",
            default = 50
        )]
        limit: i64,
        #[graphql(
            desc = "Zero-based page offset; defaults to 0 and negative values become 0.",
            default = 0
        )]
        offset: i32,
    ) -> GqlResult<ReleaseDecisionsPagePayload> {
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let limit = relation_page_limit(limit.min(i64::from(i32::MAX)) as i32);
            let offset = relation_page_offset(offset);
            if !caller_has_privileged_access(ctx, self.library_id.as_ref()).await? {
                return Ok(ReleaseDecisionsPagePayload {
                    items: Vec::new(),
                    total_count: 0,
                    has_more: false,
                });
            }
            let selection = ReleaseDecisionsPageSelection::of(ctx);
            let (decisions, total_count) = app
                .list_release_decisions_page(
                    &actor,
                    ReleaseDecisionsQuery {
                        wanted_item_id: None,
                        title_id: Some(self.id.to_string()),
                        limit: i64::from(limit),
                        offset: i64::from(offset),
                        skip_total: !selection.total,
                    },
                )
                .await
                .map_err(to_gql_error)?;
            let items = decisions
                .into_iter()
                .map(|decision| from_release_decision_selecting(decision, selection.explanation))
                .collect::<scryer_application::AppResult<Vec<_>>>()
                .map_err(to_gql_error)?;
            let has_more = i64::from(offset).saturating_add(items.len() as i64) < total_count;
            Ok(ReleaseDecisionsPagePayload {
                items,
                total_count,
                has_more,
            })
        })
        .await
    }

    /// Queue items associated with this title after the supplied activity filters are applied.
    async fn download_queue_items(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Include all queue activity instead of only active activity; defaults to false."
        )]
        include_all_activity: Option<bool>,
        #[graphql(desc = "Restrict results to history entries; defaults to false.")]
        include_history_only: Option<bool>,
        #[graphql(desc = "Include import activity; defaults to false.")]
        include_import_activity: Option<bool>,
        #[graphql(desc = "Activity-state filter; omitted defaults to ALL.")]
        activity_filter: Option<DownloadActivityFilterValue>,
    ) -> GqlResult<Vec<DownloadQueueItemPayload>> {
        Box::pin(async move {
            if !caller_has_privileged_access(ctx, self.library_id.as_ref()).await? {
                return Ok(Vec::new());
            }
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let items = app
                .list_download_queue_for_title(
                    &actor,
                    self.id.as_ref(),
                    include_all_activity.unwrap_or(false),
                    include_history_only.unwrap_or(false),
                    include_import_activity.unwrap_or(false),
                    activity_filter
                        .unwrap_or(DownloadActivityFilterValue::All)
                        .into_application(),
                )
                .await
                .map_err(to_gql_error)?;
            Ok(items.into_iter().map(from_download_queue_item).collect())
        })
        .await
    }
}

#[ComplexObject]
impl CollectionPayload {
    /// Aggregated live media-file size for this collection.
    async fn size_bytes(&self, ctx: &Context<'_>) -> GqlResult<Option<Long>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders
                .collection_media_size_summary
                .load_one((self.title_id.to_string(), self.id.to_string()))
                .await?;
            return Ok(summary.map(|summary| Long::from(summary.total_size_bytes)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title_id = self.title_id.to_string();
            let collection_id = self.id.to_string();
            let summaries = app
                .list_collection_media_size_summaries(&actor, std::slice::from_ref(&title_id))
                .await
                .map_err(to_gql_error)?;
            Ok(summaries
                .into_iter()
                .find(|summary| summary.collection_id == collection_id)
                .map(|summary| Long::from(summary.total_size_bytes)))
        })
        .await
    }

    /// The season's poster, served by Scryer's image proxy; null when the
    /// season has none. Read only when selected.
    async fn poster_url(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        let app = app_from_ctx(ctx)?;
        let title_id = self.title_id.to_string();
        let collection_id = self.id.to_string();
        let upstream = if let Some(loaders) = loaders_from_ctx(ctx) {
            loaders
                .collection_poster_url
                .load_one((title_id, collection_id.clone()))
                .await?
        } else {
            let actor = actor_from_ctx(ctx)?;
            app.list_collection_poster_urls(&actor, std::slice::from_ref(&title_id))
                .await
                .map_err(to_gql_error)?
                .into_iter()
                .find(|poster| poster.collection_id == collection_id)
                .map(|poster| poster.poster_url)
        };
        Ok(upstream.and_then(|upstream| {
            app.media_image_url(
                Some(&upstream),
                Some(ImageProxyOwnerType::Season),
                Some(&collection_id),
                ImageProxyKind::Poster,
                "w250",
            )
        }))
    }

    /// Size in bytes of the media file associated with this collection, or null when unavailable.
    async fn file_size_bytes(&self, ctx: &Context<'_>) -> GqlResult<Option<Long>> {
        let Some(ordered_path) = self.ordered_path.clone() else {
            return Ok(None);
        };
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let size = app
                .collection_media_size_bytes(&actor, self.title_id.as_ref(), &ordered_path)
                .await
                .map_err(to_gql_error)?;
            Ok(size.map(Long::from))
        })
        .await
    }

    /// Owned-vs-total episode progress for this collection, populated when requested.
    async fn episodes_owned(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(
            collection_episode_progress(ctx, self.title_id.as_str(), self.id.as_str())
                .await?
                .map(|summary| summary.owned_episodes),
        )
    }

    /// Monitored episode count for this collection, populated when requested.
    async fn episodes_monitored(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(
            collection_episode_progress(ctx, self.title_id.as_str(), self.id.as_str())
                .await?
                .map(|summary| summary.monitored_episodes),
        )
    }

    /// Total countable episode count for this collection, populated when requested.
    async fn episodes_total(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(
            collection_episode_progress(ctx, self.title_id.as_str(), self.id.as_str())
                .await?
                .map(|summary| summary.total_episodes),
        )
    }

    /// Total episode records in this collection including uncountable placeholders (TBA/undated), populated when requested.
    async fn episode_records_total(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(
            collection_episode_progress(ctx, self.title_id.as_str(), self.id.as_str())
                .await?
                .map(|summary| summary.episode_records_total),
        )
    }

    /// Episodes in this collection with a file.
    async fn episodes_on_disk(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(
            collection_episode_progress(ctx, self.title_id.as_str(), self.id.as_str())
                .await?
                .map(|summary| summary.episodes_on_disk),
        )
    }

    /// Episodes in this collection expected on disk: each episode that has a
    /// file, or that is monitored and has aired.
    async fn episodes_expected(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(
            collection_episode_progress(ctx, self.title_id.as_str(), self.id.as_str())
                .await?
                .map(|summary| summary.episodes_expected),
        )
    }

    /// Episodes in this collection that have aired, monitored or not, plus any
    /// episode with a file.
    async fn episodes_aired(&self, ctx: &Context<'_>) -> GqlResult<Option<i64>> {
        Ok(
            collection_episode_progress(ctx, self.title_id.as_str(), self.id.as_str())
                .await?
                .map(|summary| summary.episodes_aired),
        )
    }

    /// Parent title for this collection, or null if the title is no longer available to the caller.
    async fn title(&self, ctx: &Context<'_>) -> GqlResult<Option<TitlePayload>> {
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders.title.load_one(self.title_id.to_string()).await?;
            return Ok(title.map(|title| from_title(&image_app, title)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = app
                .get_title(&actor, self.title_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|title| from_title(&app, title));
            Ok(title)
        })
        .await
    }

    /// Episodes belonging to this collection, or an empty list when none are available.
    async fn episodes(&self, ctx: &Context<'_>) -> GqlResult<Vec<EpisodePayload>> {
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let episodes = loaders
                .episodes_for_collection
                .load_one(self.id.to_string())
                .await?
                .unwrap_or_default();
            return Ok(episodes
                .into_iter()
                .map(|episode| from_episode(&image_app, episode))
                .collect());
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let episodes = app
                .list_episodes(&actor, self.id.as_ref())
                .await
                .map_err(to_gql_error)?;
            Ok(episodes
                .into_iter()
                .map(|episode| from_episode(&app, episode))
                .collect())
        })
        .await
    }
}

#[ComplexObject]
impl EpisodePayload {
    /// Aggregated live media-file size for this episode.
    async fn size_bytes(&self, ctx: &Context<'_>) -> GqlResult<Option<Long>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let summary = loaders
                .episode_media_size_summary
                .load_one((self.title_id.to_string(), self.id.to_string()))
                .await?;
            return Ok(summary.map(|summary| Long::from(summary.total_size_bytes)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title_id = self.title_id.to_string();
            let episode_id = self.id.to_string();
            let summaries = app
                .list_episode_media_size_summaries(&actor, std::slice::from_ref(&title_id))
                .await
                .map_err(to_gql_error)?;
            Ok(summaries
                .into_iter()
                .find(|summary| summary.episode_id == episode_id)
                .map(|summary| Long::from(summary.total_size_bytes)))
        })
        .await
    }

    /// Provider-native playback links for this episode, when an exact catalog mapping exists.
    async fn playback_links(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<MediaServerPlaybackLinkPayload>> {
        // Sibling episodes share one read. An episode the batch leaves out is
        // gone or not visible, and the read below says which.
        if let Some(loaders) = loaders_from_ctx(ctx)
            && let Some(links) = loaders
                .episode_playback_links
                .load_one(self.id.to_string())
                .await?
        {
            return Ok(links
                .into_iter()
                .map(from_media_server_playback_link)
                .collect());
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.media_server_playback_links(
            &actor,
            scryer_domain::MediaServerPlaybackEntityKind::Episode,
            self.id.as_ref(),
        )
        .await
        .map(|links| {
            links
                .into_iter()
                .map(from_media_server_playback_link)
                .collect()
        })
        .map_err(to_gql_error)
    }

    /// Parent title for this episode, or null if it is no longer available to the caller.
    async fn parent_title(&self, ctx: &Context<'_>) -> GqlResult<Option<TitlePayload>> {
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders.title.load_one(self.title_id.to_string()).await?;
            return Ok(title.map(|title| from_title(&image_app, title)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = app
                .get_title(&actor, self.title_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|title| from_title(&app, title));
            Ok(title)
        })
        .await
    }

    /// Containing collection when the episode has one, otherwise null.
    async fn collection(&self, ctx: &Context<'_>) -> GqlResult<Option<CollectionPayload>> {
        let Some(collection_id) = self.collection_id.as_deref() else {
            return Ok(None);
        };
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let collection = loaders
                .collection
                .load_one(collection_id.to_string())
                .await?;
            return Ok(collection.map(from_collection));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let collection = app
                .get_collection(&actor, collection_id)
                .await
                .map_err(to_gql_error)?
                .map(from_collection);
            Ok(collection)
        })
        .await
    }

    /// Acquisition state for this episode, or null when no wanted state exists.
    async fn wanted_item(&self, ctx: &Context<'_>) -> GqlResult<Option<WantedItemPayload>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let state = loaders
                .title_wanted_item
                .load_one((self.title_id.to_string(), self.id.to_string()))
                .await?;
            let selection = wanted_item_explanation_selection(ctx);
            return state
                .map(|item| from_wanted_item_selecting(item, selection))
                .transpose()
                .map_err(to_gql_error);
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            // The batch read silently drops titles outside the caller's
            // privileged libraries, matching the loader path above.
            let wanted_item = app
                .get_title_wanted_items_for_titles(&actor, std::slice::from_ref(&*self.title_id))
                .await
                .map_err(to_gql_error)?
                .into_iter()
                .find(|state| state.episode_id.as_deref() == Some(self.id.as_str()))
                .map(|item| {
                    from_wanted_item_selecting(item, wanted_item_explanation_selection(ctx))
                })
                .transpose()
                .map_err(to_gql_error)?;
            Ok(wanted_item)
        })
        .await
    }

    /// Media readiness for this episode, including missing and unmonitored states.
    async fn media_availability(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<EpisodeMediaAvailabilityPayload> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let availability = loaders
                .episode_media_availability
                .load_one((self.title_id.to_string(), self.id.to_string()))
                .await?;
            return Ok(availability
                .map(from_episode_media_availability)
                .unwrap_or_else(|| fallback_episode_media_availability(self.monitored)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let availability = app
                .list_episode_media_availability(&actor, std::slice::from_ref(&*self.title_id))
                .await
                .map_err(to_gql_error)?
                .into_iter()
                .find(|summary| summary.episode_id == self.id.as_ref());
            Ok(availability
                .map(from_episode_media_availability)
                .unwrap_or_else(|| fallback_episode_media_availability(self.monitored)))
        })
        .await
    }

    /// Media files associated with this episode, or an empty list when none are available.
    async fn media_files(&self, ctx: &Context<'_>) -> GqlResult<Vec<TitleMediaFilePayload>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let files = loaders
                .episode_media_files
                .load_one((self.title_id.to_string(), self.id.to_string()))
                .await?
                .unwrap_or_default();
            return Ok(files.into_iter().map(from_title_media_file).collect());
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let files = app
                .list_episode_media_files(&actor, self.title_id.as_ref(), self.id.as_ref())
                .await
                .map_err(to_gql_error)?;
            Ok(files.into_iter().map(from_title_media_file).collect())
        })
        .await
    }
}

#[ComplexObject]
impl TitleMediaFilePayload {
    /// Whether the file is an encode produced from another file. An encode is
    /// ranked on the upgrade ladder by its source.
    async fn transcoded(&self) -> bool {
        self.source.is_some()
    }

    /// The file this one was produced from, or null when it was not produced
    /// from another file. Read with the file's row; selecting it costs no
    /// further reads.
    async fn source(&self) -> Option<crate::types::MediaFileSourcePayload> {
        self.source
            .as_deref()
            .map(crate::mappers::from_media_file_source)
    }

    /// The title's quality profile this file is kept under.
    async fn quality_profile(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<QualityProfileAssignmentPayload> {
        quality_profile_assignment(ctx, self.title_id.as_str(), &self.profile_slot).await
    }

    /// Read saved evidence and its freshness; reading never runs the scorer.
    async fn current_score_evaluation(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<FileScoreEvaluationPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .media_file_score_evaluation(&actor, self.id.as_str())
            .await
            .map_err(to_gql_error)?
            .map(Into::into))
    }

    /// Parent title for this media file, or null if it is no longer available to the caller.
    async fn title(&self, ctx: &Context<'_>) -> GqlResult<Option<TitlePayload>> {
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders.title.load_one(self.title_id.to_string()).await?;
            return Ok(title.map(|title| from_title(&image_app, title)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = app
                .get_title(&actor, self.title_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|title| from_title(&app, title));
            Ok(title)
        })
        .await
    }

    /// Episode represented by this file, or null for title-level media.
    async fn episode(&self, ctx: &Context<'_>) -> GqlResult<Option<EpisodePayload>> {
        let Some(episode_id) = self.episode_id.as_deref() else {
            return Ok(None);
        };
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let episode = loaders.episode.load_one(episode_id.to_string()).await?;
            return Ok(episode.map(|episode| from_episode(&image_app, episode)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let episode = app
                .get_episode(&actor, episode_id)
                .await
                .map_err(to_gql_error)?
                .map(|episode| from_episode(&app, episode));
            Ok(episode)
        })
        .await
    }
}

#[ComplexObject]
impl MediaIssuePayload {
    /// Title of the reported file, or null when it is no longer available to the caller.
    async fn title(&self, ctx: &Context<'_>) -> GqlResult<Option<TitlePayload>> {
        let app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders.title.load_one(self.title_id.to_string()).await?;
            return Ok(title.map(|title| from_title(&app, title)));
        }
        Box::pin(async move {
            let actor = actor_from_ctx(ctx)?;
            let title = app
                .get_title(&actor, self.title_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|title| from_title(&app, title));
            Ok(title)
        })
        .await
    }

    /// Episodes of the reported file, in report order; an episode that is
    /// gone or not visible to the caller is left out.
    async fn affected_episodes(&self, ctx: &Context<'_>) -> GqlResult<Vec<EpisodePayload>> {
        if self.affected_episode_ids.is_empty() {
            return Ok(Vec::new());
        }
        let app = app_from_ctx(ctx)?;
        let ids: Vec<String> = self
            .affected_episode_ids
            .iter()
            .map(|id| id.to_string())
            .collect();
        let mut episodes = match loaders_from_ctx(ctx) {
            Some(loaders) => loaders.episode.load_many(ids.iter().cloned()).await?,
            None => app
                .get_episodes_by_ids(&actor_from_ctx(ctx)?, &ids)
                .await
                .map_err(to_gql_error)?
                .into_iter()
                .map(|episode| (episode.id.clone(), episode))
                .collect(),
        };
        Ok(ids
            .iter()
            .filter_map(|id| episodes.remove(id))
            .map(|episode| from_episode(&app, episode))
            .collect())
    }
}

#[ComplexObject]
impl WantedItemPayload {
    /// The title's quality profile this scope is wanted for. Search, pause
    /// and resume of this item act for this profile.
    async fn quality_profile(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<QualityProfileAssignmentPayload> {
        quality_profile_assignment(ctx, self.title_id.as_str(), &self.profile_slot).await
    }

    /// Title targeted by this wanted scope, or null when it is no longer available to the caller.
    async fn title(&self, ctx: &Context<'_>) -> GqlResult<Option<TitlePayload>> {
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders.title.load_one(self.title_id.to_string()).await?;
            return Ok(title.map(|title| from_title(&image_app, title)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = app
                .get_title(&actor, self.title_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|title| from_title(&app, title));
            Ok(title)
        })
        .await
    }

    /// Collection targeted by this scope, or null when the scope is not collection-based.
    async fn collection(&self, ctx: &Context<'_>) -> GqlResult<Option<CollectionPayload>> {
        let Some(collection_id) = self.collection_id.as_deref() else {
            return Ok(None);
        };
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let collection = loaders
                .collection
                .load_one(collection_id.to_string())
                .await?;
            return Ok(collection.map(from_collection));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let collection = app
                .get_collection(&actor, collection_id)
                .await
                .map_err(to_gql_error)?
                .map(from_collection);
            Ok(collection)
        })
        .await
    }

    /// Episode targeted by this scope, or null for title, collection, and series-movie scopes.
    async fn episode(&self, ctx: &Context<'_>) -> GqlResult<Option<EpisodePayload>> {
        let Some(episode_id) = self.episode_id.as_deref() else {
            return Ok(None);
        };
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let episode = loaders.episode.load_one(episode_id.to_string()).await?;
            return Ok(episode.map(|episode| from_episode(&image_app, episode)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let episode = app
                .get_episode(&actor, episode_id)
                .await
                .map_err(to_gql_error)?
                .map(|episode| from_episode(&app, episode));
            Ok(episode)
        })
        .await
    }

    /// Release decisions for this wanted scope with a total count and continuation flag.
    async fn release_decisions(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Page size; defaults to 50 and clamps to 1 through 300.",
            default = 50
        )]
        limit: i64,
        #[graphql(
            desc = "Zero-based page offset; defaults to 0 and negative values become 0.",
            default = 0
        )]
        offset: i32,
    ) -> GqlResult<ReleaseDecisionsPagePayload> {
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let limit = relation_page_limit(limit.min(i64::from(i32::MAX)) as i32);
            let offset = relation_page_offset(offset);
            let selection = ReleaseDecisionsPageSelection::of(ctx);
            let (decisions, total_count) = app
                .list_release_decisions_page(
                    &actor,
                    ReleaseDecisionsQuery {
                        wanted_item_id: Some(self.id.to_string()),
                        title_id: None,
                        limit: i64::from(limit),
                        offset: i64::from(offset),
                        skip_total: !selection.total,
                    },
                )
                .await
                .map_err(to_gql_error)?;
            let items = decisions
                .into_iter()
                .map(|decision| from_release_decision_selecting(decision, selection.explanation))
                .collect::<scryer_application::AppResult<Vec<_>>>()
                .map_err(to_gql_error)?;
            let has_more = i64::from(offset).saturating_add(items.len() as i64) < total_count;
            Ok(ReleaseDecisionsPagePayload {
                items,
                total_count,
                has_more,
            })
        })
        .await
    }

    /// Pending releases for this wanted scope with a total count and continuation flag.
    async fn pending_releases(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Page size; defaults to 50 and clamps to 1 through 300.",
            default = 50
        )]
        limit: i32,
        #[graphql(
            desc = "Zero-based page offset; defaults to 0 and negative values become 0.",
            default = 0
        )]
        offset: i32,
    ) -> GqlResult<PendingReleasesPayload> {
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let limit = relation_page_limit(limit);
            let offset = relation_page_offset(offset);
            let (releases, total) = app
                .list_pending_releases_for_wanted_item_page(
                    &actor,
                    self.id.as_ref(),
                    i64::from(limit),
                    i64::from(offset),
                )
                .await
                .map_err(to_gql_error)?;
            let total_count = total.min(i64::from(i32::MAX)) as i32;
            let items = releases
                .into_iter()
                .map(from_pending_release)
                .collect::<Vec<_>>();
            let has_more =
                i64::from(offset).saturating_add(items.len() as i64) < i64::from(total_count);
            Ok(PendingReleasesPayload {
                items,
                has_more,
                total_count,
            })
        })
        .await
    }
}

#[ComplexObject]
impl ReleaseDecisionPayload {
    /// The title's quality profile the release was judged for: that of the
    /// wanted scope it was judged for. Null when that scope is no longer
    /// available to the caller.
    async fn quality_profile(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<QualityProfileAssignmentPayload>> {
        let item = if let Some(loaders) = loaders_from_ctx(ctx) {
            loaders
                .wanted_item
                .load_one(self.wanted_item_id.to_string())
                .await?
        } else {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            app.get_wanted_item(&actor, self.wanted_item_id.as_ref())
                .await
                .map_err(to_gql_error)?
        };
        let Some(item) = item else {
            return Ok(None);
        };
        quality_profile_assignment(ctx, &item.title_id, &item.profile_slot)
            .await
            .map(Some)
    }

    /// Title associated with this release decision, or null when it is no longer available to the caller.
    async fn title(&self, ctx: &Context<'_>) -> GqlResult<Option<TitlePayload>> {
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders.title.load_one(self.title_id.to_string()).await?;
            return Ok(title.map(|title| from_title(&image_app, title)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = app
                .get_title(&actor, self.title_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|title| from_title(&app, title));
            Ok(title)
        })
        .await
    }

    /// Wanted scope evaluated by this decision, or null when it is no longer available to the caller.
    async fn wanted_item(&self, ctx: &Context<'_>) -> GqlResult<Option<WantedItemPayload>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let item = loaders
                .wanted_item
                .load_one(self.wanted_item_id.to_string())
                .await?;
            let selection = wanted_item_explanation_selection(ctx);
            return item
                .map(|item| from_wanted_item_selecting(item, selection))
                .transpose()
                .map_err(to_gql_error);
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let item = app
                .get_wanted_item(&actor, self.wanted_item_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|item| {
                    from_wanted_item_selecting(item, wanted_item_explanation_selection(ctx))
                })
                .transpose()
                .map_err(to_gql_error)?;
            Ok(item)
        })
        .await
    }
}

#[ComplexObject]
impl DownloadQueueItemPayload {
    /// Failed local extraction attempt that can accept a replacement password.
    async fn password_retry_import_id(&self, ctx: &Context<'_>) -> GqlResult<Option<ID>> {
        if !matches!(
            self.import_status,
            Some(ImportStatusValue::Failed | ImportStatusValue::Skipped)
        ) {
            return Ok(None);
        }
        let Some(download_id) = self.download_id.as_deref() else {
            return Ok(None);
        };
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.password_retry_import_id_for_download(
            &actor,
            download_id,
            &scryer_application::ClientJobLocator::new(
                Some(self.client_id.as_str()),
                &self.client_type,
                &self.download_client_item_id,
            ),
        )
        .await
        .map(|id| id.map(Into::into))
        .map_err(to_gql_error)
    }

    /// Held sources of this download, with every title and the reason they are held, when the viewer may release them.
    async fn held_import_sources(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<HeldImportSourcesPayload>> {
        if !matches!(self.import_status, Some(ImportStatusValue::Completed)) {
            return Ok(None);
        }
        let source = scryer_application::ClientJobLocator::new(
            Some(self.client_id.as_str()),
            &self.client_type,
            &self.download_client_item_id,
        );
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let offer = loaders.held_sources_offer.load_one(source).await?;
            return Ok(offer.map(Into::into));
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.held_sources_release_for_download(&actor, &source)
            .await
            .map(|offer| offer.map(Into::into))
            .map_err(to_gql_error)
    }

    /// Acquisition scope for this queue item, or its episode scope when no more specific scope is available.
    async fn queue_scope(&self, ctx: &Context<'_>) -> GqlResult<Option<QueueDownloadScopePayload>> {
        Box::pin(async move {
            let client_type = self.client_type.trim();
            let download_client_item_id = self.download_client_item_id.trim();
            if client_type.is_empty() || download_client_item_id.is_empty() {
                return Ok(self
                    .episode_id
                    .as_ref()
                    .map(|episode_id| QueueDownloadScopePayload::episode(episode_id.clone())));
            }

            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let client_id = self.client_id.trim();
            let client_id = if client_id.is_empty() {
                None
            } else {
                Some(client_id)
            };
            let scope = app
                .find_download_queue_scope(&actor, client_id, client_type, download_client_item_id)
                .await
                .map_err(to_gql_error)?;

            Ok(scope.map(from_submission_scope).or_else(|| {
                self.episode_id
                    .as_ref()
                    .map(|episode_id| QueueDownloadScopePayload::episode(episode_id.clone()))
            }))
        })
        .await
    }

    /// Caller-visible matched title, or null when the queue item is unmatched or inaccessible.
    async fn title(&self, ctx: &Context<'_>) -> GqlResult<Option<TitlePayload>> {
        let Some(title_id) = self.title_id.as_deref() else {
            return Ok(None);
        };
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders
                .title_for_management
                .load_one(title_id.to_string())
                .await?;
            return Ok(title.map(|title| from_title(&image_app, title)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = app
                .get_title_for_management(&actor, title_id)
                .await
                .map_err(to_gql_error)?
                .map(|title| from_title(&app, title));
            Ok(title)
        })
        .await
    }
}

#[ComplexObject]
impl PendingReleasePayload {
    /// The title's quality profile the release is held for: that of the
    /// wanted scope it waits on.
    async fn quality_profile(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<QualityProfileAssignmentPayload> {
        quality_profile_assignment(ctx, self.title_id.as_str(), &self.profile_slot).await
    }

    /// Title associated with this pending release, or null when it is no longer available to the caller.
    async fn title(&self, ctx: &Context<'_>) -> GqlResult<Option<TitlePayload>> {
        let image_app = app_from_ctx(ctx)?;
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders
                .title_for_management
                .load_one(self.title_id.to_string())
                .await?;
            return Ok(title.map(|title| from_title(&image_app, title)));
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = app
                .get_title_for_management(&actor, self.title_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|title| from_title(&app, title));
            Ok(title)
        })
        .await
    }

    /// Wanted scope holding this release, or null when it is no longer available to the caller.
    async fn wanted_item(&self, ctx: &Context<'_>) -> GqlResult<Option<WantedItemPayload>> {
        if let Some(loaders) = loaders_from_ctx(ctx) {
            let item = loaders
                .wanted_item_for_management
                .load_one(self.wanted_item_id.to_string())
                .await?;
            let selection = wanted_item_explanation_selection(ctx);
            return item
                .map(|item| from_wanted_item_selecting(item, selection))
                .transpose()
                .map_err(to_gql_error);
        }
        Box::pin(async move {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let wanted_item = app
                .get_wanted_item_for_management(&actor, self.wanted_item_id.as_ref())
                .await
                .map_err(to_gql_error)?
                .map(|item| {
                    from_wanted_item_selecting(item, wanted_item_explanation_selection(ctx))
                })
                .transpose()
                .map_err(to_gql_error)?;
            Ok(wanted_item)
        })
        .await
    }
}
