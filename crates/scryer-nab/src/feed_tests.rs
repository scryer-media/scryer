//! One read of a feed body: synthetic documents with explicit expectations.

use scryer_codec::json::JsonErrorKind;

use super::*;

fn options(limit: usize) -> FeedOptions<'static> {
    FeedOptions {
        limit,
        extract: extract_base_metadata,
        profile: None,
        keep_overflow: false,
    }
}

fn read(body: &str) -> ParsedFeed {
    parse_feed(body, options(100))
}

fn page(body: &str) -> FeedPage {
    match read(body).page {
        Ok(page) => page,
        Err(failure) => panic!("expected a complete feed, got {failure}"),
    }
}

fn failure(body: &str) -> FeedFailure {
    match read(body).page {
        Ok(page) => panic!("expected a failure, got {} items", page.item_count),
        Err(failure) => failure,
    }
}

fn attribute<'a>(result: &'a SearchResult, name: &str) -> &'a PluginReleaseAttribute {
    result
        .attributes
        .iter()
        .find(|attribute| attribute.name == name)
        .unwrap_or_else(|| panic!("no {name} attribute"))
}

#[test]
fn cdata_html_entities_and_comments_read_as_text() {
    let body = r#"<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0"><channel>
  <!-- a comment before the first item -->
  <item>
    <title><![CDATA[Example <b>Show</b> & Friends]]></title>
    <guid>  guid-&amp;-1  </guid>
    <!-- a comment inside an item -->
    <link>https://example.invalid/get?id=1&amp;key=abc</link>
    <comments>https://example.invalid/details/1#comments</comments>
    <pubDate>Mon, 01 Jan 2024 00:00:00 +0000</pubDate>
  </item>
</channel></rss>"#;
    let page = page(body);
    assert_eq!(page.item_count, 1);
    let result = &page.results[0];
    assert_eq!(result.title, "Example <b>Show</b> & Friends");
    assert_eq!(result.guid.as_deref(), Some("guid-&-1"));
    assert_eq!(
        result.link.as_deref(),
        Some("https://example.invalid/get?id=1&key=abc")
    );
    assert_eq!(
        result.info_url.as_deref(),
        Some("https://example.invalid/details/1")
    );
    assert_eq!(
        result.published_at.as_deref(),
        Some("Mon, 01 Jan 2024 00:00:00 +0000")
    );
}

#[test]
fn both_attr_forms_and_both_quote_styles_decode_once_each() {
    let body = r#"<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/"><channel>
  <item>
    <title>Example.Release</title>
    <newznab:attr name="grabs" value="12"/>
    <newznab:attr name='size' value='1,024'></newznab:attr>
    <newznab:attr name="tag" value="a &amp; b"/>
  </item>
</channel></rss>"#;
    let page = page(body);
    let result = &page.results[0];
    assert_eq!(result.grabs, Some(12));
    // No enclosure length: the size attribute stands in, commas dropped.
    assert_eq!(result.size_bytes, Some(1024));
    assert_eq!(attribute(result, "tag").value, "a & b");
    let names: Vec<&str> = result
        .attributes
        .iter()
        .map(|attribute| attribute.name.as_str())
        .collect();
    assert_eq!(names, ["grabs", "size", "tag"]);
}

#[test]
fn namespace_prefixes_and_a_default_namespace_resolve_per_attr() {
    let body = r#"<rss xmlns="http://example.invalid/default"
     xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/"
     xmlns:torznab="http://torznab.com/schemas/2015/feed"
     xmlns:nz="http://www.newznab.com/DTD/2010/feeds/attributes/"><channel>
  <item>
    <title>Example.Torrent</title>
    <enclosure url="https://example.invalid/dl/1.torrent" length="2048" type="application/x-bittorrent"/>
    <torznab:attr name="seeders" value="7"/>
    <nz:attr name="grabs" value="3"/>
    <attr name="genre" value="Drama"/>
  </item>
</channel></rss>"#;
    let page = page(body);
    let result = &page.results[0];
    assert_eq!(result.size_bytes, Some(2048));
    assert_eq!(
        result.download_url.as_deref(),
        Some("https://example.invalid/dl/1.torrent")
    );
    assert_eq!(
        result.provider_extra.get("enclosure_type"),
        Some(&serde_json::Value::from("application/x-bittorrent"))
    );

    let seeders = attribute(result, "seeders");
    assert_eq!(seeders.namespace.as_deref(), Some("torznab"));
    assert_eq!(
        seeders.namespace_uri.as_deref(),
        Some("http://torznab.com/schemas/2015/feed")
    );
    let grabs = attribute(result, "grabs");
    assert_eq!(grabs.namespace.as_deref(), Some("nz"));
    assert_eq!(
        grabs.namespace_uri.as_deref(),
        Some("http://www.newznab.com/DTD/2010/feeds/attributes/")
    );
    let genre = attribute(result, "genre");
    assert_eq!(genre.namespace, None);
    assert_eq!(
        genre.namespace_uri.as_deref(),
        Some("http://example.invalid/default")
    );
    assert_eq!(result.grabs, Some(3));
}

