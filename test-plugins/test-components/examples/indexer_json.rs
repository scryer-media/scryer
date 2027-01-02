//! An indexer of contract 1.2: the rows of a search are in the JSON.
//!
//! The query names the answer: see [`test_components::search::answer`].

use scryer::indexer1_1_0::host;
use scryer_plugin_sdk::command::PluginActionResponse;
use scryer_plugin_sdk::{
    PluginResult, PluginSearchPlanRequest, PluginSearchPlanSummary, PluginSearchRequest,
    PluginSearchStrategyEvent,
};
use test_components::search;

wit_bindgen::generate!({
    world: "scryer:indexer/indexer-plugin@1.2.0",
    path: [
        "../../crates/scryer-plugins/wit/payload-v1.0.0",
        "../../crates/scryer-plugins/wit/indexer-v1.1.0",
        "../../crates/scryer-plugins/wit/indexer-v1.2.0",
    ],
    generate_all,
});

struct Indexer;

macro_rules! encode {
    ($value:expr) => {
        serde_json::to_vec($value).map_err(|_| InvocationError::Failed)
    };
}

impl Guest for Indexer {
    fn describe() -> Vec<u8> {
        // The tests bring the descriptor of the test indexer.
        Vec::new()
    }

    async fn search(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: PluginSearchRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        encode!(&search::answer(&request.query).ok_or(InvocationError::Failed)?)
    }

    async fn search_plan(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let plan: PluginSearchPlanRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let mut emitted_strategy_ids = Vec::new();
        for strategy in plan.strategies {
            let event = encode!(&PluginSearchStrategyEvent {
                strategy_id: strategy.strategy_id.clone(),
                result: search::answer(&strategy.request.query).ok_or(InvocationError::Failed)?,
            })?;
            host::emit_strategy_event(event)
                .await
                .map_err(|_| InvocationError::Cancelled)?;
            emitted_strategy_ids.push(strategy.strategy_id);
        }
        encode!(&PluginSearchPlanSummary {
            plan_id: plan.plan_id,
            emitted_strategy_ids,
        })
    }

    async fn action(_: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        encode!(&PluginResult::Ok(PluginActionResponse {
            payload: serde_json::json!({}),
        }))
    }
}

export!(Indexer);
