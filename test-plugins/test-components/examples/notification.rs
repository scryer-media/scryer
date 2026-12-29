//! A notification channel that reports the WASI probe as its delivery id.

use scryer::payload::held;
use scryer_plugin_sdk::command::{
    PluginCommand, PluginCommandRequest, PluginCommandResponse, PluginCommandResult,
    PluginNotificationCommand, PluginNotificationCommandResult,
};
use scryer_plugin_sdk::{
    NotificationCapabilities, NotificationDescriptor, PluginNotificationResponse, PluginResult,
    ProviderDescriptor,
};

wit_bindgen::generate!({
    world: "scryer:notification/notification@1.1.0",
    path: [
        "../../crates/scryer-plugins/wit/host-v1.0.0",
        "../../crates/scryer-plugins/wit/payload-v1.0.0",
        "../../crates/scryer-plugins/wit/notification-v1.1.0",
    ],
    generate_all,
});

struct Channel;

impl Guest for Channel {
    fn describe() -> Vec<u8> {
        test_components::describe(&test_components::descriptor(
            "test-notification",
            "Test Notification",
            ProviderDescriptor::Notification(NotificationDescriptor {
                provider_type: "test-notification".to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                capabilities: NotificationCapabilities {
                    host_held_payload: true,
                    ..NotificationCapabilities::default()
                },
            }),
        ))
    }

    async fn process(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: PluginCommandRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let PluginCommand::Notification(PluginNotificationCommand::Send(send)) = request.command
        else {
            return Err(InvocationError::Failed);
        };
        if send.summary_title == test_components::WAIT {
            test_components::wait_a_day();
        }
        // Nothing holds a payload for this call.
        if held::length(0).is_ok() {
            return Err(InvocationError::Failed);
        }
        let held = test_components::probe("notification").map_err(|_| InvocationError::Failed)?;
        serde_json::to_vec(&PluginCommandResponse::new(
            PluginCommandResult::Notification(PluginNotificationCommandResult::Send(
                PluginResult::Ok(PluginNotificationResponse {
                    success: true,
                    delivery_id: Some(held),
                    error: None,
                    provider_status: None,
                    retry_after_seconds: None,
                    warnings: Vec::new(),
                    target_results: Vec::new(),
                }),
            )),
        ))
        .map_err(|_| InvocationError::Failed)
    }
}

export!(Channel);