#[test]
fn a_provider_error_document_is_found_and_is_not_a_feed() {
    let parsed = read(
        r#"<?xml version="1.0"?><error code="100" description="Incorrect user credentials"/>"#,
    );
    assert_eq!(
        parsed.provider_error,
        Some(ProviderError {
            code: "100".into(),
            description: "Incorrect user credentials".into(),
        })
    );
    assert!(parsed.page.is_err());
}

#[test]
fn an_error_document_is_read_in_any_spelling() {
    for body in [
        r#"<error code="100" description="Incorrect user credentials"/>"#,
        r#"<Error code="100" description="Incorrect user credentials"/>"#,
        r#"<ERROR Code="100" Description="Incorrect user credentials"></ERROR>"#,
        r#"<newznab:error code="100" description="Incorrect user credentials"/>"#,
        r#"<nz:Error xmlns:nz="http://www.newznab.com/DTD/2010/feeds/attributes/" code="100" description="Incorrect user credentials"/>"#,
        "<Error\n code='100' description='Incorrect user credentials' />",
        r#"<?xml version="1.0"?><Error code="100" description="Incorrect user credentials"/>"#,
        r#"<rss><Error code="100" description="Incorrect user credentials"/></rss>"#,
    ] {
        for body in [body.to_string(), format!("\u{feff}{body}")] {
            assert_eq!(FeedFormat::detect(&body), FeedFormat::Xml, "{body}");
            assert_eq!(
                read(&body).provider_error,
                Some(ProviderError {
                    code: "100".into(),
                    description: "Incorrect user credentials".into(),
                }),
                "{body}"
            );
        }
    }
    // Other names stay what they were.
    for body in [
        r#"<errata code="100" description="x"/>"#,
        r#"<my-error code="100" description="x"/>"#,
        r#"<error:note code="100" description="x"/>"#,
    ] {
        assert_eq!(read(body).provider_error, None, "{body}");
    }
    let in_item = r#"<rss><channel><item><title>Example.One</title><x:Error code="1" description="x"/></item></channel></rss>"#;
    let parsed = read(in_item);
    assert_eq!(parsed.provider_error, None);
    assert_eq!(parsed.page.expect("a complete feed").results.len(), 1);
}

#[test]
fn an_error_after_the_items_is_still_found() {
    let body = r#"<rss><channel>
  <item><title>Example.One</title></item>
  <error code="500" description="Request limit reached"/>
</channel></rss>"#;
    let parsed = read(body);
    assert_eq!(
        parsed.provider_error.map(|error| error.code),
        Some("500".to_string())
    );
}

#[test]
fn an_account_status_reports_a_failure_from_any_position() {
    let body = r#"<rss><channel>
  <item><title>Example.One</title></item>
  <account status="Account disabled"/>
</channel></rss>"#;
    assert_eq!(
        read(body).provider_error,
        Some(ProviderError {
            code: "unknown".into(),
            description: "Account disabled".into(),
        })
    );
    let healthy = r#"<rss><channel><account status="ok"/></channel></rss>"#;
    assert_eq!(read(healthy).provider_error, None);
}

