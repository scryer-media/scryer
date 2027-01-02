use crate::context::{actor_from_ctx, app_from_ctx, to_gql_error};
use crate::types::*;
use graphql_turbo::{Context, Result as GqlResult};

pub(crate) async fn library_added_quality_profiles(
    ctx: &Context<'_>,
    library_id: &str,
) -> GqlResult<Vec<LibraryQualityProfilePayload>> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    Ok(app
        .list_library_profile_slot_views(&actor, library_id)
        .await
        .map_err(to_gql_error)?
        .into_iter()
        .map(Into::into)
        .collect())
}

pub(crate) async fn title_quality_profiles(
    ctx: &Context<'_>,
    title_id: &str,
) -> GqlResult<Vec<TitleQualityProfilePayload>> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    Ok(app
        .title_quality_profiles(&actor, &[title_id.to_string()])
        .await
        .map_err(to_gql_error)?
        .remove(title_id)
        .unwrap_or_default()
        .into_iter()
        .map(Into::into)
        .collect())
}
