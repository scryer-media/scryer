//! Pretty output, byte for byte against checked-in files and `serde_json`.
// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;

use scryer_codec::json;
use serde::Serialize;

#[derive(Serialize)]
struct Settings<'a> {
    name: &'a str,
    enabled: bool,
    retries: u8,
    ratio: f64,
    missing: Option<u8>,
    tags: Vec<&'a str>,
    empty_list: Vec<u8>,
    empty_map: BTreeMap<String, u8>,
    nested: Vec<Inner>,
    by_id: BTreeMap<u32, Inner>,
    choices: Vec<Choice>,
    unit: (),
}

#[derive(Serialize)]
struct Inner {
    id: i64,
    children: Vec<Vec<u8>>,
    meta: BTreeMap<&'static str, Vec<u8>>,
}

#[derive(Serialize)]
enum Choice {
    Unit,
    Newtype(u8),
    Tuple(u8, &'static str),
    Struct { x: u8, y: Vec<u8> },
}

fn settings() -> Settings<'static> {
    let inner = |id| Inner {
        id,
        children: vec![vec![], vec![1, 2]],
        meta: BTreeMap::from([("a", vec![]), ("b", vec![3])]),
    };
    Settings {
        name: "Library \"Main\"",
        enabled: true,
        retries: 3,
        ratio: 0.75,
        missing: None,
        tags: vec!["4k", "hdr"],
        empty_list: vec![],
        empty_map: BTreeMap::new(),
        nested: vec![inner(i64::MIN)],
        by_id: BTreeMap::from([(7, inner(7)), (10, inner(i64::MAX))]),
        choices: vec![
            Choice::Unit,
            Choice::Newtype(1),
            Choice::Tuple(2, "t"),
            Choice::Struct { x: 3, y: vec![] },
        ],
        unit: (),
    }
}

fn escapes() -> Vec<&'static str> {
    vec![
        "quote \" backslash \\ slash /",
        "tab\t newline\n return\r backspace\u{8} formfeed\u{c}",
        "control \u{1} \u{1f} delete \u{7f}",
        "line separator \u{2028} paragraph \u{2029}",
        "accents é ü, CJK 字幕, emoji 🎬",
        "",
    ]
}

fn floats() -> Vec<f64> {
    vec![
        0.0,
        -0.0,
        0.1,
        0.5,
        3.0,
        -2.5e-10,
        1e-7,
        1e15,
        1e16,
        1e20,
        123_456_789.0,
        0.1 + 0.2,
        5e-324,
        f64::MAX,
        f64::MIN_POSITIVE,
    ]
}

fn integers() -> (i64, i64, u64, u8) {
    (i64::MIN, -1, u64::MAX, 0)
}

/// Checks every pretty writer against the checked-in file and against
/// `serde_json`'s own pretty printer.
fn check<T: Serialize>(value: &T, expected: &str) {
    let text = json::to_string_pretty(value).unwrap();
    assert_eq!(text, expected);
    assert_eq!(json::to_vec_pretty(value).unwrap(), expected.as_bytes());
    let mut written = Vec::new();
    json::to_writer_pretty(&mut written, value).unwrap();
    assert_eq!(written, expected.as_bytes());
    assert_eq!(serde_json::to_string_pretty(value).unwrap(), expected);
}

#[test]
fn nested_containers_and_empty_ones() {
    check(&settings(), include_str!("fixtures/pretty/settings.json"));
}

#[test]
fn escapes_match() {
    check(&escapes(), include_str!("fixtures/pretty/escapes.json"));
}

#[test]
fn floats_match() {
    check(&floats(), include_str!("fixtures/pretty/floats.json"));
}

#[test]
fn integers_match() {
    check(&integers(), include_str!("fixtures/pretty/integers.json"));
}

#[test]
fn top_level_scalars_and_empty_containers() {
    check(&"x", "\"x\"");
    check(&1.5, "1.5");
    check(&Option::<u8>::None, "null");
    check(&Vec::<u8>::new(), "[]");
    check(&BTreeMap::<String, u8>::new(), "{}");
    check(&vec![Vec::<u8>::new()], "[\n  []\n]");
}