#[test]
fn truncated_and_mismatched_documents_fail_with_their_kind() {
    let truncated = failure("<rss><channel><item><title>Example");
    assert_eq!(
        truncated.kind,
        IndexerSearchInvalidResponseKind::TruncatedBody
    );

    let mismatched = failure("<rss><channel><item><title>Example</guid></item></channel></rss>");
    assert_eq!(
        mismatched.kind,
        IndexerSearchInvalidResponseKind::MalformedBody
    );
    assert!(
        mismatched
            .to_string()
            .starts_with("invalid Newznab XML feed: ")
    );

    let wrong_root = failure("<?xml version=\"1.0\"?><feed><entry/></feed>");
    assert_eq!(
        wrong_root.kind,
        IndexerSearchInvalidResponseKind::InvalidRoot
    );
    assert_eq!(
        wrong_root.to_string(),
        "invalid Newznab XML feed root: expected rss, found feed"
    );

    let html = failure("<!DOCTYPE html><html><body>sign in</body></html>");
    assert_eq!(
        html.kind,
        IndexerSearchInvalidResponseKind::UnexpectedContentType
    );
}

#[test]
fn items_past_the_limit_are_counted_and_still_validated() {
    let complete = r#"<rss><channel>
  <item><title>Example.One</title></item>
  <item><title>Example.Two</title></item>
  <item><title>Example.Three</title></item>
</channel></rss>"#;
    let parsed = parse_feed(complete, options(1))
        .page
        .expect("complete feed");
    assert_eq!(parsed.item_count, 3);
    assert_eq!(parsed.results.len(), 1);
    assert!(parsed.overflow.is_empty());

    let broken_late = r#"<rss><channel>
  <item><title>Example.One</title></item>
  <item><title>Example.Two</guid></item>
</channel></rss>"#;
    let failure = parse_feed(broken_late, options(1))
        .page
        .expect_err("a malformed item past the limit fails the page");
    assert_eq!(
        failure.kind,
        IndexerSearchInvalidResponseKind::MalformedBody
    );
}

#[test]
fn kept_overflow_holds_the_releases_past_the_limit() {
    let body = r#"<rss><channel>
  <item><title>Example.One</title></item>
  <item><title></title></item>
  <item><title>Example.Three</title></item>
</channel></rss>"#;
    let mut parsed = parse_feed(
        body,
        FeedOptions {
            keep_overflow: true,
            ..options(1)
        },
    );
    let kept = parsed.page.as_ref().expect("complete feed");
    assert_eq!(kept.results.len(), 1);
    assert_eq!(kept.overflow.len(), 1);
    assert_eq!(kept.overflow[0].title, "Example.Three");
    parsed.drop_overflow();
    assert!(parsed.page.expect("complete feed").overflow.is_empty());
}

#[test]
fn json_single_item_and_arrays_read_alike() {
    let single = r#"{"channel":{"item":{"title":"Example.One","attr":{"@attributes":{"name":"grabs","value":"4"}},"category":"5030"}}}"#;
    let single = page(single);
    assert_eq!(single.item_count, 1);
    assert_eq!(single.results[0].grabs, Some(4));

    let many = r#"{"channel":{"item":[
        {"title":"Example.One","newznab:attr":[
            {"@attributes":{"name":"grabs","value":"4"}},
            {"@attributes":{"name":"size","value":"10"}}
        ],"category":["5030","5040"],
         "enclosure":{"@attributes":{"url":"https://example.invalid/dl/1","length":"2,048","type":"application/x-nzb"}}},
        {"guid":"untitled"},
        {"title":"Example.Three","torznab:attr":{"@attributes":{"name":"seeders","value":"2"}}}
    ]},"apilimits":{"@attributes":{"apicurrent":"3","apimax":"100"}}}"#;
    let many = page(many);
    assert_eq!(many.item_count, 3);
    assert_eq!(many.results.len(), 2);
    let first = &many.results[0];
    assert_eq!(first.size_bytes, Some(2048));
    assert_eq!(first.grabs, Some(4));
    assert_eq!(
        attribute(first, "grabs").namespace.as_deref(),
        Some("newznab")
    );
    let categories: Vec<&str> = first
        .attributes
        .iter()
        .filter(|attribute| attribute.origin == PluginReleaseAttributeOrigin::Element)
        .map(|attribute| attribute.value.as_str())
        .collect();
    assert_eq!(categories, ["5030", "5040"]);
    assert_eq!(
        attribute(&many.results[1], "seeders").namespace.as_deref(),
        Some("torznab")
    );
    assert_eq!(many.limits.api_current, Some(3));
    assert_eq!(many.limits.api_max, Some(100));
}

