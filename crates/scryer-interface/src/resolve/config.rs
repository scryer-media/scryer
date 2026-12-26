use crate::context::to_gql_error;
use crate::mutation::config::*;
use graphql_turbo::{MaybeUndefined, Result as GqlResult};
use scryer_application::AppError;

/// Narrow a GraphQL `Int` onto the `u16` a WireGuard link setting is.
///
/// GraphQL has no unsigned type, so a negative or oversized MTU or keepalive
/// arrives as a perfectly valid `Int` and has to be refused here. The range
/// itself belongs to the workflow; this only rejects what cannot be a link
/// setting at all.

pub(crate) fn proxy_link_setting(value: Option<i32>, field: &str) -> GqlResult<Option<u16>> {
    value
        .map(|value| {
            u16::try_from(value).map_err(|_| {
                to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ConfigValueOutOfRange,
                    format!("{field} must be between 0 and {}", u16::MAX),
                ))
            })
        })
        .transpose()
}

/// The patch form of [`proxy_link_setting`]: omission preserves, null restores
/// the engine's default.

pub(crate) fn optional_proxy_link_setting(
    value: MaybeUndefined<i32>,
    field: &str,
) -> GqlResult<Option<Option<u16>>> {
    match value {
        MaybeUndefined::Undefined => Ok(None),
        MaybeUndefined::Null => Ok(Some(None)),
        MaybeUndefined::Value(value) => proxy_link_setting(Some(value), field).map(Some),
    }
}

/// Parse an optional challenge-solver protocol from GraphQL input.
///
/// Whether a protocol is *allowed* for the provider is the workflow's call —
/// this only rejects a value that names no protocol at all.

pub(crate) fn parse_challenge_solver_protocol(
    raw: Option<&str>,
) -> GqlResult<Option<scryer_domain::ChallengeSolverProtocol>> {
    raw.map(|value| {
        scryer_domain::ChallengeSolverProtocol::parse(value).ok_or_else(|| {
            to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::ProxyProtocolUnsupported,
                format!("unsupported proxy protocol '{value}'"),
            ))
        })
    })
    .transpose()
}

pub(crate) fn download_client_config_fields(
    app: &scryer_application::AppUseCase,
    client_type: &str,
) -> Vec<scryer_domain::ConfigFieldDef> {
    app.available_download_client_provider_types()
        .into_iter()
        .find_map(|(provider_type, _, fields, _)| {
            provider_type
                .eq_ignore_ascii_case(client_type)
                .then_some(fields)
        })
        .unwrap_or_default()
}

/// The fields that decide which stored values a save keeps when it omits
/// them. Values a payload redacted for want of field definitions are kept.

pub(crate) fn download_client_merge_fields(
    config_fields: Vec<scryer_domain::ConfigFieldDef>,
    client_type: &str,
    existing_json: &str,
) -> Vec<scryer_domain::ConfigFieldDef> {
    if !config_fields.is_empty() {
        return config_fields;
    }
    scryer_application::download_client_stored_config_fallback_fields(client_type, existing_json)
        .unwrap_or(config_fields)
}

pub(crate) fn merge_omitted_provider_secrets(
    incoming_json: String,
    existing_json: &str,
    config_fields: &[scryer_domain::ConfigFieldDef],
) -> scryer_application::AppResult<String> {
    let mut incoming =
        scryer_codec::json::from_str::<serde_json::Value>(&incoming_json).map_err(|error| {
            scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::ConfigJsonInvalid,
                error.to_string(),
            )
        })?;
    let existing =
        scryer_codec::json::from_str::<serde_json::Value>(existing_json).map_err(|error| {
            scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::ConfigJsonInvalid,
                error.to_string(),
            )
        })?;
    let Some(incoming_object) = incoming.as_object_mut() else {
        return Ok(incoming_json);
    };
    let Some(existing_object) = existing.as_object() else {
        return Ok(incoming_json);
    };
    let configured_secret_keys = config_fields
        .iter()
        .filter(|field| field.field_type == scryer_domain::ConfigFieldType::Password)
        .map(|field| field.key.as_str())
        .collect::<std::collections::HashSet<_>>();

    for (key, value) in existing_object {
        let is_secret =
            configured_secret_keys.contains(key.as_str()) || provider_config_key_looks_secret(key);
        if is_secret && !incoming_object.contains_key(key) {
            incoming_object.insert(key.clone(), value.clone());
        }
    }

    scryer_codec::json::to_string(&incoming).map_err(|error| {
        scryer_application::AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::ConfigJsonInvalid,
            error.to_string(),
        )
    })
}

pub(crate) fn prepare_download_client_connection_test_config(
    id: &str,
    requested_client_type: &str,
    incoming_json: String,
    existing: Option<(&str, &str)>,
    config_fields: &[scryer_domain::ConfigFieldDef],
) -> scryer_application::AppResult<String> {
    let Some((existing_client_type, existing_json)) = existing else {
        return Err(AppError::not_found_reason(
            scryer_interface_core::refusal::InterfaceReason::DownloadClientNotFound,
            format!("download client {id}"),
        ));
    };
    if !existing_client_type.eq_ignore_ascii_case(requested_client_type) {
        return Err(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::DownloadClientProviderMismatch,
            format!(
                "download client {id} uses provider type '{existing_client_type}', not '{requested_client_type}'"
            ),
        ));
    }

    merge_omitted_provider_secrets(incoming_json, existing_json, config_fields)
}
