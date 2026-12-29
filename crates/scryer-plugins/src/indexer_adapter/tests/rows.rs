//! The rows of a search, read from the JSON of a reply (contract 1.2) and from
//! a row stream (contract 1.3).

use scryer_application::{DownloadSourceKind, IndexerSearchResult};

use super::*;
use crate::wasmtime_host::component_host::ComponentInvocationError;
use crate::wasmtime_host::row_stream::RowsRefusal;

const JSON: &str = "indexer_json";
const STREAM: &str = "indexer_rows";

const DEADLINE: std::time::Duration = std::time::Duration::from_mins(1);

fn client(name: &str) -> WasmIndexerClient {
    let (wasm, descriptor) = row_component(name);
    component_client(wasm, descriptor, "http://127.0.0.1:9")
}

async fn search(client: &WasmIndexerClient, query: &str) -> AppResult<IndexerSearchResponse> {
    tokio::time::timeout(
        DEADLINE,
        client.search_with_request(
            PluginSearchRequest {
                query: query.to_string(),
                ..fixture_search_request()
            },
            SearchMode::Interactive,
            IndexerErrorOperation::InteractiveSearch,
            CancellationToken::new(),
            None,
            None,
        ),
    )
    .await
    .expect("search deadline")
}

/// Runs a plan with one strategy per `(id, query)`. Returns the events in order
/// and how the plan ended.
async fn plan(
    client: &WasmIndexerClient,
    strategies: &[(&str, &str)],
) -> (
    Vec<IndexerSearchStrategyEvent>,
    AppResult<PluginSearchPlanSummary>,
) {
    let (sender, mut receiver) = tokio::sync::mpsc::channel(8);
    let plan = PluginSearchPlanRequest {
        plan_id: "plan-fixture".into(),
        strategies: strategies
            .iter()
            .map(|(id, query)| PluginSearchStrategyRequest {
                strategy_id: (*id).to_string(),
                labels: Vec::new(),
                request: PluginSearchRequest {
                    query: (*query).to_string(),
                    ..fixture_search_request()
                },
            })
            .collect(),
    };
    let sink = IndexerSearchStrategyEventSink::new(sender);
    let ended = tokio::time::timeout(
        DEADLINE,
        client.invoke_component_search_plan(
            &plan,
            IndexerErrorOperation::InteractiveSearch,
            CancellationToken::new(),
            &sink,
        ),
    )
    .await
    .expect("plan deadline");
    drop(sink);
    let mut events = Vec::new();
    while let Some(event) = receiver.recv().await {
        events.push(event);
    }
    (events, ended)
}

fn titles_of(results: &[IndexerSearchResult]) -> Vec<&str> {
    results.iter().map(|result| result.title.as_str()).collect()
}

fn release_title(number: usize) -> String {
    format!("Example.Show.S01E{number:04}.1080p.WEB-DL.DDP5.1.H.264-GROUP")
}

