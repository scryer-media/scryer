use std::borrow::Cow;
use std::collections::BTreeMap;

use scryer_codec::json::{self, JsonErrorKind, Limits};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, PartialEq)]
struct Item {
    id: u64,
    name: String,
    tags: Vec<String>,
    score: Option<f64>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Borrowed<'a> {
    name: &'a str,
    #[serde(borrow)]
    note: Cow<'a, str>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct OnlyId {
    id: u64,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Nested {
    child: Option<Box<Nested>>,
}

#[derive(Debug, Serialize)]
struct Out<'a> {
    id: u32,
    name: &'a str,
    ratio: f64,
}

fn kind_of<T: std::fmt::Debug>(result: Result<T, json::JsonError>) -> JsonErrorKind {
    result.expect_err("decode should fail").kind()
}

fn nested_arrays(depth: usize) -> String {
    let mut text = "[".repeat(depth);
    text.push_str(&"]".repeat(depth));
    text
}

fn nested_objects(depth: usize) -> String {
    // depth levels of {"child": ... } with null at the bottom.
    let mut text = String::new();
    for _ in 0..depth {
        text.push_str(r#"{"child":"#);
    }
    text.push_str("null");
    text.push_str(&"}".repeat(depth));
    text
}

#[test]
fn typed_decode() {
    let item: Item =
        json::from_slice(br#"{"id":7,"name":"Alpha","tags":["a","b"],"score":1.5}"#).unwrap();
    assert_eq!(
        item,
        Item {
            id: 7,
            name: "Alpha".to_owned(),
            tags: vec!["a".to_owned(), "b".to_owned()],
            score: Some(1.5),
        }
    );
    let item: Item = json::from_str(r#"{"id":8,"name":"B","tags":[],"score":null}"#).unwrap();
    assert_eq!(item.score, None);
    assert_eq!(item.id, 8);
}

#[test]
fn borrowed_decode_points_into_the_input() {
    let input = br#"{"name":"plain","note":"no escapes"}"#.to_vec();
    let decoded: Borrowed<'_> = json::from_slice(&input).unwrap();
    assert_eq!(decoded.name, "plain");
    let range = input.as_ptr_range();
    assert!(range.contains(&decoded.name.as_ptr()));
    match &decoded.note {
        Cow::Borrowed(note) => assert!(range.contains(&note.as_ptr())),
        Cow::Owned(_) => panic!("unescaped string should be borrowed"),
    }

    // An escaped string cannot borrow; Cow owns the unescaped copy.
    let escaped: Borrowed<'_> = json::from_str(r#"{"name":"plain","note":"line\nbreak"}"#).unwrap();
    assert_eq!(escaped.note, "line\nbreak");
    assert!(matches!(escaped.note, Cow::Owned(_)));
}

#[test]
fn unknown_fields_are_skipped() {
    let decoded: OnlyId =
        json::from_slice(br#"{"extra":{"deep":[1,2,{"x":null}]},"id":3,"more":"x"}"#).unwrap();
    assert_eq!(decoded, OnlyId { id: 3 });
}

#[test]
fn syntax_error_has_position() {
    let error = json::from_str::<Item>("{\n  \"id\": 1,\n  \"name\" \"x\"\n}").unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::Syntax);
    assert_eq!(error.line(), Some(3));
    assert!(error.column().is_some());
}

#[test]
fn trailing_garbage_is_syntax() {
    assert_eq!(
        kind_of(json::from_str::<OnlyId>(r#"{"id":1} x"#)),
        JsonErrorKind::Syntax
    );
    assert_eq!(
        kind_of(json::from_str::<OnlyId>(r#"{"id":1}{}"#)),
        JsonErrorKind::Syntax
    );
    // Trailing whitespace is fine.
    assert_eq!(
        json::from_str::<OnlyId>("{\"id\":1} \n\t").unwrap(),
        OnlyId { id: 1 }
    );
}

#[test]
fn truncated_input_is_unexpected_end() {
    assert_eq!(
        kind_of(json::from_str::<OnlyId>(r#"{"id":1"#)),
        JsonErrorKind::UnexpectedEnd
    );
    assert_eq!(
        kind_of(json::from_str::<Vec<u64>>("[1,2")),
        JsonErrorKind::UnexpectedEnd
    );
    assert_eq!(
        kind_of(json::from_str::<OnlyId>("")),
        JsonErrorKind::UnexpectedEnd
    );
}

#[test]
fn shape_mismatch_is_data() {
    assert_eq!(
        kind_of(json::from_str::<OnlyId>(r#"{"id":"seven"}"#)),
        JsonErrorKind::Data
    );
    assert_eq!(
        kind_of(json::from_str::<OnlyId>(r#"{}"#)),
        JsonErrorKind::Data
    );
    assert_eq!(kind_of(json::from_str::<u8>("256")), JsonErrorKind::Data);
}

#[test]
fn duplicate_keys() {
    // A struct refuses a duplicated field.
    assert_eq!(
        kind_of(json::from_str::<OnlyId>(r#"{"id":1,"id":2}"#)),
        JsonErrorKind::Data
    );
    assert_eq!(
        kind_of(json::legacy::from_str::<OnlyId>(r#"{"id":1,"id":2}"#)),
        JsonErrorKind::Data
    );
    // A map keeps the last value, same as serde_json.
    let map: BTreeMap<String, u8> = json::from_str(r#"{"a":1,"a":2}"#).unwrap();
    assert_eq!(map.get("a"), Some(&2));
    let map: BTreeMap<String, u8> = json::legacy::from_str(r#"{"a":1,"a":2}"#).unwrap();
    assert_eq!(map.get("a"), Some(&2));
}

#[test]
fn key_order_does_not_matter() {
    let a: Item = json::from_str(r#"{"id":1,"name":"n","tags":[],"score":2.0}"#).unwrap();
    let b: Item = json::from_str(r#"{"score":2.0,"tags":[],"name":"n","id":1}"#).unwrap();
    assert_eq!(a, b);
}

#[test]
fn floats() {
    assert_eq!(
        json::from_str::<f64>("0.30000000000000004").unwrap(),
        0.1 + 0.2
    );
    assert_eq!(
        json::from_str::<f64>("1.7976931348623157e308").unwrap(),
        f64::MAX
    );
    assert_eq!(json::from_str::<f64>("5e-324").unwrap(), 5e-324);
    assert_eq!(json::from_str::<f64>("5e-324").unwrap().to_bits(), 1);
    assert_eq!(
        json::from_str::<u64>("18446744073709551615").unwrap(),
        u64::MAX
    );
    assert_eq!(
        kind_of(json::from_str::<u64>("18446744073709551616")),
        JsonErrorKind::Data
    );
    // Round trip keeps every bit.
    for value in [0.1 + 0.2, f64::MAX, 5e-324, 1e300, -2.5e-10] {
        let text = json::to_string(&value).unwrap();
        assert_eq!(
            json::from_str::<f64>(&text).unwrap().to_bits(),
            value.to_bits()
        );
    }
}

#[test]
fn negative_zero_decodes_as_positive_zero() {
    let value: f64 = json::from_str("-0.0").unwrap();
    assert_eq!(value, 0.0);
    assert!(value.is_sign_positive(), "sonic-rs decodes -0.0 as +0.0");
    // The legacy path keeps the sign.
    let legacy: f64 = json::legacy::from_str("-0.0").unwrap();
    assert!(legacy.is_sign_negative());
}

#[test]
fn invalid_utf8_in_a_decoded_string() {
    let input = b"{\"id\":1,\"name\":\"a\xff\",\"tags\":[],\"score\":null}";
    let error = json::from_slice::<Item>(input).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::InvalidUtf8);
    assert_eq!(error.offset(), Some(17));
    // serde_json cannot tell invalid UTF-8 apart from other string errors.
    assert_eq!(
        kind_of(json::legacy::from_slice::<Item>(input)),
        JsonErrorKind::Syntax
    );
}

#[test]
fn invalid_utf8_in_a_skipped_field() {
    let input = b"{\"skipped\":\"a\xff\",\"id\":4}";
    // Default path: rejected even though the field is skipped.
    let error = json::from_slice::<OnlyId>(input).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::InvalidUtf8);
    assert_eq!(error.offset(), Some(13));
    // Legacy path: accepted, which is why it exists.
    assert_eq!(
        json::legacy::from_slice::<OnlyId>(input).unwrap(),
        OnlyId { id: 4 }
    );
}

#[test]
fn size_limit_is_checked_before_parsing() {
    let limits = Limits::DEFAULT.with_max_bytes(8).with_max_depth(16);
    // Not even valid JSON: the size check fires first.
    let error = json::from_slice_bounded::<OnlyId>(b"{{{{{{{{{{", limits).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooLarge);
    assert_eq!(error.limit(), Some(8));
    assert_eq!(error.actual(), Some(10));
    assert_eq!(
        kind_of(json::from_str_bounded::<OnlyId>("{\"id\": 10}", limits)),
        JsonErrorKind::TooLarge
    );
    assert_eq!(
        kind_of(json::legacy::from_slice_bounded::<OnlyId>(
            b"{\"id\": 10}",
            limits
        )),
        JsonErrorKind::TooLarge
    );
    // At the limit is fine.
    assert_eq!(
        json::from_str_bounded::<OnlyId>("{\"id\":1}", limits).unwrap(),
        OnlyId { id: 1 }
    );
}

#[test]
fn depth_limit_on_typed_decode() {
    let limits = Limits::DEFAULT.with_max_bytes(1 << 20).with_max_depth(4);
    let ok: Nested = json::from_str_bounded(&nested_objects(4), limits).unwrap();
    assert!(ok.child.is_some());
    let error = json::from_str_bounded::<Nested>(&nested_objects(5), limits).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
    assert_eq!(error.limit(), Some(4));

    assert!(json::from_str_bounded::<serde_json::Value>(&nested_arrays(4), limits).is_ok());
    assert_eq!(
        kind_of(json::from_str_bounded::<serde_json::Value>(
            &nested_arrays(5),
            limits
        )),
        JsonErrorKind::TooDeep
    );
    assert_eq!(
        kind_of(json::legacy::from_str_bounded::<serde_json::Value>(
            &nested_arrays(5),
            limits
        )),
        JsonErrorKind::TooDeep
    );
}

#[test]
fn default_depth_limit() {
    assert!(json::from_str::<serde_json::Value>(&nested_arrays(128)).is_ok());
    let error = json::from_str::<serde_json::Value>(&nested_arrays(129)).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
    assert_eq!(error.limit(), Some(128));
    // Far past both parsers' own caps: still our kind, not a syntax error.
    assert_eq!(
        kind_of(json::from_str::<serde_json::Value>(&nested_arrays(10_000))),
        JsonErrorKind::TooDeep
    );
    assert_eq!(
        kind_of(json::legacy::from_str::<serde_json::Value>(&nested_arrays(
            10_000
        ))),
        JsonErrorKind::TooDeep
    );
    // The legacy path is capped one below serde_json's own 127.
    assert!(json::legacy::from_str::<serde_json::Value>(&nested_arrays(126)).is_ok());
    let error = json::legacy::from_str::<serde_json::Value>(&nested_arrays(127)).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
    assert_eq!(error.limit(), Some(126));
    // A requested bound above sonic-rs's own cap is held below it.
    let wide = Limits::DEFAULT
        .with_max_bytes(1 << 20)
        .with_max_depth(10_000);
    assert!(json::from_str_bounded::<serde_json::Value>(&nested_arrays(253), wide).is_ok());
    let error = json::from_str_bounded::<serde_json::Value>(&nested_arrays(254), wide).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
    assert_eq!(error.limit(), Some(253));
}

#[test]
fn skipped_values_are_not_depth_counted() {
    let limits = Limits::DEFAULT.with_max_bytes(1 << 20).with_max_depth(2);
    let input = format!(r#"{{"ignored":{},"id":9}}"#, nested_arrays(200));
    assert_eq!(
        json::from_str_bounded::<OnlyId>(&input, limits).unwrap(),
        OnlyId { id: 9 }
    );
}

#[test]
fn serialize() {
    let out = Out {
        id: 3,
        name: "a\"b",
        ratio: 0.5,
    };
    assert_eq!(
        json::to_string(&out).unwrap(),
        r#"{"id":3,"name":"a\"b","ratio":0.5}"#
    );
    assert_eq!(
        json::to_vec(&out).unwrap(),
        br#"{"id":3,"name":"a\"b","ratio":0.5}"#.to_vec()
    );
    let mut sink = Vec::new();
    json::to_writer(&mut sink, &out).unwrap();
    assert_eq!(sink, br#"{"id":3,"name":"a\"b","ratio":0.5}"#.to_vec());
    // Slices and str work unsized.
    assert_eq!(json::to_string("x").unwrap(), r#""x""#);
    assert_eq!(json::to_string(&[1u8, 2][..]).unwrap(), "[1,2]");
}

#[test]
fn writer_failure_is_io() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("closed"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let error = json::to_writer(
        Broken,
        &Out {
            id: 1,
            name: "x",
            ratio: 1.0,
        },
    )
    .unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::Io);
}

#[test]
fn errors_display_and_source() {
    let error = json::from_str::<OnlyId>(r#"{"id":"x"}"#).unwrap_err();
    // The parser's own error quotes the input, so it is never a source.
    assert!(std::error::Error::source(&error).is_none());
    assert!(error.cause().is_some());
    assert!(!error.to_string().is_empty());
}

/// An externally tagged enum, nested through its newtype variant.
#[derive(Debug, Deserialize, PartialEq)]
enum Chain {
    End,
    Link(Box<Chain>),
    Pair(Box<Chain>, u8),
    Named { next: Box<Chain> },
}

fn chain(levels: usize, open: &str, close: &str) -> String {
    format!("{}\"End\"{}", open.repeat(levels), close.repeat(levels))
}

#[test]
fn enum_variants_with_content_count_as_a_level() {
    let limits = Limits::DEFAULT.with_max_bytes(1 << 20).with_max_depth(4);
    for (open, close, fits) in [
        (r#"{"Link":"#, "}", 4),
        // The tuple variant's array is a level of its own, so each link is two.
        (r#"{"Pair":["#, ",1]}", 2),
        // So is the struct variant's object.
        (r#"{"Named":{"next":"#, "}}", 2),
    ] {
        let ok = json::from_str_bounded::<Chain>(&chain(fits, open, close), limits);
        assert!(ok.is_ok(), "{open}: {ok:?}");
        let error =
            json::from_str_bounded::<Chain>(&chain(fits + 1, open, close), limits).unwrap_err();
        assert_eq!(error.kind(), JsonErrorKind::TooDeep, "{open}");
        assert_eq!(error.limit(), Some(4), "{open}");
    }
    // A unit variant is a string, not a level.
    assert_eq!(
        json::from_str_bounded::<Chain>(r#""End""#, limits.with_max_depth(1)).unwrap(),
        Chain::End
    );
}
