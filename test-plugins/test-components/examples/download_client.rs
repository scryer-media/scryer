//! A download client that answers a connection test with the WASI probe.

use scryer::download_client::payload;
use scryer_plugin_sdk::command::{
    PluginCommand, PluginCommandRequest, PluginCommandResponse, PluginCommandResult,
    PluginDownloadClientCommand, PluginDownloadClientCommandResult,
};
use scryer_plugin_sdk::{
    DownloadClientCapabilities, DownloadClientDescriptor, PluginResult, ProviderDescriptor,
};

wit_bindgen::generate!({
    world: "scryer:download-client/download-client@1.1.0",
    path: [
        "../../crates/scryer-plugins/wit/host-v1.0.0",
        "../../crates/scryer-plugins/wit/runtime-v1.0.0",
        "../../crates/scryer-plugins/wit/download-client-v1.1.0",
    ],
    generate_all,
});

struct DownloadClient;

impl Guest for DownloadClient {
    fn describe() -> Vec<u8> {
        test_components::describe(&test_components::descriptor(
            "test-download-client",
            "Test Download Client",
            ProviderDescriptor::DownloadClient(DownloadClientDescriptor {
                provider_type: "test-download-client".to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                accepted_inputs: Vec::new(),
                isolation_modes: Vec::new(),
                capabilities: DownloadClientCapabilities {
                    host_held_payload: true,
                    ..DownloadClientCapabilities::default()
                },
            }),
        ))
    }

    async fn process(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: PluginCommandRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        match request.command {
            PluginCommand::DownloadClient(PluginDownloadClientCommand::TestConnection) => {}
            // Asked for its status, it waits.
            PluginCommand::DownloadClient(PluginDownloadClientCommand::Status) => {
                test_components::wait_a_day();
                return Err(InvocationError::Failed);
            }
            _ => return Err(InvocationError::Failed),
        }
        // A connection test carries no torrent or NZB.
        if payload::info().is_some() {
            return Err(InvocationError::Failed);
        }
        let held =
            test_components::probe("download-client").map_err(|_| InvocationError::Failed)?;
        serde_json::to_vec(&PluginCommandResponse::new(
            PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::TestConnection(
                PluginResult::Ok(held),
            )),
        ))
        .map_err(|_| InvocationError::Failed)
    }
}

export!(DownloadClient);
