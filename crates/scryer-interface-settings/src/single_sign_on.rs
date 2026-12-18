//! Single sign-on: the provider's settings, the sign-in page's option, and
//! trading the callback's one-time codes for sessions.

use async_graphql::{Context, ID, Object, Result as GqlResult};
use scryer_application::identity::oidc::{OidcGroupMapping, OidcProviderInput, OidcProviderRecord};
use scryer_application::{LoginVerificationMethod, LoginVerificationRequirement};
use scryer_interface_core::{
    account_security_actor_from_ctx, actor_from_ctx, app_from_ctx, auth_runtime_from_ctx,
    default_persist_session_from_ctx, interactive_session_actor_from_ctx,
    login_verification_required_gql_error, mfa_verification_from_ctx, oidc_code_binding_from_ctx,
    persist_session_or_default, require_config_app_permission, to_gql_error,
};
use scryer_interface_media::types::*;

use crate::mutation::{
    SessionIssue, login_mfa_enrollment_payload_from_user, login_payload_from_user,
};

fn from_oidc_provider(provider: OidcProviderRecord) -> OidcProviderPayload {
    OidcProviderPayload {
        id: ID(provider.id),
        display_name: provider.display_name,
        enabled: provider.enabled,
        issuer: provider.issuer,
        client_id: provider.client_id,
        client_secret_set: !provider.client_secret.is_empty(),
        extra_scopes: provider.extra_scopes,
        groups_claim: provider.groups_claim,
        required_group: provider.required_group,
        add_new_users: provider.add_new_users,
        ca_certificate_pem: provider.ca_certificate_pem,
        require_second_factor: provider.require_second_factor,
        callback_url: provider.callback_url,
        starting_group_ids: provider.starting_group_ids.into_iter().map(ID).collect(),
        mappings: provider
            .mappings
            .into_iter()
            .map(|mapping| OidcGroupMappingPayload {
                provider_group: mapping.provider_group,
                group_id: ID(mapping.group_id),
            })
            .collect(),
        updated_at: provider.updated_at,
    }
}

#[derive(Default)]
pub struct SingleSignOnQueries;

#[Object]
impl SingleSignOnQueries {
    /// Whether the sign-in page offers single sign-on, and under which name. Null when it is not set up or turned off.
    async fn single_sign_on_sign_in(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<SingleSignOnSignInPayload>> {
        let app = app_from_ctx(ctx)?;
        Ok(app
            .oidc_sign_in_option()
            .await
            .map_err(to_gql_error)?
            .map(|option| SingleSignOnSignInPayload {
                display_name: option.display_name,
            }))
    }

    /// The single sign-on settings and the callback address to register at the provider. Requires the manage-users permission.
    async fn oidc_settings(&self, ctx: &Context<'_>) -> GqlResult<OidcSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let provider = app.oidc_provider(&actor).await.map_err(to_gql_error)?;
        let linked_account_count = if ctx.look_ahead().field("linkedAccountCount").exists() {
            let count = app
                .oidc_linked_account_count(&actor)
                .await
                .map_err(to_gql_error)?;
            i32::try_from(count).unwrap_or(i32::MAX)
        } else {
            0
        };
        Ok(OidcSettingsPayload {
            provider: provider.map(from_oidc_provider),
            callback_url: app.oidc_callback_url(),
            linked_account_count,
        })
    }

    /// Whether a protected change can be confirmed by signing in again at the provider. False when the account has an authenticator or passkey, when the provider asks for Scryer's second factor, or when the account has no linked identity.
    async fn oidc_step_up_offered(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = interactive_session_actor_from_ctx(ctx)?;
        app.oidc_step_up_offered(&actor).await.map_err(to_gql_error)
    }

    /// Where to send the browser to also sign out at the provider. Null unless this session signed in there and the provider offers sign-out.
    async fn single_sign_on_sign_out_url(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app.oidc_sign_out_url(&actor).await)
    }
}

#[derive(Default)]
pub struct SingleSignOnMutations;

