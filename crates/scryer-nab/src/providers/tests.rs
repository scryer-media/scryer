//! Each built-in provider end to end against one canned answer.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::task::{Context, Poll, Waker};

use super::NabProvider;
use crate::{
    InvalidProviderProfile, LogLevel, NabContext, NabErrorCode, PluginActionRequest,
    PluginErrorCode, PluginHttpRequest, PluginHttpResponse, PluginNewznabProfile, SearchRequest,
    TransportError,
};

/// Answers every request with one status and body, and serves fixed settings.
struct Canned {
    config: HashMap<&'static str, &'static str>,
    status: u16,
    body: &'static str,
}

impl Canned {
    fn new(config: &[(&'static str, &'static str)], status: u16, body: &'static str) -> Self {
        Self {
            config: config.iter().copied().collect(),
            status,
            body,
        }
    }
}

impl NabContext for Canned {
    fn http(
        &self,
        _request: PluginHttpRequest,
    ) -> impl Future<Output = Result<PluginHttpResponse, TransportError>> {
        std::future::ready(Ok(PluginHttpResponse {
            status: self.status,
            headers: BTreeMap::new(),
            body: self.body.as_bytes().to_vec(),
        }))
    }

    fn sleep(&self, _duration_ms: u64) -> impl Future<Output = ()> {
        std::future::ready(())
    }

    fn monotonic_now_ms(&self) -> u64 {
        1_000_000
    }

    fn operation_deadline_monotonic_ms(&self) -> u64 {
        u64::MAX
    }

    fn wall_now_ms(&self) -> u64 {
        0
    }

    fn config_get(&self, key: &str) -> Option<String> {
        self.config.get(key).map(|value| value.to_string())
    }

    fn provider_profile(&self) -> Result<Option<&PluginNewznabProfile>, InvalidProviderProfile> {
        Ok(None)
    }

    fn state_get(&self, _key: &str) -> Option<Vec<u8>> {
        None
    }

    fn state_cas(&self, _key: &str, _expected: Option<&[u8]>, _replacement: Option<&[u8]>) -> bool {
        true
    }

    fn log(&self, _level: LogLevel, _message: &str) {}
}

/// Drive `future` to completion; the canned context never suspends.
fn run<T>(future: impl Future<Output = T>) -> T {
    let mut future = std::pin::pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the canned context never suspends"),
    }
}

fn query() -> SearchRequest {
    SearchRequest {
        query: "Synthetic Title".to_string(),
        ..SearchRequest::default()
    }
}

#[test]
fn a_rejected_api_key_reaches_the_host_as_invalid_api_key() {
    let ctx = Canned::new(
        &[
            ("base_url", "https://nab.example.invalid"),
            ("api_key", "synthetic-key"),
        ],
        200,
        r#"<?xml version="1.0"?><error code="100" description="Incorrect user credentials"/>"#,
    );
    for provider in [NabProvider::Newznab, NabProvider::Torznab] {
        let error = run(provider.search(&ctx, &query()))
            .expect_err("the key is rejected")
            .into_plugin_error();
        assert_eq!(
            error.code,
            PluginErrorCode::from(NabErrorCode::InvalidApiKey)
        );
        assert!(!error.public_message.contains("Incorrect user credentials"));
    }

    let error = run(NabProvider::Newznab.action(
        &ctx,
        PluginActionRequest {
            action: "newznabConnectionTest".to_string(),
            payload: serde_json::Value::Null,
        },
    ))
    .expect_err("the key is rejected")
    .into_plugin_error();
    assert_eq!(
        error.code,
        PluginErrorCode::from(NabErrorCode::InvalidApiKey)
    );
}

#[test]
fn a_missing_base_url_is_invalid_config() {
    let ctx = Canned::new(&[], 200, "");
    let error = run(NabProvider::Newznab.search(&ctx, &SearchRequest::default()))
        .expect_err("no base URL")
        .into_plugin_error();
    assert_eq!(error.code, PluginErrorCode::InvalidConfig);
    assert!(error.public_message.contains("base_url"));
}

#[test]
fn torznab_offers_a_synthesized_magnet_only_when_nothing_else_downloads() {
    let ctx = Canned::new(
        &[
            ("base_url", "https://torznab.example.invalid"),
            ("api_key", "synthetic-key"),
        ],
        200,
        r#"<rss xmlns:torznab="http://torznab.com/schemas/2015/feed"><channel>
  <item>
    <title>Synthetic.Linked</title>
    <enclosure url="https://torznab.example.invalid/dl/1.torrent" length="10" type="application/x-bittorrent"/>
    <torznab:attr name="infohash" value="ABCDEF1234567890ABCDEF1234567890ABCDEF12"/>
  </item>
  <item>
    <title>Synthetic.HashOnly</title>
    <torznab:attr name="infohash" value="1234567890ABCDEF1234567890ABCDEF12345678"/>
  </item>
</channel></rss>"#,
    );
    let response = run(NabProvider::Torznab.search(&ctx, &query())).expect("search");
    assert_eq!(response.results.len(), 2);
    let linked = &response.results[0];
    assert_eq!(linked.magnet_url, None);
    assert!(!linked.provider_extra.contains_key("magnet_uri_fallback"));
    let hash_only = &response.results[1];
    let magnet = hash_only.magnet_url.as_deref().expect("fallback magnet");
    assert!(magnet.starts_with("magnet:?xt=urn:btih:1234567890abcdef1234567890abcdef12345678"));
    assert!(!hash_only.provider_extra.contains_key("magnet_uri_fallback"));
}
