//! The exact bytes the codec writes for the shapes Scryer stores. Readers of
//! stored JSON decode it, so these pin what a reader can see: numbers,
//! escapes and the layout of maps, options and enums. A positive exponent
//! carries a `+` (`1e+20`); serde_json, which wrote stored JSON before,
//! writes `1e20`. Both decode to the same value.

use std::collections::BTreeMap;

use serde::Serialize;

fn encoded<T: Serialize + ?Sized>(value: &T) -> String {
    scryer_codec::json::to_string(value).expect("encodes")
}

#[test]
fn floats_are_written_shortest_round_trip() {
    let cases: &[(f64, &str)] = &[
        (1.0, "1.0"),
        (0.1, "0.1"),
        (-2.5, "-2.5"),
        (1e20, "1e+20"),
        (1.5e-7, "1.5e-7"),
        (123456789.125, "123456789.125"),
        (f64::MAX, "1.7976931348623157e+308"),
        (f64::MIN_POSITIVE, "2.2250738585072014e-308"),
        (-0.0, "-0.0"),
        (f64::NAN, "null"),
        (f64::INFINITY, "null"),
    ];
    let wrong: Vec<_> = cases
        .iter()
        .map(|(value, expected)| (value, encoded(value), *expected))
        .filter(|(_, got, expected)| got != expected)
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert_eq!(encoded(&0.5f32), "0.5");
}

#[test]
fn integers_are_written_in_full() {
    assert_eq!(encoded(&u64::MAX), "18446744073709551615");
    assert_eq!(encoded(&i64::MIN), "-9223372036854775808");
    assert_eq!(encoded(&0u8), "0");
    assert_eq!(encoded(&-1i32), "-1");
}

#[test]
fn strings_escape_only_what_json_requires() {
    let cases: &[(&str, &str)] = &[
        ("plain", r#""plain""#),
        ("caf\u{e9} \u{1F600}", "\"caf\u{e9} \u{1F600}\""),
        ("quote \" back \\ slash", r#""quote \" back \\ slash""#),
        ("line\nfeed\ttab\rcr", r#""line\nfeed\ttab\rcr""#),
        ("\u{8}\u{c}", r#""\b\f""#),
        ("\u{1}\u{1f}\u{7f}", "\"\\u0001\\u001f\u{7f}\""),
        ("</script>/", r#""</script>/""#),
        ("\u{2028}\u{2029}", "\"\u{2028}\u{2029}\""),
    ];
    let wrong: Vec<_> = cases
        .iter()
        .map(|(value, expected)| (value, encoded(value), *expected))
        .filter(|(_, got, expected)| got != expected)
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Plain {
    Unit,
    Newtype(u32),
    Tuple(u8, u8),
    Struct { a: Option<u8> },
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Tagged {
    Movie { id: i64 },
    Series { id: i64, seasons: Vec<i32> },
}

#[derive(Serialize)]
struct Record<'a> {
    name: &'a str,
    absent: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    skipped: Option<u8>,
    nested: Option<Vec<u8>>,
    map: BTreeMap<&'a str, f64>,
}

#[test]
fn records_maps_options_and_enums_keep_their_layout() {
    let mut map = BTreeMap::new();
    map.insert("b", 2.0);
    map.insert("a", 0.25);
    let record = Record {
        name: "example",
        absent: None,
        skipped: None,
        nested: Some(vec![1, 2]),
        map,
    };
    assert_eq!(
        encoded(&record),
        r#"{"name":"example","absent":null,"nested":[1,2],"map":{"a":0.25,"b":2.0}}"#
    );
    assert_eq!(encoded(&Plain::Unit), r#""unit""#);
    assert_eq!(encoded(&Plain::Newtype(7)), r#"{"newtype":7}"#);
    assert_eq!(encoded(&Plain::Tuple(1, 2)), r#"{"tuple":[1,2]}"#);
    assert_eq!(
        encoded(&Plain::Struct { a: None }),
        r#"{"struct":{"a":null}}"#
    );
    assert_eq!(
        encoded(&Tagged::Movie { id: 1 }),
        r#"{"kind":"movie","id":1}"#
    );
    assert_eq!(
        encoded(&Tagged::Series {
            id: 2,
            seasons: vec![1]
        }),
        r#"{"kind":"series","id":2,"seasons":[1]}"#
    );
    let empty: Vec<u8> = Vec::new();
    assert_eq!(encoded(&empty), "[]");
    assert_eq!(encoded(&BTreeMap::<String, u8>::new()), "{}");
    assert_eq!(encoded(&(1, "two", None::<u8>)), r#"[1,"two",null]"#);
}

#[test]
fn json_values_write_like_records() {
    let value = serde_json::json!({"z": [1.0, 1e20, "\u{e9}"], "a": null, "n": -0.0});
    assert_eq!(
        encoded(&value),
        r#"{"z":[1.0,1e+20,"é"],"a":null,"n":-0.0}"#
    );
}
