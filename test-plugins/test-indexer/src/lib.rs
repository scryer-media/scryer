//! Test indexer fixture: a `scryer:indexer/indexer-plugin@1.1.0` component
//! built for `wasm32-wasip2`, the only shape the plugin loader accepts.
//!
//! It answers a search with one deterministic result, except the query
//! [`LISTING_QUERY`], which reads a listing from the configured base URL one
//! page at a time and resumes from the cursor it returned. Its other use of
//! the host imports is a stand-in sign-in session: `checkCaptcha` opens one in
//! component state and shows an image challenge, and a search made with an
//! answer signs that session in and names it in the result title, so tests can
//! see which session a client started from. Any other action is refused
//! in-band with `unsupported`. The descriptor lives in
//! `test-indexer-descriptor` so the xtask fixture builder can embed the same
//! bytes as the artifact's custom section.

use scryer::indexer::host;
use scryer_plugin_sdk::command::{PluginActionRequest, PluginActionResponse};
use scryer_plugin_sdk::{
    PluginError, PluginErrorCode, PluginResult, PluginSearchPlanRequest, PluginSearchPlanSummary,
    PluginSearchRequest, PluginSearchResponse, PluginSearchResult, PluginSearchStrategyEvent,
};
use std::collections::HashMap;

wit_bindgen::generate!({
    world: "indexer-plugin",
    path: "../../crates/scryer-plugins/wit/indexer-v1.1.0",
});

const SESSION_KEY: &str = "session";
/// The first four bytes of a PNG file, base64.
const CHALLENGE_IMAGE: &str = "iVBORw==";

/// The query answered with the paged listing.
const LISTING_QUERY: &str = "Paged listing";
const LISTING_ITEMS: usize = 250;
const LISTING_PAGE: usize = 100;

struct TestIndexer;

/// One page of the listing: one provider request, then the items from the
/// request's cursor on.
async fn listing_page(
    request: &PluginSearchRequest,
) -> Result<PluginSearchResponse, InvocationError> {
    let offset = match &request.page_cursor {
        None => 0,
        Some(cursor) => cursor
            .strip_prefix("offset:")
            .and_then(|offset| offset.parse::<usize>().ok())
            .ok_or(InvocationError::InvalidResponse)?,
    };
    let base_url = host::config_get("base_url").ok_or(InvocationError::Failed)?;
    let response = host::http(host::HttpRequest {
        method: "GET".to_string(),
        url: format!("{base_url}/api?t=search&offset={offset}"),
        headers: Vec::new(),
        body: Vec::new(),
    })
    .await
    .map_err(|_| InvocationError::Failed)?;
    if response.status != 200 {
        return Err(InvocationError::Failed);
    }
    let end = (offset + LISTING_PAGE).min(LISTING_ITEMS);
    Ok(PluginSearchResponse {
        results: (offset..end)
            .map(|item| PluginSearchResult {
                title: format!("Example.Result.{item}"),
                guid: Some(format!("release-{item}")),
                download_url: Some(format!("https://example.com/download/{item}.nzb")),
                size_bytes: Some(1000),
                ..PluginSearchResult::default()
            })
            .collect(),
        next_cursor: (end < LISTING_ITEMS).then(|| format!("offset:{end}")),
        ..PluginSearchResponse::default()
    })
}

impl Guest for TestIndexer {
    fn describe() -> Vec<u8> {
        serde_json::to_vec(&test_indexer_descriptor::descriptor())
            .expect("test indexer descriptor serializes")
    }

    async fn search(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let req: PluginSearchRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        if req.query == LISTING_QUERY {
            return serde_json::to_vec(&PluginResult::Ok(listing_page(&req).await?))
                .map_err(|_| InvocationError::Failed);
        }
        let limit = if req.limit == 0 { 10 } else { req.limit };

        let mut title = format!("{} 2024 2160p WEB-DL H.265", req.query);
        if let Some(session) = host::state_get(SESSION_KEY) {
            title.push_str(&format!(" session-{}", String::from_utf8_lossy(&session)));
            let answered = host::config_get("challenge_answer")
                .is_some_and(|answer| !answer.trim().is_empty());
            if answered {
                host::state_cas(SESSION_KEY, Some(&session), Some(b"signed-in"));
            }
        }

        let results = vec![PluginSearchResult {
            title,
            link: Some("https://example.com/details/12345".to_string()),
            download_url: Some("https://example.com/download/12345.nzb".to_string()),
            size_bytes: Some(8_000_000_000),
            published_at: Some("2024-06-15T00:00:00Z".to_string()),
            grabs: Some(42),
            languages: vec!["English".to_string()],
            provider_extra: HashMap::new(),
            ..PluginSearchResult::default()
        }];

        serde_json::to_vec(&PluginResult::Ok(PluginSearchResponse {
            results: results.into_iter().take(limit).collect(),
            ..PluginSearchResponse::default()
        }))
        .map_err(|_| InvocationError::Failed)
    }

    async fn search_plan(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let plan: PluginSearchPlanRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let mut emitted_strategy_ids = Vec::new();
        for strategy in plan.strategies {
            let event = PluginSearchStrategyEvent {
                strategy_id: strategy.strategy_id.clone(),
                result: PluginResult::Ok(listing_page(&strategy.request).await?),
            };
            let event = serde_json::to_vec(&event).map_err(|_| InvocationError::Failed)?;
            host::emit_strategy_event(event)
                .await
                .map_err(|_| InvocationError::Failed)?;
            emitted_strategy_ids.push(strategy.strategy_id);
        }
        // Unlike a search, a plan returns its summary bare: failures travel
        // in the events.
        serde_json::to_vec(&PluginSearchPlanSummary {
            plan_id: plan.plan_id,
            emitted_strategy_ids,
        })
        .map_err(|_| InvocationError::Failed)
    }

    async fn action(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: PluginActionRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        if request.action != "checkCaptcha" {
            // Answered in-band, so the invocation returns to the host the way
            // a plugin's own refusal does.
            return serde_json::to_vec(&PluginResult::<PluginActionResponse>::Err(PluginError {
                code: PluginErrorCode::Unsupported,
                public_message: "unsupported action".to_string(),
                debug_message: None,
                retry_after_seconds: None,
                details: None,
            }))
            .map_err(|_| InvocationError::Failed);
        }
        if host::state_get(SESSION_KEY).is_none() {
            host::state_cas(SESSION_KEY, None, Some(b"challenge-session"));
        }
        serde_json::to_vec(&PluginResult::Ok(PluginActionResponse {
            payload: serde_json::json!({
                "captchaRequest": {
                    "type": "image",
                    "contentType": "image/png; charset=binary",
                    "imageData": CHALLENGE_IMAGE,
                }
            }),
        }))
        .map_err(|_| InvocationError::Failed)
    }
}

export!(TestIndexer);