#[Object]
impl SingleSignOnMutations {
    /// Checks and saves the single sign-on provider. The provider's discovery document and keys must load. A new issuer removes every account link and the memberships the provider set, and is refused when that would leave no administrator. Requires the manage-users and manage-permissions permissions.
    async fn save_oidc_provider(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Provider settings; a blank client secret keeps the stored one.")]
        input: SaveOidcProviderInput,
    ) -> GqlResult<OidcProviderPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageUsers).await?;
        let form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        app.save_oidc_provider(&actor, provider_input(input), form_login_enabled)
            .await
            .map(from_oidc_provider)
            .map_err(to_gql_error)
    }

    /// Loads the discovery document and signing keys of the provider these settings describe, without saving them, and reports the step that failed. A blank client secret uses the stored one.
    async fn test_oidc_provider(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Provider settings as the form holds them.")] input: SaveOidcProviderInput,
    ) -> GqlResult<OidcProviderTestPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageUsers).await?;
        let test = app
            .test_oidc_provider(&actor, provider_input(input))
            .await
            .map_err(to_gql_error)?;
        Ok(OidcProviderTestPayload {
            ok: test.ok,
            failed_step: test.failed_step.map(|step| step.as_str().to_string()),
            reason: test.reason.map(str::to_string),
            message: test.message,
        })
    }

    /// Adds one group mapping. It applies at each person's next sign-in. Adding a mapping that exists changes nothing.
    async fn add_oidc_group_mapping(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The mapping to add.")] input: OidcGroupMappingInput,
    ) -> GqlResult<OidcProviderPayload> {
        let (app, actor, form_login_enabled) = mapping_editor(ctx).await?;
        app.add_oidc_group_mapping(&actor, mapping_of(input), form_login_enabled)
            .await
            .map(from_oidc_provider)
            .map_err(to_gql_error)
    }

    /// Removes one group mapping. Memberships only it supplied are removed now; manual memberships are never touched.
    async fn remove_oidc_group_mapping(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The mapping to remove.")] input: OidcGroupMappingInput,
    ) -> GqlResult<OidcProviderPayload> {
        let (app, actor, form_login_enabled) = mapping_editor(ctx).await?;
        app.remove_oidc_group_mapping(&actor, &mapping_of(input), form_login_enabled)
            .await
            .map(from_oidc_provider)
            .map_err(to_gql_error)
    }

    /// Removes the provider with its account links, mappings and the memberships it set. Manual memberships stay.
    async fn delete_oidc_provider(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManagePermissions)
                .await?;
        let form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        app.delete_oidc_provider(&actor, form_login_enabled)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Makes a single-use link that joins a user's provider identity to their account. It expires after 72 hours.
    async fn create_oidc_claim_link(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The user the link is for.")] user_id: ID,
    ) -> GqlResult<OidcClaimLinkPayload> {
        let app = app_from_ctx(ctx)?;
        let actor =
            require_config_app_permission(ctx, scryer_domain::AppPermission::ManageUsers).await?;
        let (url, expires_at) = app
            .create_oidc_claim_link(&actor, user_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(OidcClaimLinkPayload { url, expires_at })
    }

    /// Trades the one-time code from the single sign-on callback for a session, asking for Scryer's second factor when the provider settings require it. Works only in the browser that finished signing in at the provider, which holds its binding cookie.
    async fn complete_oidc_sign_in(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "The callback's one-time code, an optional TOTP code, and session persistence."
        )]
        input: CompleteOidcSignInInput,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let persist_session = persist_session_or_default(
            input.persist_session,
            default_persist_session_from_ctx(ctx),
        );
        let signed_in = app
            .complete_oidc_sign_in(&input.code, oidc_code_binding_from_ctx(ctx).as_deref())
            .await
            .map_err(to_gql_error)?;
        let user = signed_in.user;
        let auth_session_version = signed_in.auth_session_version;
        match app
            .login_verification_requirement(
                &user,
                LoginVerificationMethod::Oidc,
                signed_in.require_second_factor,
                persist_session,
                input.totp_code.as_deref(),
                Some(&auth_session_version),
            )
            .await
            .map_err(to_gql_error)?
        {
            LoginVerificationRequirement::Satisfied(satisfied) => {
                login_payload_from_user(
                    &app,
                    user,
                    satisfied.mfa_verified_until,
                    None,
                    persist_session,
                    Some(&auth_session_version),
                    SessionIssue::SignIn,
                )
                .await
            }
            LoginVerificationRequirement::EnrollmentRequired { .. } => {
                login_mfa_enrollment_payload_from_user(
                    &app,
                    user,
                    persist_session,
                    false,
                    &auth_session_version,
                )
                .await
            }
            LoginVerificationRequirement::Challenge(challenge) => {
                Err(login_verification_required_gql_error(
                    &challenge.id,
                    &challenge.expires_at,
                    challenge.allow_passkey,
                    challenge.allow_totp,
                ))
            }
        }
    }

    /// Trades the claim token from an administrator's claim link for a ticket for `/auth/oidc/start?ticket=`. The claim link is used up only once the identity is linked.
    async fn start_oidc_claim(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The claim token from the link's fragment.")] token: String,
    ) -> GqlResult<String> {
        let app = app_from_ctx(ctx)?;
        app.start_oidc_claim(&token).await.map_err(to_gql_error)
    }

    /// Links the signed-in account to the identity a linking sign-in at the provider found. Only the user who started the linking can complete it.
    async fn complete_oidc_link(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The callback's one-time linking code.")] code: String,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = interactive_session_actor_from_ctx(ctx)?;
        app.complete_oidc_link(&actor, &code)
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Returns a ticket for `/auth/oidc/start?ticket=` that links the signed-in account to an identity at the provider. Needs a fresh account-security check.
    async fn start_oidc_link(&self, ctx: &Context<'_>) -> GqlResult<String> {
        let app = app_from_ctx(ctx)?;
        let actor = account_security_actor_from_ctx(ctx)?;
        app.start_oidc_link(&actor).await.map_err(to_gql_error)
    }

    /// Returns a ticket for `/auth/oidc/start?ticket=` that confirms a protected change by signing in again at the provider, then returns to `returnTo`.
    async fn start_oidc_step_up(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The in-app path to return to; defaults to the home page.")]
        return_to: Option<String>,
    ) -> GqlResult<String> {
        let app = app_from_ctx(ctx)?;
        let actor = interactive_session_actor_from_ctx(ctx)?;
        app.start_oidc_step_up(&actor, return_to.as_deref())
            .await
            .map_err(to_gql_error)
    }

    /// Trades a confirmation code from the provider for a session with a fresh step-up window.
    async fn complete_oidc_step_up(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The callback's one-time confirmation code.")] code: String,
    ) -> GqlResult<LoginPayload> {
        let app = app_from_ctx(ctx)?;
        let mfa = mfa_verification_from_ctx(ctx);
        let actor = interactive_session_actor_from_ctx(ctx)?;
        let step_up_until = app
            .complete_oidc_step_up(&actor, &code)
            .await
            .map_err(to_gql_error)?;
        login_payload_from_user(
            &app,
            actor,
            None,
            Some(step_up_until),
            mfa.persist_session,
            Some(&mfa.auth_session_version),
            SessionIssue::Reissue,
        )
        .await
    }
}

