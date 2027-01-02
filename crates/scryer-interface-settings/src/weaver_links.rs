use crate::resolve::*;
use chrono::{DateTime, Utc};
use graphql_turbo::{Context, Enum, ID, Object, Result as GqlResult, SimpleObject};

/// Whether a Weaver download client can be linked to Scryer.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub(crate) enum WeaverLinkAvailabilityValue {
    /// The Weaver can be linked.
    Available,
    /// The Weaver offers no linking; use an API key.
    NotAvailable,
    /// The Weaver did not answer, so whether it offers linking is unknown.
    Unreachable,
}

/// What a link may do at Weaver. Each scope includes those before it.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub(crate) enum WeaverLinkScopeValue {
    /// Read the queue and history.
    Read,
    /// Read, and add and manage downloads.
    Control,
    /// Everything, including settings.
    Admin,
}

/// Why a link cannot be used until the operator connects again.
#[derive(SimpleObject)]
pub(crate) struct WeaverLinkProblemPayload {
    /// Stable reason code, starting with WEAVER_LINK_.
    pub(crate) reason: String,
    /// The reason as an English sentence.
    pub(crate) message: String,
}

/// The link of a Weaver download client, used in place of an API key.
#[derive(SimpleObject)]
pub(crate) struct WeaverLinkPayload {
    /// What the link may do at Weaver.
    pub(crate) scope: WeaverLinkScopeValue,
    /// UTC time the link was made.
    pub(crate) linked_at: DateTime<Utc>,
    /// Why the link cannot be used, or null when it works.
    pub(crate) problem: Option<WeaverLinkProblemPayload>,
}

/// A started connection to a Weaver.
#[derive(SimpleObject)]
struct StartWeaverLinkPayload {
    /// Address at Weaver to open in the browser that made this request.
    authorization_url: String,
}

/// Result of removing a Weaver link.
#[derive(SimpleObject)]
struct UnlinkWeaverPayload {
    /// The download client that has no link now.
    client_id: ID,
}

#[derive(Default)]
pub struct WeaverLinkQueries;

#[Object]
impl WeaverLinkQueries {
    /// The link of a Weaver download client, or null when it has none.
    async fn weaver_link(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Weaver download client to read.")] client_id: ID,
    ) -> GqlResult<Option<WeaverLinkPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        Ok(app
            .weaver_link(&actor, client_id.as_str())
            .await
            .map_err(to_gql_error)?
            .map(Into::into))
    }

    /// Asks a Weaver download client whether it can be linked.
    async fn weaver_link_availability(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Weaver download client to ask.")] client_id: ID,
    ) -> GqlResult<WeaverLinkAvailabilityValue> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.weaver_link_availability(&actor, client_id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }
}

#[derive(Default)]
pub struct WeaverLinkMutations;

#[Object]
impl WeaverLinkMutations {
    /// Starts linking a Weaver download client. The answer sets a cookie, so
    /// only the browser that asked can finish at Weaver and return.
    async fn start_weaver_link(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Weaver download client to link.")] client_id: ID,
    ) -> GqlResult<StartWeaverLinkPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        let origin = request_public_origin_from_ctx(ctx);
        let start = app
            .start_weaver_link(&actor, client_id.as_str(), origin.as_deref())
            .await
            .map_err(to_gql_error)?;
        ctx.append_http_header(
            "set-cookie",
            weaver_link_cookie(
                &app.public_url_runtime().addressing().base_path,
                &start.browser_binding,
                LINK_COOKIE_MAX_AGE_SECS,
                start.secure,
            ),
        );
        Ok(StartWeaverLinkPayload {
            authorization_url: start.authorization_url,
        })
    }

    /// Removes a Weaver download client's link, here and at Weaver. A saved
    /// API key is used again.
    async fn unlink_weaver(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Weaver download client to unlink.")] client_id: ID,
    ) -> GqlResult<UnlinkWeaverPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        app.unlink_weaver(&actor, client_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(UnlinkWeaverPayload { client_id })
    }
}
