//! A subtitle provider whose one candidate names what the WASI probe read back.

use scryer::runtime::host;
use scryer_plugin_sdk::command::{
    PluginCommand, PluginCommandRequest, PluginCommandResponse, PluginCommandResult,
    PluginSubtitleCommand, PluginSubtitleCommandResult,
};
use scryer_plugin_sdk::{
    PluginResult, ProviderDescriptor, SubtitleDescriptor, SubtitlePluginCandidate,
    SubtitlePluginSearchResponse,
};

wit_bindgen::generate!({
    world: "scryer:subtitle/subtitle-provider@1.1.0",
    path: [
        "../../crates/scryer-plugins/wit/host-v1.0.0",
        "../../crates/scryer-plugins/wit/runtime-v1.0.0",
        "../../crates/scryer-plugins/wit/subtitle-v1.1.0",
    ],
    generate_all,
});

struct Subtitles;

impl Guest for Subtitles {
    fn describe() -> Vec<u8> {
        let provider: SubtitleDescriptor = serde_json::from_value(serde_json::json!({
            "provider_type": "test-subtitles",
            "capabilities": { "mode": "catalog" },
        }))
        .expect("minimal subtitle descriptor");
        test_components::describe(&test_components::descriptor(
            "test-subtitles",
            "Test Subtitles",
            ProviderDescriptor::Subtitle(provider),
        ))
    }

    async fn process(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: PluginCommandRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let PluginCommand::Subtitle(PluginSubtitleCommand::Search(search)) = request.command else {
            return Err(InvocationError::Failed);
        };
        if search.title == test_components::WAIT {
            test_components::wait_a_day();
        }
        // The call suspends and resumes this guest.
        host::sleep(1).await;
        let held = test_components::probe("subtitle").map_err(|_| InvocationError::Failed)?;
        serde_json::to_vec(&PluginCommandResponse::new(PluginCommandResult::Subtitle(
            PluginSubtitleCommandResult::Search(PluginResult::Ok(SubtitlePluginSearchResponse {
                results: vec![SubtitlePluginCandidate {
                    provider_file_id: held,
                    language: search.languages.first().cloned().unwrap_or_default(),
                    release_info: None,
                    hearing_impaired: false,
                    forced: false,
                    ai_translated: false,
                    machine_translated: false,
                    uploader: None,
                    download_count: None,
                    match_hints: Vec::new(),
                }],
            })),
        )))
        .map_err(|_| InvocationError::Failed)
    }
}

export!(Subtitles);
