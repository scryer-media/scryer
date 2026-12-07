use async_graphql::{Context, ID, MaybeUndefined, Object, Result as GqlResult};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use scryer_application::AppError;
use scryer_application::overlays::{MAX_COLLECTION_LOGO_BYTES, reasons};

use crate::context::{actor_from_ctx, app_from_ctx, to_gql_error};
use crate::types::{
    OverlaySettingsPayload, OverlayTemplatePayload, PlexCollectionPosterInput,
    SaveOverlayTemplateInput, SetOverlayLibraryInput, UpdateOverlaySettingsInput,
};

/// Poster overlay changes, which require catalog settings permission, and Plex
/// list collections, which require list management permission.
#[derive(Default)]
pub struct OverlayMutations;

#[Object]
impl OverlayMutations {
    /// Turn poster and episode overlays on or off for a library and choose
    /// its template. Enabling starts a render pass; disabling serves
    /// originals at once.
    async fn set_overlay_library(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The library, whether overlays are on, and its template.")]
        input: SetOverlayLibraryInput,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_poster_overlay_library(
            &actor,
            input.library_id.as_str(),
            input.enabled,
            input.episodes_enabled,
            input.template_id.as_ref().map(|id| id.as_str()),
            match &input.episode_template_id {
                MaybeUndefined::Undefined => None,
                MaybeUndefined::Null => Some(None),
                MaybeUndefined::Value(id) => Some(Some(id.as_str())),
            },
        )
        .await
        .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Change the safety-net reconcile interval, whether lifecycle deletion
    /// dates show on posters, and the template or built-in style drawn as
    /// the countdown.
    async fn update_overlay_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The complete new settings.")] input: UpdateOverlaySettingsInput,
    ) -> GqlResult<OverlaySettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let interval = u64::try_from(input.reconcile_interval_seconds).unwrap_or(0);
        let countdown_template_id = match input.countdown_template_id {
            MaybeUndefined::Undefined => None,
            MaybeUndefined::Null => Some(None),
            MaybeUndefined::Value(id) => Some(Some(id.0)),
        };
        let settings = app
            .update_poster_overlay_settings(
                &actor,
                interval,
                input.show_deletion_dates,
                countdown_template_id,
                input.countdown_style.map(Into::into),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(settings.into())
    }

    /// Turn poster push on or off for one Plex, Jellyfin or Emby connection.
    /// Turning it on starts a pass; turning it off puts back the server's
    /// own posters on a later pass. Requires catalog settings management.
    async fn set_poster_push_connection(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The media-server connection.")] connection_id: ID,
        #[graphql(desc = "Whether rendered posters are pushed to it.")] enabled: bool,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_poster_push_connection(&actor, connection_id.as_str(), enabled)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Create a poster or episode template, or replace one when `id` is
    /// given. Posters or episode images drawn with it are drawn again.
    async fn save_overlay_template(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The template to create or replace.")] input: SaveOverlayTemplateInput,
    ) -> GqlResult<OverlayTemplatePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let template = app
            .save_poster_overlay_template(
                &actor,
                input.id.as_ref().map(|id| id.as_str()),
                &input.name,
                &input.svg,
                input.shape.map(Into::into),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(template.into())
    }

    /// Delete a template. Libraries using it fall back to the built-in
    /// poster or episode template.
    async fn delete_overlay_template(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The template to delete.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.delete_poster_overlay_template(&actor, id.as_str())
            .await
            .map_err(to_gql_error)
    }

    /// Start a pass over every enabled library. Posters whose inputs are
    /// unchanged are skipped.
    async fn rebuild_overlays(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.request_poster_overlay_rebuild(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Disable overlays in every library and serve every original poster
    /// again. Returns how many posters were reverted.
    async fn revert_all_overlays(&self, ctx: &Context<'_>) -> GqlResult<i32> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let reverted = app
            .revert_all_poster_overlays(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(i32::try_from(reverted).unwrap_or(i32::MAX))
    }

    /// Mirror a public list into Plex as a collection named after it, or
    /// stop. Stopping takes the list's items back out of the collection.
    /// Requires list management permission.
    async fn set_plex_collection_list(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The public list.")] subscription_id: ID,
        #[graphql(desc = "Whether the list is mirrored into Plex.")] enabled: bool,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_plex_collection_list(&actor, subscription_id.as_str(), enabled)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Move a mirrored list one place up or down inside its provider's block
    /// of Plex sort numbers. Requires list management permission.
    async fn move_plex_collection_list(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The mirrored public list.")] subscription_id: ID,
        #[graphql(desc = "Up towards the provider's first number, else down.")] up: bool,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.move_plex_collection_list(&actor, subscription_id.as_str(), up)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Move a provider's whole block of collections one block up or down,
    /// trading places with the provider there. Requires list management
    /// permission.
    async fn move_plex_collection_provider(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The list provider, such as `imdb`.")] provider: String,
        #[graphql(desc = "Up towards `!1000_`, else down.")] up: bool,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.move_plex_collection_provider(&actor, &provider, up)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Choose a mirrored list's collection poster, then sync it to Plex.
    /// Requires list management permission.
    async fn set_plex_collection_poster(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The poster design.")] input: PlexCollectionPosterInput,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let logo = input.logo_choice().map_err(to_gql_error)?;
        app.set_plex_collection_poster(
            &actor,
            input.subscription_id.as_str(),
            input.enabled,
            input.background.as_deref(),
            input.text.as_deref(),
            logo,
        )
        .await
        .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Upload a PNG, JPEG or WebP image (at most
    /// `overlayLimits.collectionLogoMaxBytes`) as a mirrored list's
    /// collection poster logo, replacing any earlier one, then sync. Choose
    /// it with `logoSource: "custom"`. Requires list management permission.
    async fn upload_plex_collection_logo(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The mirrored public list.")] subscription_id: ID,
        #[graphql(desc = "The image, base64-encoded.")] image_base64: String,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        // Base64 of the largest logo plus slack for padding and whitespace.
        if image_base64.len() > MAX_COLLECTION_LOGO_BYTES / 2 * 3 {
            return Err(to_gql_error(AppError::validation_refused(
                reasons::COLLECTION_LOGO_TOO_LARGE,
                format!(
                    "the image may be at most {} MB",
                    MAX_COLLECTION_LOGO_BYTES / (1024 * 1024)
                ),
            )));
        }
        let bytes = BASE64.decode(image_base64.trim()).map_err(|_| {
            to_gql_error(AppError::validation_refused(
                reasons::COLLECTION_LOGO_UNSUPPORTED,
                "the image is not base64",
            ))
        })?;
        app.upload_plex_collection_logo(&actor, subscription_id.as_str(), bytes)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Sync every mirrored list into its Plex collection now. Requires list
    /// management permission.
    async fn sync_plex_collections(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.request_plex_collection_sync(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }
}
