//! Two indexers, each with its own context, run at the same time without
//! sharing anything: endpoints, credentials, profiles and mappings stay with
//! the context that owns them.

use super::*;
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// Pending exactly once, so two searches polled in turn interleave at every
/// request.
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

struct IsolatedIndexer {
    api_key: &'static str,
    profile: PluginNewznabProfile,
    urls: RefCell<Vec<String>>,
    yields: Cell<usize>,
}

fn profile(id: &str, base_url: &str, thumbs_up_attr: &str) -> PluginNewznabProfile {
    PluginNewznabProfile {
        profile_id: id.to_string(),
        canonical_base_url: base_url.to_string(),
        api_path: "/api".to_string(),
        api_key_parameter: "apikey".to_string(),
        request_interval_ms: 0,
        hourly_limit: None,
        daily_limit: None,
        retry_default_ms: 0,
        retry_max_ms: 0,
        retry_max_attempts: 0,
        retry_total_budget_ms: 0,
        page_size: 100,
        page_ceiling: None,
        default_request_parameters: BTreeMap::new(),
        allowed_response_formats: Vec::new(),
        response_attribute_mappings: vec![
            scryer_plugin_sdk::PluginNewznabResponseAttributeMapping {
                provider_names: vec![thumbs_up_attr.to_string()],
                canonical_field: scryer_plugin_sdk::PluginNewznabCanonicalAttribute::ThumbsUp,
                value_kind: scryer_plugin_sdk::PluginNewznabAttributeValueKind::Integer,
            },
        ],
        quirks: Vec::new(),
        scoring_policy_ids: Vec::new(),
    }
}

const FEED: &str = r#"<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/"><channel>
  <item>
    <title>Example.Release</title>
    <guid>example-1</guid>
    <newznab:attr name="upvotes" value="5"/>
    <newznab:attr name="likes" value="9"/>
  </item>
</channel></rss>"#;

impl NabContext for IsolatedIndexer {
    fn http(
        &self,
        request: PluginHttpRequest,
    ) -> impl Future<Output = Result<PluginHttpResponse, TransportError>> {
        async move {
            YieldOnce(false).await;
            self.yields.set(self.yields.get() + 1);
            let caps = request.url.contains("t=caps");
            self.urls.borrow_mut().push(request.url);
            Ok(PluginHttpResponse {
                status: if caps { 404 } else { 200 },
                headers: BTreeMap::new(),
                body: if caps {
                    Vec::new()
                } else {
                    FEED.as_bytes().to_vec()
                },
            })
        }
    }

    fn sleep(&self, _duration_ms: u64) -> impl Future<Output = ()> {
        YieldOnce(false)
    }

    fn monotonic_now_ms(&self) -> u64 {
        1_000
    }

    fn operation_deadline_monotonic_ms(&self) -> u64 {
        u64::MAX
    }

    fn wall_now_ms(&self) -> u64 {
        1_704_110_400_000
    }

    fn config_get(&self, key: &str) -> Option<String> {
        (key == "api_key").then(|| self.api_key.to_string())
    }

    fn provider_profile(&self) -> Result<Option<&PluginNewznabProfile>, InvalidProviderProfile> {
        Ok(Some(&self.profile))
    }

    fn state_get(&self, _key: &str) -> Option<Vec<u8>> {
        None
    }

    fn state_cas(&self, _key: &str, _expected: Option<&[u8]>, _replacement: Option<&[u8]>) -> bool {
        true
    }

    fn log(&self, _level: LogLevel, _message: &str) {}
}

async fn search(indexer: &IsolatedIndexer) -> SearchResponse {
    let config = NewznabConfig::from_context(indexer).expect("config from the context");
    let request = SearchRequest {
        query: "Example".to_string(),
        limit: 10,
        ..SearchRequest::default()
    };
    execute_full_search(indexer, &config, &request, extract_profile_metadata)
        .await
        .expect("search")
}

#[test]
fn two_indexers_with_different_profiles_run_together_without_sharing_state() {
    let first = IsolatedIndexer {
        api_key: "first-key",
        profile: profile("first", "https://first.example.invalid", "upvotes"),
        urls: RefCell::new(Vec::new()),
        yields: Cell::new(0),
    };
    let second = IsolatedIndexer {
        api_key: "second-key",
        profile: profile("second", "https://second.example.invalid", "likes"),
        urls: RefCell::new(Vec::new()),
        yields: Cell::new(0),
    };

    let mut first_search = std::pin::pin!(search(&first));
    let mut second_search = std::pin::pin!(search(&second));
    let mut context = Context::from_waker(Waker::noop());
    let (mut first_result, mut second_result) = (None, None);
    let mut interleaved = false;
    for _ in 0..1_000 {
        if first_result.is_none()
            && let Poll::Ready(result) = first_search.as_mut().poll(&mut context)
        {
            first_result = Some(result);
        }
        if second_result.is_none()
            && let Poll::Ready(result) = second_search.as_mut().poll(&mut context)
        {
            second_result = Some(result);
        }
        interleaved |= first.yields.get() > 0
            && second.yields.get() > 0
            && (first_result.is_none() || second_result.is_none());
        if first_result.is_some() && second_result.is_some() {
            break;
        }
    }
    let first_result = first_result.expect("first search finished");
    let second_result = second_result.expect("second search finished");
    assert!(interleaved, "both searches were in flight at once");

    for (indexer, own, other) in [
        (&first, "https://first.example.invalid/api", "second"),
        (&second, "https://second.example.invalid/api", "first"),
    ] {
        let urls = indexer.urls.borrow();
        assert!(!urls.is_empty());
        for url in urls.iter() {
            assert!(url.starts_with(own), "{url}");
            assert!(
                url.contains(&format!("apikey={}", indexer.api_key)),
                "{url}"
            );
            assert!(!url.contains(other), "{url}");
        }
    }

    assert_eq!(first_result.results.len(), 1);
    assert_eq!(second_result.results.len(), 1);
    assert_eq!(first_result.results[0].thumbs_up, Some(5));
    assert_eq!(second_result.results[0].thumbs_up, Some(9));
}
