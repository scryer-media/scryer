use crate::mutation::notifications::*;

pub(crate) fn merge_omitted_notification_secrets(
    incoming_json: String,
    existing_json: &str,
    config_fields: &[scryer_domain::ConfigFieldDef],
) -> scryer_application::AppResult<String> {
    let mut incoming =
        scryer_codec::json::from_str::<serde_json::Value>(&incoming_json).map_err(|error| {
            scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::NotificationJsonInvalid,
                error.to_string(),
            )
        })?;
    let existing =
        scryer_codec::json::from_str::<serde_json::Value>(existing_json).map_err(|error| {
            scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::NotificationJsonInvalid,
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
        let is_secret = configured_secret_keys.contains(key.as_str())
            || notification_config_key_looks_secret(key);
        if is_secret && !incoming_object.contains_key(key) {
            incoming_object.insert(key.clone(), value.clone());
        }
    }

    scryer_codec::json::to_string(&incoming).map_err(|error| {
        scryer_application::AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::NotificationJsonInvalid,
            error.to_string(),
        )
    })
}