fn assert_refused(error: &AppError, refusal: RowsRefusal, what: &str) {
    let failure = error
        .plugin_failure()
        .unwrap_or_else(|| panic!("{what}: a typed plugin failure, not {error:?}"));
    assert_eq!(failure.reason, refusal.reason(), "{what}");
    assert!(
        error.to_string().contains(&refusal.to_string()),
        "{what}: {error}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn both_contracts_give_the_same_results() {
    let (json, stream) = (client(JSON), client(STREAM));
    for query in ["releases 0", "releases 3", "shapes", "partial 2"] {
        let json = search(&json, query).await.expect(query);
        let stream = search(&stream, query).await.expect(query);
        assert_eq!(json.results, stream.results, "{query}");
        assert_eq!(json.completion, stream.completion, "{query}");
        for response in [json, stream] {
            assert_eq!(
                (
                    response.api_current,
                    response.api_max,
                    response.grab_current,
                    response.grab_max,
                    response.next_cursor,
                ),
                (Some(3), Some(100), Some(1), Some(10), None),
                "{query}"
            );
        }
    }
    let (json, stream) = (
        search(&json, "refused").await.unwrap_err(),
        search(&stream, "refused").await.unwrap_err(),
    );
    assert_eq!(json.to_string(), stream.to_string());
    assert!(json.to_string().contains("the provider refused"), "{json}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_streamed_row_keeps_every_field() {
    let response = search(&client(STREAM), "shapes").await.expect("the search");
    assert_eq!(response.completion, IndexerSearchCompletion::Complete);
    let [bare, full, release] = response.results.as_slice() else {
        panic!("three rows, not {}", response.results.len());
    };

    assert_eq!(bare.title, "Bare");
    assert!(bare.extra.is_empty(), "{:?}", bare.extra);
    assert_eq!(bare.download_url, None);
    assert_eq!(bare.http, None);

    assert_eq!(full.title, "Example.Film.2026.2160p.WEB-DL");
    assert_eq!(full.link.as_deref(), Some("https://video.invalid/watch/1"));
    assert_eq!(full.size_bytes, Some(5_000_000_000));
    assert_eq!(full.thumbs_up, Some(5));
    assert_eq!(full.thumbs_down, Some(1));
    assert_eq!(full.indexer_languages, Some(vec!["Japanese".to_string()]));
    assert_eq!(full.indexer_subtitles, Some(vec!["English".to_string()]));
    assert_eq!(full.password_hint.as_deref(), Some("example-password"));
    assert_eq!(
        full.extra.get("nested"),
        Some(&serde_json::json!({"a": [1, null, "b"]}))
    );
    let http = full.http.as_ref().expect("the web release");
    assert_eq!(
        http.availability,
        scryer_plugin_sdk::HttpAvailability::GeoRestricted
    );
    assert_eq!(http.playlist.as_ref().and_then(|list| list.count), Some(8));
    let resource = http.resources.first().expect("the resource");
    assert_eq!(resource.transport, scryer_plugin_sdk::HttpTransport::Hls);
    assert_eq!(resource.validators.checksum.as_deref(), Some("sum"));
    assert_eq!(
        resource.video.as_ref().and_then(|video| video.fps),
        Some(23.976)
    );

    assert_eq!(release.title, release_title(7));
    assert_eq!(
        release.download_url.as_deref(),
        Some("https://tracker.invalid/download/7/example.torrent")
    );
    assert_eq!(release.size_bytes, Some(1_500_000_000));
    assert_eq!(release.indexer_grabs, Some(12));
    assert_eq!(release.source_kind, Some(DownloadSourceKind::TorrentFile));
    assert_eq!(
        release.extra.get("freeleech"),
        Some(&serde_json::Value::from(true))
    );
    assert_eq!(
        release.extra.get("seeders"),
        Some(&serde_json::Value::from(7))
    );
    assert_eq!(release.response_attributes.original.len(), 4);
    assert_eq!(
        release.response_attributes.tvdb_id.as_deref(),
        Some("123456")
    );
    assert_eq!(release.response_attributes.categories, ["5000", "5040"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn rows_ahead_of_a_partial_error_are_kept() {
    let response = search(&client(STREAM), "partial 2").await.expect("rows");
    assert_eq!(
        titles_of(&response.results),
        [release_title(0), release_title(1)]
    );
    assert_eq!(
        response.completion,
        IndexerSearchCompletion::Partial {
            reason: Some(HostIncompleteReason::RateLimited),
            retry_after: Some(std::time::Duration::from_secs(30)),
        }
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn rows_ahead_of_any_other_error_are_discarded() {
    let client = client(STREAM);
    let error = search(&client, "refused-after 5").await.unwrap_err();
    assert!(
        error.to_string().contains("the provider refused"),
        "{error}"
    );
    assert!(
        client.component.actor.lock().await.is_some(),
        "an answer, even an error, keeps the instance"
    );
    // Nor do they turn up in the next answer of the same instance.
    let next = search(&client, "releases 1").await.expect("the search");
    assert_eq!(titles_of(&next.results), [release_title(0)]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_answers_each_strategy_with_its_own_rows() {
    for name in [JSON, STREAM] {
        let (events, ended) = plan(
            &client(name),
            &[
                ("first", "releases 2"),
                ("second", "refused"),
                ("third", "partial 1"),
                ("fourth", "releases 0"),
            ],
        )
        .await;
        assert_eq!(
            ended.expect("the summary").emitted_strategy_ids,
            ["first", "second", "third", "fourth"],
            "{name}"
        );
        let [first, second, third, fourth] = events.as_slice() else {
            panic!("{name}: four events, not {}", events.len());
        };
        assert_eq!(first.strategy_id, "first");
        let response = first.response.as_ref().expect("the first answer");
        assert_eq!(
            titles_of(&response.results),
            [release_title(0), release_title(1)],
            "{name}"
        );
        assert_eq!(response.completion, IndexerSearchCompletion::Complete);
        assert_eq!(second.strategy_id, "second");
        assert!(second.response.is_err(), "{name}");
        assert_eq!(third.strategy_id, "third");
        let response = third.response.as_ref().expect("the third answer");
        assert_eq!(titles_of(&response.results), [release_title(0)], "{name}");
        assert_eq!(
            response.completion,
            IndexerSearchCompletion::Partial {
                reason: Some(HostIncompleteReason::RateLimited),
                retry_after: Some(std::time::Duration::from_secs(30)),
            },
            "{name}"
        );
        assert_eq!(fourth.strategy_id, "fourth");
        let response = fourth.response.as_ref().expect("the fourth answer");
        assert!(response.results.is_empty(), "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_search_that_breaks_the_row_contract_ends() {
    let client = client(STREAM);
    for (query, refusal) in [
        ("second-stream", RowsRefusal::SecondStream),
        ("open-stream", RowsRefusal::StreamOpen),
        ("unclosed", RowsRefusal::StreamOpen),
        ("rows-in-json", RowsRefusal::RowsInJson),
        ("named-strategy", RowsRefusal::WrongStrategy),
    ] {
        let error = search(&client, query).await.unwrap_err();
        assert_refused(&error, refusal, query);
        let next = search(&client, "releases 1").await.expect(query);
        assert_eq!(titles_of(&next.results), [release_title(0)], "{query}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_that_breaks_the_row_contract_ends() {
    let client = client(STREAM);
    for (strategies, refusal) in [
        (&[("first", "unnamed")][..], RowsRefusal::WrongStrategy),
        (&[("first", "unknown")], RowsRefusal::WrongStrategy),
        (
            &[("first", "for second"), ("second", "releases 1")],
            RowsRefusal::WrongStrategy,
        ),
        (&[("first", "unclosed")], RowsRefusal::StreamOpen),
        (&[("first", "rows-in-json")], RowsRefusal::RowsInJson),
        (&[("first", "no-event")], RowsRefusal::Unclaimed),
        (
            &[("first", "no-event"), ("second", "releases 1")],
            RowsRefusal::SecondStream,
        ),
    ] {
        let what = format!("{strategies:?}");
        let (events, ended) = plan(&client, strategies).await;
        assert_refused(&ended.unwrap_err(), refusal, &what);
        assert!(events.is_empty(), "{what}: {events:?}");
        assert!(client.component.actor.lock().await.is_none(), "{what}");
    }
}

/// Runs one search on a fresh instance, under `limits`.
async fn search_within(
    client: &WasmIndexerClient,
    query: &str,
    limits: RowLimits,
    token: CancellationToken,
) -> Result<Result<ComponentReply, ComponentInvocationError>, ComponentCallError> {
    let mut actor = client
        .initialize_component(&CancellationToken::new())
        .await
        .expect("the instance");
    client.component.host.bind_cancellation(token);
    let request = scryer_codec::json::to_vec(&PluginSearchRequest {
        query: query.to_string(),
        ..fixture_search_request()
    })
    .expect("the request");
    let scope = RowScope {
        limits,
        ..client.row_scope(RowStrategies::Search)
    };
    tokio::time::timeout(DEADLINE, actor.search(request, scope))
        .await
        .expect("search deadline")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stream_past_its_bounds_ends_the_search() {
    let client = client(STREAM);
    let run = async |query, rows, bytes| {
        search_within(
            &client,
            query,
            RowLimits { rows, bytes },
            CancellationToken::new(),
        )
        .await
    };
    const MIB: usize = 1024 * 1024;

    let reply = run("releases 3", 3, MIB)
        .await
        .expect("within the bounds")
        .expect("an answer");
    let ReplyRows::Streamed(Some(rows)) = reply.rows else {
        panic!("the rows are streamed");
    };
    assert_eq!(rows.rows.len(), 3);

    for (query, rows, bytes, refusal) in [
        ("releases 4", 3, MIB, RowsRefusal::TooManyRows),
        // A guest that never stops is stopped by either bound.
        ("endless", 50, MIB, RowsRefusal::TooManyRows),
        ("endless", usize::MAX, MIB, RowsRefusal::TooManyBytes),
        // One row is refused before the host copies it.
        ("wide 200000", 10, 100_000, RowsRefusal::TooManyBytes),
    ] {
        let ended = run(query, rows, bytes).await;
        assert_eq!(
            ended.err(),
            Some(ComponentCallError::Rows(refusal)),
            "{query}"
        );
    }
    assert_eq!(
        RowsRefusal::TooManyRows.reason(),
        PluginFailureReason::ResourceLimit
    );
    assert_eq!(
        RowsRefusal::TooManyBytes.reason(),
        PluginFailureReason::ResourceLimit
    );
}

/// The guest of an endless stream finds the read end gone and returns by itself.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_search_makes_the_guest_stop() {
    let client = client(STREAM);
    let token = CancellationToken::new();
    token.cancel();
    let ended = search_within(
        &client,
        "endless",
        RowLimits::for_responses_of(client.component.host.max_response_bytes()),
        token,
    )
    .await
    .expect("the guest returns");
    assert_eq!(ended.err(), Some(ComponentInvocationError::Cancelled));
    assert_eq!(
        client.component.host.state_snapshot().get("stopped"),
        Some(&b"yes".to_vec())
    );
}

/// Polls `call` until its guest waits at the gate, and then drops it: what a
/// caller does whose own deadline passes first.
async fn abandon_at_the_gate<T>(client: &WasmIndexerClient, call: impl Future<Output = T>) {
    let mut call = std::pin::pin!(call);
    let waiting = async {
        while !client
            .component
            .host
            .state_snapshot()
            .contains_key("waiting")
        {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(DEADLINE, async {
        tokio::select! {
            _ = &mut call => panic!("a gated call does not answer"),
            () = waiting => {}
        }
    })
    .await
    .expect("the guest reaches the gate");
}

/// The rows an abandoned search would still send belong to nobody. The guest of
/// the second search lets the first one go on, if that is still there.
#[tokio::test(flavor = "multi_thread")]
async fn a_search_never_meets_an_abandoned_one() {
    for (query, titles) in [
        (
            "beside releases 3",
            vec![release_title(0), release_title(1), release_title(2)],
        ),
        ("beside releases 0", Vec::new()),
    ] {
        let client = client(STREAM);
        // The instance is one that has served a call and was kept.
        search(&client, "releases 1").await.expect("the search");
        assert!(client.component.actor.lock().await.is_some());

        abandon_at_the_gate(&client, search(&client, "gated releases 2")).await;
        assert!(client.component.actor.lock().await.is_none(), "{query}");

        let next = search(&client, query).await.expect(query);
        assert_eq!(titles_of(&next.results), titles, "{query}");
        assert_eq!(next.completion, IndexerSearchCompletion::Complete);
        assert!(client.component.actor.lock().await.is_some(), "{query}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_never_meets_an_abandoned_one() {
    let client = client(STREAM);
    abandon_at_the_gate(&client, plan(&client, &[("first", "gated releases 2")])).await;
    assert!(client.component.actor.lock().await.is_none());

    let (events, ended) = plan(
        &client,
        &[("first", "beside releases 3"), ("second", "releases 0")],
    )
    .await;
    assert_eq!(
        ended.expect("the summary").emitted_strategy_ids,
        ["first", "second"]
    );
    let answers = events
        .iter()
        .map(|event| {
            let response = event.response.as_ref().expect("an answer");
            (event.strategy_id.as_str(), response.results.len())
        })
        .collect::<Vec<_>>();
    assert_eq!(answers, [("first", 3), ("second", 0)]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_search_never_meets_an_abandoned_action() {
    let client = client(STREAM);
    let payload = serde_json::json!({});
    let action = client.invoke_action::<_, serde_json::Value>(
        "gated probe",
        &payload,
        "probe",
        IndexerErrorOperation::InteractiveSearch,
        |error| AppError::Repository(error.to_string()),
    );
    abandon_at_the_gate(&client, action).await;
    assert!(client.component.actor.lock().await.is_none());

    let next = search(&client, "beside releases 1")
        .await
        .expect("the search");
    assert_eq!(titles_of(&next.results), [release_title(0)]);
}

fn decoded(json: &str) -> Result<SearchReply, ReplyFault> {
    decode_reply(
        &row_context(),
        ComponentReply {
            json: json.as_bytes().to_vec(),
            rows: ReplyRows::InJson,
        },
    )
}

#[test]
fn a_json_reply_is_read_in_any_order_of_its_members() {
    for json in [
        r#"{"ok":{"next_cursor":"two","unknown":{"a":[1]},"results":[{"title":"One"},{"title":"Two","unknown":1}],"api_max":null}}"#,
        r#"{"ok":{"results":[{"title":"One"},{"unknown":1,"title":"Two"}],"api_max":null,"next_cursor":"two","unknown":{"a":[1]}}}"#,
    ] {
        let Ok(SearchReply::Answered(page)) = decoded(json) else {
            panic!("an answer: {json}");
        };
        assert_eq!(titles_of(&page.results), ["One", "Two"]);
        assert_eq!(page.next_cursor.as_deref(), Some("two"));
        assert_eq!(page.api_max, None);
    }
    for json in [
        r#"{"err":{"code":"temporary","public_message":"stopped","details":{"kind":"indexer_search","value":{"code":"partial_results","response":{"results":[{"title":"One"}]},"reason":"rate_limited","retry_after_seconds":30}}}}"#,
        r#"{"err":{"details":{"value":{"retry_after_seconds":30,"reason":"rate_limited","response":{"results":[{"title":"One"}]},"code":"partial_results"},"kind":"indexer_search"},"public_message":"stopped","code":"temporary"}}"#,
    ] {
        let reply = decoded(json).expect(json);
        let SearchReply::Partial {
            page,
            reason: PluginIncompleteReason::RateLimited,
            retry_after_seconds: Some(30),
        } = reply
        else {
            panic!("partial results, not {reply:?}");
        };
        assert_eq!(titles_of(&page.results), ["One"]);
    }
}

#[test]
fn a_json_error_without_rows_keeps_its_details() {
    let reply = decoded(
        r#"{"err":{"code":"rate_limited","public_message":"slow down","debug_message":"429","retry_after_seconds":60,"details":{"kind":"indexer_search","value":{"code":"deferred","reason":"rate_limited","retry_after_seconds":60}}}}"#,
    )
    .expect("an error is an answer");
    let SearchReply::Failed(error) = reply else {
        panic!("an error, not {reply:?}");
    };
    assert_eq!(error.code, PluginErrorCode::RateLimited);
    assert_eq!(error.public_message, "slow down");
    assert_eq!(error.debug_message.as_deref(), Some("429"));
    assert_eq!(error.retry_after_seconds, Some(60));
    assert_matches!(
        error.details,
        Some(PluginErrorDetails::IndexerSearch(
            IndexerSearchPluginError::Deferred {
                reason: PluginIncompleteReason::RateLimited,
                retry_after_seconds: Some(60),
            }
        ))
    );
}

#[test]
fn a_json_reply_of_another_shape_is_unreadable() {
    for json in [
        "{}",
        r#"{"other":{}}"#,
        r#"{"ok":{"results":{}}}"#,
        r#"{"ok":{"results":[{"title":1}]}}"#,
        r#"{"ok":{"results":[],"results":[]}}"#,
        r#"{"err":{"public_message":"no code"}}"#,
        r#"{"err":{"code":"temporary","public_message":"","details":{"kind":"indexer_search","value":{"code":"partial_results","reason":"rate_limited"}}}}"#,
        r#"{"ok":{}}{"ok":{}}"#,
    ] {
        assert_matches!(decoded(json), Err(ReplyFault::Unreadable(_)), "{json}");
    }
}
