use async_graphql::{Context, ID, Object, Result as GqlResult};

use crate::context::{actor_from_ctx, app_from_ctx, to_gql_error};
use crate::query::from_interactive_release_search_snapshot;
use crate::types::*;

#[derive(Default)]
pub(crate) struct InteractiveSearchMutations;

#[Object]
impl InteractiveSearchMutations {
    /// Start a background interactive release-search job for the requested scopes.
    /// A title with a season and no episode searches the whole season as a season pack.
    /// Results accumulate as indexers complete, and a new search cancels the caller's running job for the same scope.
    async fn start_interactive_release_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Either a title (with an optional series-movie link, a season alone for the whole season, or a season and episode) or a raw query, plus an optional indexer restriction, categories and limit."
        )]
        input: SearchReleasesInput,
    ) -> GqlResult<InteractiveReleaseSearchPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let SearchReleasesInput {
            title_id,
            series_movie_link_id,
            season,
            episode,
            limit,
            aggregate_page_size,
            query,
            indexer_ids,
            categories,
            quality_profile_key,
        } = input;
        let request = scryer_application::InteractiveReleaseSearchRequest {
            title_id: title_id.map(String::from),
            series_movie_link_id: series_movie_link_id.map(String::from),
            season,
            episode,
            limit,
            aggregate_page_size,
            query,
            indexer_ids: indexer_ids
                .map(|ids| ids.into_iter().map(String::from).collect::<Vec<_>>()),
            categories,
            profile_slot: quality_profile_key.filter(|key| !key.trim().is_empty()),
        };
        let snapshot = app
            .start_interactive_release_search(&actor, request)
            .await
            .map_err(to_gql_error)?;
        Ok(from_interactive_release_search_snapshot(snapshot))
    }

    /// Fetch the following page of a `query` interactive release search.
    async fn continue_interactive_release_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Opaque `nextCursor` returned by the previous page of the search.")]
        after: String,
        #[graphql(
            default = 100,
            desc = "Merged results per page from 1 through 100; defaults to 100."
        )]
        first: Option<i32>,
    ) -> GqlResult<InteractiveReleaseSearchPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let snapshot = app
            .continue_interactive_release_search_cursor(
                &actor,
                &after,
                first.unwrap_or(100).clamp(1, 100) as usize,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_interactive_release_search_snapshot(snapshot))
    }

    /// Cancel a running interactive release-search job.
    async fn cancel_interactive_release_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Interactive release-search job identity to cancel.")] id: ID,
    ) -> GqlResult<CancelInteractiveReleaseSearchPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let accepted = app
            .cancel_interactive_release_search(&actor, id.as_ref())
            .await
            .map_err(to_gql_error)?;
        Ok(CancelInteractiveReleaseSearchPayload { id, accepted })
    }

    /// Mint a candidate token for one release of an interactive search, bound to the chosen title
    /// and season/episode target, so it can be queued with the existing download mutations.
    async fn issue_interactive_release_candidate_token(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Search job, release download URL, and the title (with optional season and episode) the release is assigned to."
        )]
        input: IssueInteractiveReleaseCandidateTokenInput,
    ) -> GqlResult<IndexerSearchResultPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let IssueInteractiveReleaseCandidateTokenInput {
            search_id,
            download_url,
            title_id,
            season,
            episode,
            quality_profile_key,
        } = input;
        let profile_slot = scryer_application::parse_quality_profile_key(
            quality_profile_key.as_deref().unwrap_or_default(),
        )
        .map_err(to_gql_error)?;
        let result = app
            .issue_interactive_release_candidate_token_for_profile(
                &actor,
                search_id.as_ref(),
                &download_url,
                title_id.as_ref(),
                season,
                episode,
                &profile_slot,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(crate::mappers::from_search_result(result))
    }

    /// Submit an interactive-search release without binding a catalog title.
    async fn queue_unlinked_release(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Search job, release download URL, and the enabled download client the release is handed to."
        )]
        input: QueueUnlinkedReleaseInput,
    ) -> GqlResult<QueueUnlinkedReleasePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        scryer_interface_acquisition::queue_unlinked_release(&app, &actor, input).await
    }
}
