use async_graphql::{Context, Object, Result as GqlResult};

use crate::context::{actor_from_ctx, app_from_ctx, to_gql_error};
use crate::mappers::from_discovery_dismissal_outcome;
use crate::types::{
    DismissMyDiscoveryItemsInput, DismissMyDiscoveryItemsPayload, RestoreMyDiscoveryItemsPayload,
};

#[derive(Default)]
pub struct DiscoveryMutations;

/// Every operation here acts on the signed-in user's own list; none takes a
/// user id.
#[Object]
impl DiscoveryMutations {
    /// Leave titles out of what discovery suggests to the signed-in user. Other users are not affected.
    async fn dismiss_my_discovery_items(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Titles to leave out.")] input: DismissMyDiscoveryItemsInput,
    ) -> GqlResult<DismissMyDiscoveryItemsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let outcome = app
            .dismiss_my_discovery_items(
                &actor,
                &input.target_keys,
                input.skip_unknown.unwrap_or_default(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(from_discovery_dismissal_outcome(outcome))
    }

    /// Let discovery suggest titles the signed-in user left out again.
    async fn restore_my_discovery_items(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Discovery target keys to bring back, at most 200; keys that were not left out are ignored."
        )]
        target_keys: Vec<String>,
    ) -> GqlResult<RestoreMyDiscoveryItemsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let restored = app
            .restore_my_discovery_items(&actor, &target_keys)
            .await
            .map_err(to_gql_error)?;
        Ok(RestoreMyDiscoveryItemsPayload {
            restored_count: i32::try_from(restored).unwrap_or(i32::MAX),
        })
    }

    /// Let discovery suggest every title the signed-in user left out again.
    async fn restore_all_my_discovery_items(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<RestoreMyDiscoveryItemsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let restored = app
            .restore_all_my_discovery_items(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(RestoreMyDiscoveryItemsPayload {
            restored_count: i32::try_from(restored).unwrap_or(i32::MAX),
        })
    }
}
