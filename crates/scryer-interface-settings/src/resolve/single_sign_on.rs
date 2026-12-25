use graphql_turbo::{Context, ID, Result as GqlResult};
use scryer_application::identity::oidc::{OidcGroupMapping, OidcProviderInput, OidcProviderRecord};
use scryer_interface_core::{app_from_ctx, auth_runtime_from_ctx, require_config_app_permission};
use scryer_interface_media::types::*;

pub(crate) fn from_oidc_provider(provider: OidcProviderRecord) -> OidcProviderPayload {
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

pub(crate) fn mapping_of(input: OidcGroupMappingInput) -> OidcGroupMapping {
    OidcGroupMapping {
        provider_group: input.provider_group,
        group_id: input.group_id.to_string(),
    }
}

pub(crate) async fn mapping_editor(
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

pub(crate) fn provider_input(input: SaveOidcProviderInput) -> OidcProviderInput {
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
