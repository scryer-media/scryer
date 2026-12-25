use crate::context::{require_config_app_permission, to_gql_error};
use crate::types::*;
use graphql_turbo::{Context, ID, Json, MaybeUndefined, Result as GqlResult};
use scryer_domain::{AppPermission, RulePackInstallation, RuleSet, User};
use std::collections::HashMap;

pub(crate) async fn require_tracked_rule_pack_permission(ctx: &Context<'_>) -> GqlResult<User> {
    require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
    require_config_app_permission(ctx, AppPermission::ManageCatalogSettings).await
}

pub(crate) fn from_tracked_rule_pack(
    installation: RulePackInstallation,
    available_version: Option<String>,
    auto_update_available: bool,
    rule_sets: &HashMap<String, RuleSet>,
) -> TrackedRulePackPayload {
    TrackedRulePackPayload {
        pack_id: installation.pack_id,
        name: installation.name,
        version: installation.version,
        digest: installation.digest,
        customizable: installation.customizable,
        revision: installation.revision.into(),
        auto_update: installation.auto_update,
        available_version,
        auto_update_available,
        last_error: installation.last_error,
        last_updated: installation.last_updated,
        members: installation
            .members
            .into_iter()
            .map(|member| {
                let rule_set = rule_sets.get(&member.rule_set_id);
                TrackedRulePackMemberPayload {
                    template_id: member.template_id,
                    rule_set_id: ID::from(member.rule_set_id),
                    removed: member.removed,
                    enabled: rule_set.map(|rule_set| rule_set.enabled),
                    priority: rule_set.map(|rule_set| rule_set.priority),
                    name: rule_set.map(|rule_set| rule_set.name.clone()),
                    description: rule_set.map(|rule_set| rule_set.description.clone()),
                    applied_facets: rule_set.map_or_default(|rule_set| {
                        rule_set
                            .applied_facets
                            .known()
                            .map(|facet| facet.as_str().to_string())
                            .collect()
                    }),
                    facet_scope: rule_set.map_or_default(|rule_set| {
                        rule_set
                            .facet_scope
                            .known()
                            .cloned()
                            .map(MediaFacetValue::from_domain)
                            .collect()
                    }),
                    managed_tag_filter: rule_set
                        .and_then(|rule_set| rule_set.managed_tag_filter.clone()),
                    tag_filter_supported: rule_set.is_some_and(|rule_set| {
                        scryer_application::reads_configured_tags(&rule_set.rego_source)
                    }),
                }
            })
            .collect(),
    }
}

pub(crate) async fn tracked_rule_pack_payload(
    app: &scryer_application::AppUseCase,
    actor: &User,
    pack_id: &str,
) -> GqlResult<TrackedRulePackPayload> {
    let installation = app
        .list_tracked_rule_packs(actor)
        .await
        .map_err(to_gql_error)?
        .into_iter()
        .find(|installation| installation.pack_id == pack_id)
        .ok_or_else(|| {
            to_gql_error(scryer_application::AppError::Repository(
                "tracked rule pack was not found after mutation".into(),
            ))
        })?;
    let rule_sets = app
        .list_rule_sets(actor)
        .await
        .map_err(to_gql_error)?
        .into_iter()
        .map(|rule_set| (rule_set.id.clone(), rule_set))
        .collect::<HashMap<_, _>>();
    let available_version = app
        .rule_pack_update_candidate(actor, &installation.pack_id, &installation.version, false)
        .await
        .unwrap_or(None)
        .map(|candidate| candidate.version);
    let auto_update_available = if installation.auto_update {
        app.rule_pack_update_candidate(actor, &installation.pack_id, &installation.version, true)
            .await
            .unwrap_or(None)
            .is_some()
    } else {
        false
    };
    Ok(from_tracked_rule_pack(
        installation,
        available_version,
        auto_update_available,
        &rule_sets,
    ))
}

/// The builder-model change an input field asks for: omitted keeps the stored
/// document, null clears it, and a value replaces it.

pub(crate) fn builder_model_change(
    // graphql-turbo's JSON scalar is built on serde_json::Value.
    field: MaybeUndefined<Json<serde_json::Value>>,
) -> scryer_application::BuilderModelChange {
    scryer_application::BuilderModelChange::from_input(match field {
        MaybeUndefined::Undefined => None,
        MaybeUndefined::Null => Some(None),
        MaybeUndefined::Value(Json(value)) => Some(Some(value)),
    })
}

pub(crate) fn parse_facets(input: &[String]) -> GqlResult<Vec<scryer_domain::MediaFacet>> {
    scryer_application::rule_refusal::parse_submitted_facets(input).map_err(to_gql_error)
}

/// Listing facts for a tested release name. `extra` must be a JSON object;
/// the application bounds its contents like a live listing's.

pub(crate) fn listing_input(
    input: Option<RuleSetTestListingInput>,
) -> GqlResult<scryer_application::RuleSetTestListingInput> {
    let Some(input) = input else {
        return Ok(Default::default());
    };
    let extra = match input.extra.map(|Json(value)| value) {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::Object(map)) => Some(map),
        Some(_) => {
            return Err(to_gql_error(
                scryer_application::AppError::validation_refused(
                    scryer_interface_core::refusal::INTERFACE_RELEASE_EXTRA_INVALID,
                    "listing extra must be a JSON object",
                ),
            ));
        }
    };
    Ok(scryer_application::RuleSetTestListingInput {
        protocol: input
            .protocol
            .as_deref()
            .and_then(scryer_application::ReleaseProtocol::parse),
        published_at: input.published_at,
        thumbs_up: input.thumbs_up,
        thumbs_down: input.thumbs_down,
        is_password_protected: input.is_password_protected,
        indexer_languages: input.indexer_languages,
        info_hash: input.info_hash,
        details_url: input.details_url,
        extra,
    })
}
