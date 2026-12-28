//! The tolerant decode for plugin replies: what it accepts and reads, for
//! valid UTF-8 (read by `sonic-rs`) and for invalid UTF-8 (read by
//! `serde_json`).

use std::collections::BTreeMap;
use std::fmt::Debug;

use scryer_codec::json::{JsonCause, JsonError, JsonErrorKind, Limits, legacy};
use serde::Deserialize;
use serde::de::{DeserializeOwned, DeserializeSeed, Deserializer, SeqAccess, Visitor};

/// A reply whose `value` is what a test is about.
#[derive(Debug, Deserialize)]
struct Holder<T> {
    value: T,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Release {
    title: String,
    size: Option<i64>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Ok(Vec<Release>),
    Err { code: String },
    Idle,
}

fn valid(value: &str) -> Vec<u8> {
    format!(r#"{{"ignored":"x","value":{value}}}"#).into_bytes()
}

/// The same reply with an invalid byte in the ignored field.
fn invalid(value: &str) -> Vec<u8> {
    let mut reply = valid(value);
    let at = reply.iter().position(|byte| *byte == b'x').unwrap();
    reply[at] = 0xff;
    assert!(std::str::from_utf8(&reply).is_err());
    reply
}

fn read<T: DeserializeOwned>(reply: &[u8]) -> Result<T, JsonError> {
    legacy::from_slice::<Holder<T>>(reply).map(|holder| holder.value)
}

/// `value` decodes to `want` whichever parser reads the reply.
#[track_caller]
fn both<T: DeserializeOwned + Debug + PartialEq>(value: &str, want: T) {
    assert_eq!(read::<T>(&valid(value)).unwrap(), want, "valid: {value}");
    assert_eq!(
        read::<T>(&invalid(value)).unwrap(),
        want,
        "invalid: {value}"
    );
}

/// `value` is refused whichever parser reads the reply.
#[track_caller]
fn neither<T: DeserializeOwned + Debug>(value: &str) {
    assert!(read::<T>(&valid(value)).is_err(), "valid: {value}");
    assert!(read::<T>(&invalid(value)).is_err(), "invalid: {value}");
}

#[test]
fn invalid_utf8_in_an_ignored_field_decodes() {
    let reply =
        b"{\"value\":{\"title\":\"Alpha\",\"note\":\"\xff\xfe\",\"size\":7},\"more\":[\"\xc3\"]}";
    let release: Release = read(reply).unwrap();
    assert_eq!(
        release,
        Release {
            title: "Alpha".to_owned(),
            size: Some(7),
        }
    );
}

#[test]
fn invalid_utf8_in_a_read_field_is_a_syntax_error() {
    let error = read::<Release>(b"{\"value\":{\"title\":\"\xff\",\"size\":7}}").unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::Syntax);
    // In a field name too: the target compares every name it reads.
    let error = read::<Release>(b"{\"value\":{\"\xff\":1,\"title\":\"a\"}}").unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::Syntax);
}