fn mapping_of(input: OidcGroupMappingInput) -> OidcGroupMapping {
    OidcGroupMapping {
        provider_group: input.provider_group,
        group_id: input.group_id.to_string(),
    }
}

async fn mapping_editor(
    ctx: &Context<'_>,
) -> GqlResult<(scryer_application::AppUseCase, scryer_domain::User, bool)> {
    let app = app_from_ctx(ctx)?;
    let actor =
        require_config_app_permission(ctx, scryer_domain::AppPermission::ManagePermissions).await?;
    let form_login_enabled = auth_runtime_from_ctx(ctx)
        .snapshot()
        .effective_form_login_enabled;
    Ok((app, actor, form_login_enabled))
}

fn provider_input(input: SaveOidcProviderInput) -> OidcProviderInput {
    OidcProviderInput {
        display_name: input.display_name,
        enabled: input.enabled,
        issuer: input.issuer,
        client_id: input.client_id,
        client_secret: input.client_secret,
        extra_scopes: input.extra_scopes,
        groups_claim: input.groups_claim,
        required_group: input.required_group,
        add_new_users: input.add_new_users,
        ca_certificate_pem: input.ca_certificate_pem,
        require_second_factor: input.require_second_factor,
        starting_group_ids: input
            .starting_group_ids
            .into_iter()
            .map(|id| id.to_string())
            .collect(),
    }
}
