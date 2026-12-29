//! A list provider whose one item names what the WASI probe read back.

use scryer::payload::held;
use scryer_plugin_sdk::command::{
    PluginCommand, PluginCommandRequest, PluginCommandResponse, PluginCommandResult,
    PluginListCommand, PluginListCommandResult,
};
use scryer_plugin_sdk::{
    ListPluginFetchResponse, ListPluginItem, ListProviderDescriptor, PluginResult,
    ProviderDescriptor,
};

wit_bindgen::generate!({
    world: "scryer:lists/list-provider@1.1.0",
    path: [
        "../../crates/scryer-plugins/wit/host-v1.0.0",
        "../../crates/scryer-plugins/wit/runtime-v1.0.0",
        "../../crates/scryer-plugins/wit/payload-v1.0.0",
        "../../crates/scryer-plugins/wit/list-v1.1.0",
    ],
    generate_all,
});

struct Lists;

impl Guest for Lists {
    fn describe() -> Vec<u8> {
        let provider: ListProviderDescriptor = serde_json::from_value(serde_json::json!({
            "provider_type": "test-lists",
            "capabilities": { "host_held_payload": true },
        }))
        .expect("minimal list descriptor");
        test_components::describe(&test_components::descriptor(
            "test-lists",
            "Test Lists",
            ProviderDescriptor::ListProvider(provider),
        ))
    }

    async fn process(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: PluginCommandRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let PluginCommand::List(PluginListCommand::Fetch(fetch)) = request.command else {
            return Err(InvocationError::Failed);
        };
        if fetch.source_type == test_components::WAIT {
            test_components::wait_a_day();
        }
        // Nothing holds a payload for this call.
        if held::length(0).is_ok() {
            return Err(InvocationError::Failed);
        }
        let item_key = test_components::probe("list").map_err(|_| InvocationError::Failed)?;
        serde_json::to_vec(&PluginCommandResponse::new(PluginCommandResult::List(
            PluginListCommandResult::Fetch(PluginResult::Ok(ListPluginFetchResponse {
                items: vec![ListPluginItem {
                    item_key,
                    ..ListPluginItem::default()
                }],
                ..ListPluginFetchResponse::default()
            })),
        )))
        .map_err(|_| InvocationError::Failed)
    }
}

export!(Lists);