#[test]
fn shapes_read_the_same_from_both() {
    both(
        r#"{"ok":[{"title":"A","size":1},{"size":null,"title":"B"},{"title":"C"}]}"#,
        Outcome::Ok(vec![
            Release {
                title: "A".to_owned(),
                size: Some(1),
            },
            Release {
                title: "B".to_owned(),
                size: None,
            },
            Release {
                title: "C".to_owned(),
                size: None,
            },
        ]),
    );
    both(
        r#"{"err":{"code":"rate_limited"}}"#,
        Outcome::Err {
            code: "rate_limited".to_owned(),
        },
    );
    both(r#""idle""#, Outcome::Idle);
    neither::<Outcome>(r#"{"other":1}"#);
    neither::<Release>(r#"{"size":1}"#);
}

#[test]
fn a_repeated_key_reads_the_same_from_both() {
    // A map keeps the last value; a struct refuses the second.
    both(
        r#"{"a":1,"b":2,"a":3}"#,
        BTreeMap::from([("a".to_owned(), 3), ("b".to_owned(), 2)]),
    );
    both(
        r#"{"a":1,"b":2,"a":3}"#,
        serde_json::json!({"a": 3, "b": 2}),
    );
    // A field the target skips may repeat.
    both(
        r#"{"title":"A","skip":1,"skip":2}"#,
        Release {
            title: "A".to_owned(),
            size: None,
        },
    );
    for reply in [
        valid(r#"{"title":"A","title":"B"}"#),
        invalid(r#"{"title":"A","title":"B"}"#),
    ] {
        let error = read::<Release>(&reply).unwrap_err();
        assert_eq!(error.kind(), JsonErrorKind::Data, "{error}");
        let Some(JsonCause::RepeatedField(name)) = error.cause() else {
            panic!("expected a repeated field, got {:?}", error.cause());
        };
        assert_eq!(name.as_str(), "title");
    }
}

#[test]
fn numbers_read_the_same_from_both() {
    both("9223372036854775807", i64::MAX);
    both("-9223372036854775808", i64::MIN);
    both("18446744073709551615", u64::MAX);
    neither::<u64>("18446744073709551616");
    neither::<i64>("-9223372036854775809");
    neither::<i64>("1.0");
    neither::<i64>("1e2");
    neither::<i64>("-0");
    neither::<u8>("256");

    both("18446744073709551616", 18_446_744_073_709_551_616.0_f64);
    both("-9223372036854775809", -9_223_372_036_854_775_809.0_f64);
    both("1", 1.0_f64);
    both("1E+2", 100.0_f64);
    both("0.30000000000000004", 0.1_f64 + 0.2);
    both("5e-324", f64::from_bits(1));
    both("1e-400", 0.0_f64);
    both("1.7976931348623157e308", f64::MAX);
    // Just above the middle of two neighbours, so it rounds up.
    both("17005001.000000000000130", 17_005_002.0_f32);
    neither::<f64>("1e400");

    both(
        "[1,-1,1.5,18446744073709551615,18446744073709551616]",
        serde_json::json!([
            1,
            -1,
            1.5,
            18_446_744_073_709_551_615_u64,
            18_446_744_073_709_551_616.0
        ]),
    );
    for malformed in ["01", "1.", ".5", "+1", "-", "1e", "NaN", "Infinity"] {
        neither::<f64>(malformed);
    }
    // Out of range is no fault where the number is skipped.
    both(
        r#"{"title":"A","skip":1e400}"#,
        Release {
            title: "A".to_owned(),
            size: None,
        },
    );
}

#[test]
fn strings_read_the_same_from_both() {
    both(
        r#""a\"\\\/\b\f\n\r\t""#,
        "a\"\\/\u{8}\u{c}\n\r\t".to_owned(),
    );
    both(r#""\u00e9\ud83d\ude00\u0000""#, "é😀\0".to_owned());
    both("\"é😀\u{7f}\"", "é😀\u{7f}".to_owned());
    for refused in [
        r#""\ud800""#,
        r#""\udc00""#,
        r#""\ud800\u0041""#,
        r#""\u12g4""#,
        r#""\x""#,
        "\"a\nb\"",
        "\"open",
    ] {
        neither::<String>(refused);
    }
    // A lone surrogate is refused only where the string is read; a control
    // character or an unknown escape is refused everywhere.
    let kept = Release {
        title: "A".to_owned(),
        size: None,
    };
    both(r#"{"title":"A","skip":"\ud800"}"#, kept);
    neither::<Release>("{\"title\":\"A\",\"skip\":\"a\nb\"}");
    neither::<Release>(r#"{"title":"A","skip":"\x"}"#);
}

/// The two places the parsers differ, held so that a parser release that
/// changes either is seen.
#[test]
fn where_the_parsers_differ() {
    // `sonic-rs` drops the sign of a negative zero.
    for zero in ["-0.0", "-0"] {
        assert_eq!(
            read::<f64>(&valid(zero)).unwrap().to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            read::<f64>(&invalid(zero)).unwrap().to_bits(),
            (-0.0_f64).to_bits()
        );
    }
    // `sonic-rs` does not check the digits of a skipped `\u` escape.
    let malformed = r#"{"title":"A","skip":"\u12g4"}"#;
    assert_eq!(read::<Release>(&valid(malformed)).unwrap().title, "A");
    let error = read::<Release>(&invalid(malformed)).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::Syntax);
}

#[test]
fn malformed_documents_are_refused_by_both() {
    for reply in [
        &b""[..],
        b"{",
        b"{\"value\":1",
        b"{\"value\":1,}",
        b"{\"value\":1}{}",
        b"\xef\xbb\xbf{\"value\":1}",
        b"{\"value\":1}\xff",
        b"{\"ignored\":\"\xff\",\"value\":1} x",
        b"{\"ignored\":\"\xff\",\"value\":1",
    ] {
        assert!(read::<i64>(reply).is_err(), "{reply:?}");
    }
}

fn nested(depth: usize) -> String {
    format!("{}{}", "[".repeat(depth), "]".repeat(depth))
}

fn depth_of(mut value: &serde_json::Value) -> usize {
    let mut depth = 0;
    while let Some(items) = value.as_array() {
        depth += 1;
        match items.first() {
            Some(first) => value = first,
            None => break,
        }
    }
    depth
}

#[test]
fn a_valid_reply_nests_as_deep_as_the_strict_decode_allows() {
    let wide = Limits::DEFAULT.with_max_depth(10_000);
    let decode = |depth, limits| {
        legacy::from_slice_bounded::<serde_json::Value>(nested(depth).as_bytes(), limits)
    };
    for depth in [126, 127, 128] {
        assert_eq!(depth_of(&decode(depth, Limits::DEFAULT).unwrap()), depth);
    }
    let error = decode(129, Limits::DEFAULT).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
    assert_eq!(error.limit(), Some(128));

    // `serde_json` stops at 127, so these also show which parser read them.
    for depth in 127..=253 {
        assert_eq!(depth_of(&decode(depth, wide).unwrap()), depth);
    }
    let error = decode(254, wide).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
    assert_eq!(error.limit(), Some(253));
}

#[test]
fn an_invalid_reply_nests_as_deep_as_serde_json_allows() {
    // The object around `value` is the first level.
    let value: serde_json::Value = read(&invalid(&nested(125))).unwrap();
    assert_eq!(depth_of(&value), 125);
    let error = read::<serde_json::Value>(&invalid(&nested(126))).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
    assert_eq!(error.limit(), Some(126));
}

#[test]
fn borrowed_text_points_into_the_reply() {
    #[derive(Deserialize)]
    struct Title<'a> {
        title: &'a str,
    }
    for reply in [
        br#"{"skip":"x","title":"Alpha"}"#.to_vec(),
        b"{\"skip\":\"\xff\",\"title\":\"Alpha\"}".to_vec(),
    ] {
        let title: Title<'_> = legacy::from_slice(&reply).unwrap();
        assert_eq!(title.title, "Alpha");
        assert!(reply.as_ptr_range().contains(&title.title.as_ptr()));
    }
}

#[test]
fn an_error_never_repeats_the_reply() {
    let secret = "hunter2-secret";
    let read_as_number = format!("\"{secret}\"");
    let broken = format!("{{\"{secret}\" {secret}");
    for value in [&read_as_number, &broken] {
        for reply in [valid(value), invalid(value)] {
            let error = read::<u64>(&reply).unwrap_err();
            assert!(!error.to_string().contains(secret), "{error}");
            assert!(!format!("{error:?}").contains(secret), "{error:?}");
        }
    }
}

/// Reads a list of releases and keeps the titles alone.
struct Titles;

impl<'de> DeserializeSeed<'de> for Titles {
    type Value = Vec<String>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for Titles {
    type Value = Vec<String>;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a list of releases")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut titles = Vec::new();
        while let Some(release) = seq.next_element::<Release>()? {
            titles.push(release.title);
        }
        Ok(titles)
    }
}

#[test]
fn a_seed_reads_what_the_tolerant_decode_reads() {
    let valid: &[u8] = br#"[{"title":"One","other":"x"},{"title":"Two","size":2}]"#;
    let invalid: &[u8] = b"[{\"title\":\"One\",\"other\":\"\xff\"},{\"title\":\"Two\",\"size\":2}]";
    for reply in [valid, invalid] {
        assert_eq!(
            legacy::from_slice_seed(reply, Titles).unwrap(),
            ["One", "Two"]
        );
    }
    let trailing: &[u8] = br#"[{"title":"One"}] x"#;
    let unread: &[u8] = b"[{\"title\":\"\xff\"}]";
    for reply in [trailing, unread] {
        assert!(legacy::from_slice_seed(reply, Titles).is_err());
    }
}