#[test]
fn json_limit_counts_items_titled_or_not() {
    let body = r#"{"channel":{"item":[{"guid":"untitled"},{"title":"Example.Two"}]}}"#;
    let page = parse_feed(body, options(1)).page.expect("complete feed");
    assert_eq!(page.item_count, 2);
    assert!(page.results.is_empty());
}

#[test]
fn json_errors_and_missing_channels() {
    let parsed =
        read(r#"{"error":{"@attributes":{"code":"101","description":"Account suspended"}}}"#);
    assert_eq!(
        parsed.provider_error,
        Some(ProviderError {
            code: "101".into(),
            description: "Account suspended".into(),
        })
    );
    let missing = failure("{}");
    assert_eq!(missing.kind, IndexerSearchInvalidResponseKind::InvalidRoot);
    assert_eq!(
        missing.to_string(),
        "invalid Newznab JSON feed: missing channel root"
    );
    let malformed = failure(r#"{"channel":{"item":[{"title":"Example"#);
    assert_eq!(
        malformed.kind,
        IndexerSearchInvalidResponseKind::MalformedBody
    );
    assert!(
        malformed
            .to_string()
            .starts_with("invalid Newznab JSON feed: ")
    );
}

#[test]
fn empty_answers_are_told_from_full_ones() {
    assert!(read(r#"{"channel":{}}"#).looks_empty);
    assert!(read(r#"{"channel":{"item":[]}}"#).looks_empty);
    assert!(!read(r#"{"channel":{"item":{"title":"Example"}}}"#).looks_empty);
    assert!(!read("{not json").looks_empty);
    assert!(read("<rss><channel></channel></rss>").looks_empty);
    assert!(!read("<rss><channel><item><title>Example</title></item></channel></rss>").looks_empty);
    assert!(read("plain text").looks_empty);
    assert!(ParsedFeed::empty().looks_empty);
}

#[test]
fn a_channel_that_is_no_object_is_an_empty_unreadable_answer() {
    for channel in ["[]", "[1]", r#""""#, r#""items""#, "0", "-1", "1.5", "true"] {
        let parsed = read(&format!(r#"{{"channel":{channel}}}"#));
        assert!(parsed.looks_empty, "{channel}");
        let failure = parsed.page.expect_err("no feed");
        assert_eq!(
            failure.kind,
            IndexerSearchInvalidResponseKind::MalformedBody,
            "{channel}"
        );
        assert_eq!(
            failure.to_string(),
            "invalid Newznab JSON feed: channel is not an object"
        );
    }
    let null = read(r#"{"channel":null}"#);
    assert!(null.looks_empty);
    assert_eq!(
        null.page.expect_err("no feed").kind,
        IndexerSearchInvalidResponseKind::InvalidRoot
    );
    // Without the key, or cut short, the answer is broken rather than empty.
    assert!(!read("{}").looks_empty);
    assert!(!read(r#"{"channel":[]"#).looks_empty);
}

#[test]
fn a_byte_order_mark_is_skipped_in_either_format() {
    for body in [
        "\u{feff}<rss><channel><item><title>Example.One</title></item></channel></rss>",
        "\u{feff}<?xml version=\"1.0\"?><rss><channel><item><title>Example.One</title></item></channel></rss>",
        "\u{feff}{\"channel\":{\"item\":[{\"title\":\"Example.One\"}]}}",
    ] {
        let parsed = read(body);
        assert!(!parsed.looks_empty, "{body}");
        let page = parsed.page.expect("a complete feed");
        assert_eq!(page.results.len(), 1, "{body}");
        assert_eq!(page.results[0].title, "Example.One", "{body}");
    }
}

#[test]
fn invalid_utf8_is_replaced_rather_than_refused() {
    let mut bytes = b"<rss><channel><item><title>Example.".to_vec();
    bytes.push(0xff);
    bytes.extend_from_slice(b"</title></item></channel></rss>");
    let body = FeedBody::from(bytes::Bytes::from(bytes));
    let page = page(&body);
    assert_eq!(page.results[0].title, "Example.\u{fffd}");
}

#[test]
fn valid_utf8_is_kept_without_a_copy() {
    let bytes = "<rss><channel/></rss>".as_bytes().to_vec();
    let pointer = bytes.as_ptr();
    let body = FeedBody::from(bytes::Bytes::from(bytes));
    assert_eq!(body.as_ptr(), pointer);
}

#[test]
fn the_provider_profile_reaches_the_extractor() {
    fn profile_marker(
        _pairs: &[(String, String)],
        profile: Option<&PluginNewznabProfile>,
    ) -> ExtractedMetadata {
        let mut extra = HashMap::new();
        extra.insert(
            "profile_seen".to_string(),
            serde_json::Value::from(profile.is_some()),
        );
        (Vec::new(), None, extra)
    }
    let body = "<rss><channel><item><title>Example</title></item></channel></rss>";
    let page = parse_feed(
        body,
        FeedOptions {
            extract: profile_marker,
            ..options(10)
        },
    )
    .page
    .expect("complete feed");
    assert_eq!(
        page.results[0].provider_extra.get("profile_seen"),
        Some(&serde_json::Value::from(false))
    );
}

#[test]
fn a_malformed_page_holding_an_item_is_a_failure_not_an_empty_answer() {
    // The reader stops at the bare `<` before the item; the page still holds
    // one, so the search reports the malformed answer instead of falling back.
    let body = "<rss><channel><description>a < b</description>\
                <item><title>Example</title></item></channel></rss>";
    let parsed = read(body);
    assert!(parsed.page.is_err());
    assert!(!parsed.looks_empty);
    // A malformed page with no item anywhere reads as empty, as it always has.
    let parsed = read("<rss><channel><description>a < b</description></channel></rss>");
    assert!(parsed.page.is_err());
    assert!(parsed.looks_empty);
}

fn decode_item(body: &str) -> JsonItem<'_> {
    crate::codec::decode_json_str_seed(body, std::marker::PhantomData::<JsonItem<'_>>)
        .expect("a JSON item")
}

fn is_borrowed(text: Option<&Text<'_>>) -> bool {
    matches!(text, Some(Text(Cow::Borrowed(_))))
}

#[test]
fn json_strings_borrow_from_the_body_unless_escaped() {
    let item = decode_item(
        r#"{"title":"Example.Release","guid":"example-1","link":"https://example.invalid/1",
            "attr":[{"@attributes":{"name":"size","value":"1024"}}],
            "category":["2000","2040"],
            "comments":"Example \"quoted\""}"#,
    );
    assert!(is_borrowed(item.title.as_ref()));
    assert!(is_borrowed(item.guid.as_ref()));
    assert!(is_borrowed(item.link.as_ref()));
    let Some(Lenient(JsonAttributes(attributes))) = item.attr else {
        panic!("no attributes");
    };
    assert!(matches!(
        attributes.as_slice(),
        [(Cow::Borrowed("size"), Cow::Borrowed("1024"))]
    ));
    for category in item.category.expect("categories").into_iter() {
        assert!(matches!(category, Text(Cow::Borrowed(_))));
    }
    // An escape cannot be borrowed: the decoded value is owned.
    assert!(
        matches!(item.comments, Some(Text(Cow::Owned(ref text))) if text == "Example \"quoted\"")
    );
}

#[test]
fn json_items_past_the_limit_are_counted_and_validated_but_not_built() {
    let body = r#"{"channel":{"item":[{"title":"One"},{"title":"Two"},{"title":"Three"}]}}"#;
    let parsed = parse_feed(body, options(1));
    let page = parsed.page.expect("a page");
    assert_eq!(page.item_count, 3);
    assert_eq!(page.results.len(), 1);
    assert_eq!(page.results[0].title, "One");
    assert!(page.overflow.is_empty());

    // A malformed item past the limit still fails the whole page.
    let body = r#"{"channel":{"item":[{"title":"One"},{"title":["not","text"]}]}}"#;
    let failure = parse_feed(body, options(1))
        .page
        .expect_err("a malformed page");
    assert_eq!(
        failure.kind,
        IndexerSearchInvalidResponseKind::MalformedBody
    );
}

#[test]
fn a_json_number_in_a_string_field_fails_the_page() {
    for body in [
        r#"{"channel":{"item":{"title":1917}}}"#,
        r#"{"channel":{"item":{"title":"Example","guid":42}}}"#,
    ] {
        let failure = failure(body);
        assert_eq!(
            failure.kind,
            IndexerSearchInvalidResponseKind::MalformedBody,
            "{body}"
        );
        assert!(
            matches!(failure.detail, FeedFailureDetail::Json(_)),
            "{body}"
        );
    }
}

/// The attribute names and values of the one item `attr` is put on.
fn attributes_read(key: &str, attr: &str) -> Vec<(String, String)> {
    let body = format!(
        r#"{{"channel":{{"item":[{{"title":"Example.One","{key}":{attr},"guid":"example-1"}}]}}}}"#
    );
    let page = page(&body);
    assert_eq!(page.item_count, 1, "{attr}");
    assert_eq!(page.results.len(), 1, "{attr}");
    assert_eq!(page.results[0].title, "Example.One", "{attr}");
    assert_eq!(page.results[0].guid.as_deref(), Some("example-1"), "{attr}");
    page.results[0]
        .attributes
        .iter()
        .map(|attribute| (attribute.name.clone(), attribute.value.clone()))
        .collect()
}

#[test]
fn a_malformed_json_attribute_is_dropped_and_its_item_kept() {
    let malformed = [
        r#"{"@attributes":{"name":"size","value":true}}"#,
        r#"{"@attributes":{"name":"size","value":1024}}"#,
        r#"{"@attributes":{"name":"size","value":-1.5}}"#,
        r#"{"@attributes":{"name":"size","value":99999999999999999999999999}}"#,
        r#"{"@attributes":{"name":"size","value":["3000"]}}"#,
        r#"{"@attributes":{"name":"size","value":{"text":"3000"}}}"#,
        r#"{"@attributes":{"name":"size","value":null}}"#,
        r#"{"@attributes":{"name":5,"value":"3000"}}"#,
        r#"{"@attributes":{"name":"size"}}"#,
        r#"{"@attributes":{"name":"size","value":"1","value":"2"}}"#,
        r#"{"@attributes":"size"}"#,
        r#"{"@attributes":["size","3000"]}"#,
        r#"{"@attributes":null}"#,
        r#"{"name":"size","value":"3000"}"#,
        "{}",
        "[]",
        "null",
        "7",
        "true",
        r#""size""#,
    ];
    let good = r#"{"@attributes":{"name":"grabs","value":"4"}}"#;
    let none: Vec<(String, String)> = Vec::new();
    let kept = vec![("grabs".to_string(), "4".to_string())];
    for key in ["attr", "newznab:attr", "torznab:attr"] {
        for bad in malformed {
            // Alone, as the only element, and beside a well-formed one.
            assert_eq!(attributes_read(key, bad), none, "{key} {bad}");
            assert_eq!(
                attributes_read(key, &format!("[{bad}]")),
                none,
                "{key} {bad}"
            );
            for pair in [format!("[{bad},{good}]"), format!("[{good},{bad}]")] {
                assert_eq!(attributes_read(key, &pair), kept, "{key} {pair}");
            }
        }
        assert_eq!(attributes_read(key, good), kept);
    }
}

#[test]
fn broken_json_inside_an_attribute_still_fails_the_page() {
    for attr in [
        r#"[{"@attributes":{"name":"size","value":tru}}]"#,
        r#"[{"@attributes":{"name":"size" "value":"1"}}]"#,
        r#"[{"@attributes":{"name":"size","value":"1"}]"#,
    ] {
        let body = format!(r#"{{"channel":{{"item":[{{"title":"Example.One","attr":{attr}}}]}}}}"#);
        assert_eq!(
            failure(&body).kind,
            IndexerSearchInvalidResponseKind::MalformedBody,
            "{attr}"
        );
    }
}

#[test]
fn a_json_failure_keeps_its_kind_and_shows_none_of_the_feed() {
    for (body, kind) in [
        (
            r#"{"channel":{"item":{"title":1917}}}"#,
            JsonErrorKind::Data,
        ),
        (
            r#"{"channel":{"item":{"title":"hunter2swordfish"x}}}"#,
            JsonErrorKind::Syntax,
        ),
    ] {
        let detail = failure(body).detail;
        let FeedFailureDetail::Json(error) = &detail else {
            panic!("{body}: {detail:?}");
        };
        assert_eq!(error.kind(), kind, "{body}");
        let shown = format!("{detail} {detail:?}");
        assert!(shown.starts_with("invalid Newznab JSON feed: "), "{shown}");
        assert!(!shown.contains("1917"), "{shown}");
        assert!(!shown.contains("swordfish"), "{shown}");
    }
}

#[test]
fn json_duplicate_keys_and_null_values_keep_their_outcomes() {
    assert!(matches!(
        failure(r#"{"channel":{},"channel":{}}"#).detail,
        FeedFailureDetail::Json(_)
    ));
    assert!(matches!(
        failure(r#"{"limits":{},"apilimits":{},"channel":{}}"#).detail,
        FeedFailureDetail::Json(_)
    ));
    assert!(matches!(
        failure(r#"{"channel":null}"#).detail,
        FeedFailureDetail::NullJsonChannel
    ));
    assert_eq!(page(r#"{"channel":{"item":null}}"#).item_count, 0);
}

#[test]
fn a_feed_past_the_feed_limit_is_refused_before_it_is_read() {
    let max = crate::codec::FEED_MAX_BYTES;
    assert_eq!(max, 50 * 1024 * 1024);
    // Valid documents in each format, padded with whitespace to one byte
    // past the limit: refused by size, not by their content.
    let item = "<item><title>Example.Result</title></item>";
    let mut xml = format!("<rss><channel>{item}</channel></rss>");
    xml.push_str(&" ".repeat(max + 1 - xml.len()));
    let mut json = r#"{"channel":{"item":[{"title":"Example.Result"}]}}"#.to_owned();
    json.push_str(&" ".repeat(max + 1 - json.len()));
    for body in [&xml, &json] {
        assert_eq!(body.len(), max + 1);
        let failure = failure(body);
        assert_eq!(
            failure.kind,
            IndexerSearchInvalidResponseKind::MalformedBody
        );
        assert!(
            matches!(
                failure.detail,
                FeedFailureDetail::TooLarge { bytes, max_bytes }
                    if bytes == max + 1 && max_bytes == max
            ),
            "{:?}",
            failure.detail
        );
    }
    // The same documents within the limit read as one result.
    xml.truncate(max);
    json.truncate(max);
    for body in [&xml, &json] {
        assert_eq!(page(body).results.len(), 1);
    }
}

/// An RSS page of `items` items, each with the fields and attributes a
/// Newznab result carries.
fn wide_xml_page(items: usize) -> String {
    let mut body = String::from(
        r#"<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/"><channel>"#,
    );
    for item in 0..items {
        body.push_str(&format!(
            "<item><title>Example.Result.{item}.1080p &amp; More</title><guid>release-{item}</guid>\
             <link>https://indexer.invalid/{item}</link><pubDate>Sun, 20 Dec 2026 10:00:00 +0000</pubDate>\
             <category>Movies &gt; HD</category>\
             <enclosure url=\"https://indexer.invalid/get/{item}\" length=\"1000\" type=\"application/x-nzb\"/>\
             <newznab:attr name=\"category\" value=\"2040\"/><newznab:attr name=\"size\" value=\"1000\"/>\
             <newznab:attr name=\"grabs\" value=\"{item}\"/><newznab:attr name=\"imdb\" value=\"1234567\"/></item>"
        ));
    }
    body.push_str("</channel></rss>");
    body
}

#[test]
fn xml_items_past_the_limit_are_counted_without_decoding_their_fields() {
    let small = wide_xml_page(100);
    let large = wide_xml_page(10_000);
    let measure = |body: &str, options: FeedOptions<'_>| {
        let before = crate::test_alloc::allocations();
        let parsed = parse_feed(body, options);
        (crate::test_alloc::allocations() - before, parsed)
    };

    let (small_allocations, small_parsed) = measure(&small, options(100));
    let (large_allocations, large_parsed) = measure(&large, options(100));
    let small_page = small_parsed.page.expect("complete small page");
    let large_page = large_parsed.page.expect("complete large page");

    // Every item is still read and counted, and the kept page is the same.
    assert_eq!(small_page.item_count, 100);
    assert_eq!(large_page.item_count, 10_000);
    assert_eq!(large_page.results.len(), 100);
    assert_eq!(
        serde_json::to_value(&large_page.results).expect("results encode"),
        serde_json::to_value(&small_page.results).expect("results encode")
    );
    // The 9,900 items past the limit cost less than one allocation each,
    // where decoding their text and attributes cost over a hundred.
    assert!(
        large_allocations - small_allocations < 9_900,
        "{large_allocations} allocations for 10,000 items against {small_allocations} for 100"
    );

    // A read that keeps the overflow still builds every release.
    let overflow = parse_feed(
        &large,
        FeedOptions {
            keep_overflow: true,
            ..options(100)
        },
    )
    .page
    .expect("complete page with overflow");
    assert_eq!(overflow.item_count, 10_000);
    assert_eq!(overflow.results.len(), 100);
    assert_eq!(overflow.overflow.len(), 9_900);
    assert_eq!(
        overflow.overflow[0].title,
        "Example.Result.100.1080p & More"
    );

    // A malformed item past the limit still fails the page.
    let mut broken = wide_xml_page(200);
    broken.insert_str(
        broken.len() - "</channel></rss>".len(),
        "<item><title>Cut</item>",
    );
    assert!(parse_feed(&broken, options(100)).page.is_err());
}

fn wide_json_page(items: usize) -> String {
    let items = (0..items)
        .map(|item| format!(r#"{{"title":"Example.Result.{item}","guid":"release-{item}"}}"#))
        .collect::<Vec<_>>()
        .join(",");
    format!(r#"{{"channel":{{"item":[{items}]}}}}"#)
}

/// Says stop at its `stop_at`th check, and counts the checks it was asked.
struct StopAtCheck {
    stop_at: usize,
    checks: std::cell::Cell<usize>,
}

impl StopAtCheck {
    fn new(stop_at: usize) -> Self {
        Self {
            stop_at,
            checks: std::cell::Cell::new(0),
        }
    }
}

impl ReadProbe for StopAtCheck {
    type Stop = usize;

    fn check(&self) -> Result<(), usize> {
        let checks = self.checks.get() + 1;
        self.checks.set(checks);
        if checks >= self.stop_at {
            Err(checks)
        } else {
            Ok(())
        }
    }
}

#[test]
fn a_read_is_asked_every_256_items_and_stops_when_told() {
    for body in [wide_xml_page(1_000), wide_json_page(1_000)] {
        // Asked after items 256, 512 and 768; never told to stop.
        let probe = StopAtCheck::new(usize::MAX);
        let parsed = parse_feed_probed(&body, options(100), &probe).expect("not stopped");
        assert_eq!(probe.checks.get(), 3);
        let page = parsed.page.expect("complete feed");
        assert_eq!(page.item_count, 1_000);
        assert_eq!(page.results.len(), 100);

        // Told to stop at the second check: the read ends there, past the
        // limit, with nothing kept.
        let probe = StopAtCheck::new(2);
        assert_eq!(
            parse_feed_probed(&body, options(100), &probe).map(|_| ()),
            Err(2)
        );
        assert_eq!(probe.checks.get(), 2);

        // Told before the limit is reached.
        let probe = StopAtCheck::new(1);
        assert_eq!(
            parse_feed_probed(&body, options(1_000), &probe).map(|_| ()),
            Err(1)
        );
    }

    // A page shorter than one interval is never asked.
    let probe = StopAtCheck::new(1);
    let parsed = parse_feed_probed(&wide_xml_page(255), options(100), &probe).expect("not asked");
    assert_eq!(parsed.page.expect("complete feed").item_count, 255);
    assert_eq!(probe.checks.get(), 0);
}

#[test]
fn a_stop_closure_ends_the_read_with_its_reason() {
    for reason in [ReadStop::Cancelled, ReadStop::DeadlinePassed] {
        let told = std::cell::Cell::new(false);
        let stop = || told.replace(true).then_some(reason);
        assert_eq!(
            parse_feed_probed(&wide_json_page(600), options(100), &StopWhen(&stop)).map(|_| ()),
            Err(reason)
        );
    }
}
