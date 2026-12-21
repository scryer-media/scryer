//! A cancelled operation starts no further request: not another page, not a
//! catch-up page, not a fallback tier.

use super::*;
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

const PAGE_SIZE: usize = 2;

/// Serves full pages forever and reports cancelled once `cancel_after` feed
/// requests have been answered.
struct CancellingIndexer {
    cancel_after: usize,
    /// Items on every feed page.
    page_items: usize,
    feed_requests: Cell<usize>,
    urls: RefCell<Vec<String>>,
}

fn full_page(offset: usize, items: usize) -> String {
    let mut body = String::from("<rss><channel>");
    for index in offset..offset + items {
        body.push_str(&format!(
            "<item><title>Example.Release.{index}</title><guid>guid-{index}</guid>\
             <pubDate>Mon, 01 Jan 2024 00:{:02}:00 +0000</pubDate></item>",
            59 - index.min(59)
        ));
    }
    body.push_str("</channel></rss>");
    body
}

impl NabContext for CancellingIndexer {
    fn http(
        &self,
        request: PluginHttpRequest,
    ) -> impl Future<Output = Result<PluginHttpResponse, TransportError>> {
        let caps = request.url.contains("t=caps");
        let offset = request
            .url
            .split(['?', '&'])
            .find_map(|pair| pair.strip_prefix("offset="))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        self.urls.borrow_mut().push(request.url);
        if !caps {
            self.feed_requests.set(self.feed_requests.get() + 1);
        }
        std::future::ready(Ok(PluginHttpResponse {
            status: if caps { 404 } else { 200 },
            headers: BTreeMap::new(),
            body: if caps {
                Vec::new()
            } else {
                full_page(offset, self.page_items).into_bytes()
            },
        }))
    }

    fn sleep(&self, _duration_ms: u64) -> impl Future<Output = ()> {
        std::future::ready(())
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

    fn config_get(&self, _key: &str) -> Option<String> {
        None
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

    fn is_cancelled(&self) -> bool {
        self.feed_requests.get() >= self.cancel_after
    }
}

fn config() -> NewznabConfig {
    NewznabConfig {
        base_url: "https://nab.example.invalid".to_string(),
        api_key: String::new(),
        api_path: "/api".to_string(),
        additional_params: String::new(),
        page_size: PAGE_SIZE,
        http_behavior: NewznabHttpBehavior {
            max_search_pages: 10,
            ..NewznabHttpBehavior::default()
        },
    }
}

fn run(indexer: &CancellingIndexer, request: &SearchRequest) -> Result<SearchResponse, Error> {
    let config = config();
    let future = execute_full_search(indexer, &config, request, extract_base_metadata);
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match Pin::as_mut(&mut future).poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the indexer never suspends"),
    }
}

fn rss_catch_up() -> SearchRequest {
    SearchRequest {
        categories: vec!["5000".to_string()],
        rss_catch_up: Some(PluginRssCatchUp {
            last_seen_published_at: "2000-01-01T00:00:00Z".to_string(),
            last_seen_identity: None,
        }),
        ..SearchRequest::default()
    }
}

#[test]
fn an_uncancelled_catch_up_reads_further_pages() {
    let indexer = CancellingIndexer {
        cancel_after: usize::MAX,
        page_items: PAGE_SIZE,
        feed_requests: Cell::new(0),
        urls: RefCell::new(Vec::new()),
    };
    // Ten pages, then the ceiling: the outcome is a partial answer.
    let _ = run(&indexer, &rss_catch_up());
    assert!(
        indexer.feed_requests.get() > 1,
        "{:?}",
        indexer.urls.borrow()
    );
}

#[test]
fn a_cancel_between_pages_sends_no_further_request() {
    let indexer = CancellingIndexer {
        cancel_after: 1,
        page_items: PAGE_SIZE,
        feed_requests: Cell::new(0),
        urls: RefCell::new(Vec::new()),
    };
    let outcome = run(&indexer, &rss_catch_up());
    assert_eq!(
        indexer.feed_requests.get(),
        1,
        "{:?}",
        indexer.urls.borrow()
    );
    assert!(
        matches!(outcome, Err(Error::Cancelled)),
        "{:?}",
        outcome.as_ref().err().map(|error| (
            error.to_string(),
            error.as_plugin_error().map(|e| e.debug_message.clone())
        ))
    );
}

#[test]
fn a_cancel_before_the_first_request_sends_nothing() {
    let indexer = CancellingIndexer {
        cancel_after: 0,
        page_items: PAGE_SIZE,
        feed_requests: Cell::new(0),
        urls: RefCell::new(Vec::new()),
    };
    let request = SearchRequest {
        query: "Example".to_string(),
        limit: 10,
        ..SearchRequest::default()
    };
    let outcome = run(&indexer, &request);
    assert!(
        indexer.urls.borrow().is_empty(),
        "{:?}",
        indexer.urls.borrow()
    );
    assert!(
        matches!(outcome, Err(Error::Cancelled)),
        "{:?}",
        outcome.as_ref().err().map(|error| (
            error.to_string(),
            error.as_plugin_error().map(|e| e.debug_message.clone())
        ))
    );
}

#[test]
fn a_cancel_during_a_long_page_ends_its_read() {
    let request = SearchRequest {
        query: "Example".to_string(),
        limit: 1,
        ..SearchRequest::default()
    };
    // Cancelled once the page is answered. A page too short to be asked
    // during its read is read whole and answers the search.
    let short = CancellingIndexer {
        cancel_after: 1,
        page_items: PAGE_SIZE,
        feed_requests: Cell::new(0),
        urls: RefCell::new(Vec::new()),
    };
    let outcome = run(&short, &request);
    assert!(
        outcome.is_ok(),
        "{:?}",
        outcome.err().map(|e| e.to_string())
    );

    // A long page is asked during its read and stops there.
    let long = CancellingIndexer {
        cancel_after: 1,
        page_items: 600,
        feed_requests: Cell::new(0),
        urls: RefCell::new(Vec::new()),
    };
    let outcome = run(&long, &request);
    assert_eq!(long.feed_requests.get(), 1, "{:?}", long.urls.borrow());
    assert!(
        matches!(outcome, Err(Error::Cancelled)),
        "{:?}",
        outcome.err().map(|e| e.to_string())
    );

    // Not cancelled, the same long page answers the search.
    let uncancelled = CancellingIndexer {
        cancel_after: usize::MAX,
        page_items: 600,
        feed_requests: Cell::new(0),
        urls: RefCell::new(Vec::new()),
    };
    let outcome = run(&uncancelled, &request);
    assert!(
        outcome.is_ok(),
        "{:?}",
        outcome.err().map(|e| e.to_string())
    );
}
