use async_graphql::{Context, Object, Result as GqlResult};
use scryer_interface_core::toast_history::ToastHistoryStore;
use std::time::SystemTime;

use crate::context::actor_from_ctx;
use crate::types::{RecordToastInput, ToastHistoryPayload};

#[derive(Default)]
pub struct ToastHistoryMutations;

#[Object]
impl ToastHistoryMutations {
    /// Add a toast that left the screen to the signed-in user's history. The newest 100 are kept until the server restarts.
    async fn record_toast(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The toast to record.")] input: RecordToastInput,
    ) -> GqlResult<ToastHistoryPayload> {
        let actor = actor_from_ctx(ctx)?;
        let store = ctx.data::<ToastHistoryStore>()?;
        Ok(store
            .record(&actor.id, input.into(), SystemTime::now())
            .into())
    }

    /// Mark the named entries of the signed-in user's toast history as seen.
    async fn mark_toasts_seen(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Keys of the entries the user has seen; keys no longer listed are ignored."
        )]
        keys: Vec<String>,
    ) -> GqlResult<ToastHistoryPayload> {
        let actor = actor_from_ctx(ctx)?;
        let store = ctx.data::<ToastHistoryStore>()?;
        Ok(store.mark_seen(&actor.id, &keys).into())
    }

    /// Remove one entry from the signed-in user's toast history.
    async fn remove_toast(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Key of the entry to remove.")] key: String,
    ) -> GqlResult<ToastHistoryPayload> {
        let actor = actor_from_ctx(ctx)?;
        let store = ctx.data::<ToastHistoryStore>()?;
        Ok(store.remove(&actor.id, &key).into())
    }

    /// Remove every entry from the signed-in user's toast history.
    async fn clear_toast_history(&self, ctx: &Context<'_>) -> GqlResult<ToastHistoryPayload> {
        let actor = actor_from_ctx(ctx)?;
        let store = ctx.data::<ToastHistoryStore>()?;
        Ok(store.clear(&actor.id).into())
    }
}
