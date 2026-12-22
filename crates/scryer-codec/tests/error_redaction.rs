//! No error holds any part of the input: not in `Display`, not in `Debug`,
//! not anywhere in its source chain. And each says what was wrong without it.

// The parsers' own errors are read to show that each case would leak.
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::error::Error;
use std::io;
use std::num::NonZeroU8;

use quick_xml::events::Event;
use scryer_codec::json::lenient::{Array, OptionalObject, Scalar};
use scryer_codec::json::{
    self, ExpectedValue, FoundValue, JsonCause, JsonError, JsonErrorKind, Limits, array_items,
    array_items_at,
};
use scryer_codec::xml::{self, XmlCause, XmlError};
use serde::{Deserialize, Serialize};

/// Stands for a password in the input. The parsers quote a few bytes around
/// a fault, so any piece of it counts as a leak.
const SECRET: &str = "hunter2swordfish";
const PIECE: usize = 4;

fn assert_no_secret(what: &str, text: &str) {
    for piece in SECRET.as_bytes().windows(PIECE) {
        let piece = std::str::from_utf8(piece).unwrap();
        assert!(
            !text.contains(piece),
            "{what} holds part of the input: {text}"
        );
    }
}

fn assert_clean(case: &str, error: &(dyn Error + 'static)) {
    let mut link = Some(error);
    while let Some(error) = link {
        assert_no_secret(&format!("{case}: Display"), &error.to_string());
        assert_no_secret(&format!("{case}: Debug"), &format!("{error:?}"));
        assert_no_secret(&format!("{case}: pretty Debug"), &format!("{error:#?}"));
        link = error.source();
    }
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Login {
    password: String,
    #[serde(default)]
    port: u16,
    #[serde(default)]
    mode: Option<Mode>,
    #[serde(default)]
    checked: Option<Checked>,
}

#[derive(Debug, Deserialize)]
enum Mode {
    Plain,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Closed {
    port: Option<u16>,
}

/// A type whose own message quotes the value it refuses.
#[derive(Debug)]
struct Checked;

impl<'de> Deserialize<'de> for Checked {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Err(serde::de::Error::custom(format!("refused {value}")))
    }
}

/// Whether the parsers' own words for a fault, or its source chain, hold
/// part of the input. A case neither parser leaks proves nothing here.
fn quotes_input(error: &(dyn Error + 'static)) -> bool {
    let mut link = Some(error);
    while let Some(error) = link {
        let text = error.to_string();
        if SECRET
            .as_bytes()
            .windows(PIECE)
            .any(|piece| text.contains(std::str::from_utf8(piece).unwrap()))
        {
            return true;
        }
        link = error.source();
    }
    false
}

/// Documents no `Login` can be read from, each with the secret among the
/// bytes around the fault, which `sonic-rs` quotes.
fn logins_quoted_around_the_fault() -> Vec<String> {
    vec![
        // Beside a syntax fault, before it and after it.
        format!(r#"{{"password":"{SECRET}"x}}"#),
        format!(r#"{{"password":x{SECRET}}}"#),
        format!("{{\"password\":\"{SECRET}\n\"}}"),
        format!(r#"{{"password":"{SECRET}\q"}}"#),
        format!(r#"{{"{SECRET}" 1}}"#),
        // Just after the start of a value of the wrong type.
        format!(r#"{{"password":["{SECRET}"]}}"#),
        // Cut off inside it and after it.
        format!(r#"{{"password":"{SECRET}"#),
        format!(r#"{{"password":"{SECRET}","#),
    ]
}

/// Documents no `Login` can be read from, each with the secret inside the
/// refused value, which both parsers quote.
fn logins_quoted_as_the_value() -> Vec<String> {
    vec![
        format!(r#"{{"password":"a","port":"{SECRET}"}}"#),
        format!(r#"{{"password":"a","mode":"{SECRET}"}}"#),
        format!(r#"{{"password":"a","mode":{{"{SECRET}":1}}}}"#),
        format!(r#"{{"password":"a","checked":"{SECRET}"}}"#),
        format!(r#""{SECRET}""#),
    ]
}

fn refused_logins() -> Vec<String> {
    let mut logins = logins_quoted_around_the_fault();
    logins.extend(logins_quoted_as_the_value());
    logins
}

#[test]
fn a_json_decode_error_holds_no_input() {
    for text in refused_logins() {
        let raw = sonic_rs::from_str::<Login>(&text).unwrap_err();
        assert!(quotes_input(&raw), "nothing to redact: {raw}");
        let limits = Limits::DEFAULT.with_max_bytes(4096);
        for (entry, error) in [
            ("str", json::from_str::<Login>(&text)),
            ("slice", json::from_slice::<Login>(text.as_bytes())),
            (
                "bounded str",
                json::from_str_bounded::<Login>(&text, limits),
            ),
            (
                "bounded slice",
                json::from_slice_bounded::<Login>(text.as_bytes(), limits),
            ),
        ] {
            let error = error.unwrap_err();
            assert_clean(entry, &error);
            assert_clean(entry, &io::Error::from(error));
        }
    }
}

#[test]
fn a_legacy_json_decode_error_holds_no_input() {
    for text in logins_quoted_as_the_value() {
        let raw = serde_json::from_str::<Login>(&text).unwrap_err();
        assert!(quotes_input(&raw), "nothing to redact: {raw}");
        let bytes = text.as_bytes();
        let limits = Limits::DEFAULT.with_max_bytes(4096);
        for (entry, error) in [
            ("str", json::legacy::from_str::<Login>(&text)),
            ("slice", json::legacy::from_slice::<Login>(bytes)),
            (
                "bounded str",
                json::legacy::from_str_bounded::<Login>(&text, limits),
            ),
            (
                "bounded slice",
                json::legacy::from_slice_bounded::<Login>(bytes, limits),
            ),
        ] {
            let error = error.unwrap_err();
            assert_clean(entry, &error);
            assert_clean(entry, &io::Error::from(error));
        }
    }
}

#[test]
fn a_refused_field_name_is_not_repeated() {
    let text = format!(r#"{{"{SECRET}":1}}"#);
    for error in [
        json::from_str::<Closed>(&text).unwrap_err(),
        json::legacy::from_str::<Closed>(&text).unwrap_err(),
    ] {
        assert_eq!(
            error.cause(),
            Some(&JsonCause::UnknownField {
                accepted: &["port"]
            })
        );
        assert!(
            error
                .to_string()
                .ends_with(": unknown field, accepted: `port`"),
            "{error}"
        );
        assert_clean("unknown field", &error);
    }
}

#[test]
fn a_streamed_element_error_holds_no_input() {
    for login in refused_logins() {
        let top = format!("[{login}]");
        let failed = array_items::<Login>(top.as_bytes(), Limits::DEFAULT)
            .map_or_else(Some, |mut items| items.find_map(Result::err));
        assert_clean("array_items", &failed.expect("the element is refused"));

        let nested = format!(r#"{{"result":[{login}]}}"#);
        let failed = array_items_at::<Login>(nested.as_bytes(), &["result"], Limits::DEFAULT)
            .map_or_else(Some, |mut items| items.find_map(Result::err));
        assert_clean("array_items_at", &failed.expect("the element is refused"));
    }
    // Broken before the first element, with the secret on the path.
    for text in [
        format!(r#"{{"{SECRET}":x}}"#),
        format!(r#"{{"result":"{SECRET}"#),
    ] {
        let raw = sonic_rs::from_str::<serde_json::Value>(&text).unwrap_err();
        assert!(quotes_input(&raw), "nothing to redact: {raw}");
        let error = array_items_at::<Login>(text.as_bytes(), &["result"], Limits::DEFAULT)
            .map(|_| ())
            .unwrap_err();
        assert_clean("array_items_at path", &error);
    }
}

#[test]
fn a_lenient_read_error_holds_no_input() {
    for text in [
        format!(r#"["{SECRET}"x]"#),
        format!(r#"["{SECRET}"#),
        format!(r#"[{{"{SECRET}":x}}]"#),
        format!(r#"["{SECRET}",1e]"#),
    ] {
        let raw = sonic_rs::from_str::<serde_json::Value>(&text).unwrap_err();
        assert!(quotes_input(&raw), "nothing to redact: {raw}");
        let errors: [JsonError; 3] = [
            json::from_str::<Scalar<'_>>(&text).unwrap_err(),
            json::from_str::<Array<Scalar<'_>>>(&text)
                .map(|_| ())
                .unwrap_err(),
            json::from_str::<OptionalObject<Login>>(&text)
                .map(|_| ())
                .unwrap_err(),
        ];
        for error in errors {
            assert_clean("lenient", &error);
        }
    }
}

#[test]
fn an_encode_error_holds_no_value() {
    struct Refusing;
    impl Serialize for Refusing {
        fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(serde::ser::Error::custom(format!("cannot write {SECRET}")))
        }
    }
    for error in [
        json::to_vec(&Refusing).unwrap_err(),
        json::to_string_pretty(&Refusing).unwrap_err(),
        json::to_writer(Vec::new(), &Refusing).unwrap_err(),
    ] {
        assert_eq!(error.cause(), Some(&JsonCause::Refused));
        assert_clean("encode", &error);
    }
}

fn first_xml_error(document: &str) -> XmlError {
    let mut reader = xml::reader_bounded(document.as_bytes(), xml::Limits::DEFAULT).unwrap();
    loop {
        match reader.read_event() {
            Ok(Event::Eof) => panic!("{document} should be refused"),
            Ok(Event::GeneralRef(reference)) => {
                if let Err(error) = xml::resolve_ref(&reference) {
                    return error;
                }
            }
            Ok(Event::Start(element) | Event::Empty(element)) => {
                for attribute in element.attributes() {
                    let read = attribute
                        .map_err(XmlError::from)
                        .and_then(|attribute| xml::attr_value(&attribute).map(|_| ()));
                    if let Err(error) = read {
                        return error;
                    }
                }
            }
            Ok(_) => {}
            Err(error) => return error,
        }
    }
}

/// The first error `quick-xml` itself gives for a document.
fn raw_xml_error(document: &str) -> quick_xml::Error {
    let mut reader = quick_xml::Reader::from_reader(document.as_bytes());
    loop {
        match reader.read_event() {
            Ok(Event::Eof) => panic!("{document} should be refused"),
            Ok(Event::Empty(element)) => {
                for attribute in element.attributes() {
                    let attribute = attribute.unwrap();
                    if let Err(error) =
                        attribute.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                    {
                        return error;
                    }
                }
            }
            Ok(_) => {}
            Err(error) => return error,
        }
    }
}

#[test]
fn an_xml_error_holds_no_input() {
    for (document, cause) in [
        (format!("<a></{SECRET}>"), XmlCause::MismatchedEndTag),
        (format!("<{SECRET}></a>"), XmlCause::MismatchedEndTag),
        (format!("</{SECRET}>"), XmlCause::UnmatchedEndTag),
        (format!(r#"<a b="&{SECRET};"/>"#), XmlCause::UnknownEntity),
    ] {
        let raw = raw_xml_error(&document);
        assert!(quotes_input(&raw), "nothing to redact: {raw}");
        let error = first_xml_error(&document);
        assert_eq!(error.cause(), Some(&cause), "{document}");
        assert_clean(&document, &error);
    }

    let error = xml::unescape(&format!("&{SECRET};"))
        .map(|_| ())
        .unwrap_err();
    assert_eq!(error.cause(), Some(&XmlCause::UnknownEntity));
    assert_clean("unescape", &error);

    let document = format!("<{SECRET}><b/>");
    let mut reader = xml::reader_bounded(document.as_bytes(), xml::Limits::DEFAULT).unwrap();
    let Event::Start(start) = reader.read_event().unwrap() else {
        panic!("the document starts with an element");
    };
    let error = reader.read_to_end(start.name()).unwrap_err();
    assert_eq!(error.cause(), Some(&XmlCause::MissingEndTag));
    assert_clean("read_to_end", &error);
}

/// Faults whose words never held input: only that each is named.
#[test]
fn an_xml_error_names_the_fault() {
    use quick_xml::errors::SyntaxError;
    use quick_xml::events::attributes::AttrError;

    for (document, cause) in [
        ("<a>&b;</a>", XmlCause::UnknownEntity),
        ("<a>&#b;</a>", XmlCause::InvalidCharacterReference),
        ("<a>&b", XmlCause::UnclosedReference),
        (r#"<a b="&c"/>"#, XmlCause::UnclosedReference),
        (
            r#"<a b="c"#,
            XmlCause::Syntax(SyntaxError::UnclosedDoubleQuotedAttributeValue),
        ),
        ("<!--b", XmlCause::Syntax(SyntaxError::UnclosedComment)),
        ("<![CDATA[b", XmlCause::Syntax(SyntaxError::UnclosedCData)),
        ("<a b=c/>", XmlCause::Attribute(AttrError::UnquotedValue(4))),
        ("<a b/>", XmlCause::Attribute(AttrError::ExpectedEq(3))),
        (
            r#"<a b="1" b="2"/>"#,
            XmlCause::Attribute(AttrError::Duplicated(8, 2)),
        ),
    ] {
        assert_eq!(
            first_xml_error(document).cause(),
            Some(&cause),
            "{document}"
        );
    }
}

#[test]
fn an_xml_namespace_error_holds_no_input() {
    let document = format!(r#"<a xmlns:xml="{SECRET}"/>"#);
    let mut reader = xml::ns_reader(document.as_bytes());
    let error = XmlError::from(reader.read_event().unwrap_err());
    assert_eq!(error.cause(), Some(&XmlCause::ReservedNamespace));
    assert_clean("namespace", &error);
}

fn causes<T: for<'a> Deserialize<'a> + std::fmt::Debug>(text: &str) -> [Option<JsonCause>; 2] {
    [
        json::from_str::<T>(text).unwrap_err().cause().copied(),
        json::legacy::from_str::<T>(text)
            .unwrap_err()
            .cause()
            .copied(),
    ]
}

/// Both parsers' sentences are read into the same causes. A parser release
/// that rewords one fails here.
#[test]
fn both_parsers_name_the_same_shape_faults() {
    let wrong = |found, expected| {
        Some(JsonCause::WrongType {
            found: Some(found),
            expected: Some(expected),
        })
    };
    let login = |text: &str| causes::<Login>(text);
    let cases = [
        (
            login(r#"{"password":"a","port":"b"}"#),
            wrong(FoundValue::String, ExpectedValue::Integer),
        ),
        (
            login(r#"{"password":true}"#),
            wrong(FoundValue::Boolean, ExpectedValue::String),
        ),
        (
            login(r#"{"password":7}"#),
            wrong(FoundValue::Integer, ExpectedValue::String),
        ),
        (
            login(r#"{"password":null}"#),
            wrong(FoundValue::Null, ExpectedValue::String),
        ),
        (
            login(r#""a""#),
            wrong(FoundValue::String, ExpectedValue::Object),
        ),
        (
            causes::<Vec<u8>>(r#"{"a":1}"#),
            wrong(FoundValue::Object, ExpectedValue::Array),
        ),
        (
            causes::<u8>("256"),
            Some(JsonCause::WrongValue {
                found: Some(FoundValue::Integer),
                expected: Some(ExpectedValue::Integer),
            }),
        ),
        (
            login(r#"{"password":"a","mode":"b"}"#),
            Some(JsonCause::UnknownVariant {
                accepted: &["Plain"],
            }),
        ),
        (
            login(r#"{"password":"a","checked":"b"}"#),
            Some(JsonCause::Refused),
        ),
        (
            causes::<(u8, u8)>("[1]"),
            Some(JsonCause::WrongLength { found: 1 }),
        ),
    ];
    for (index, (got, want)) in cases.into_iter().enumerate() {
        assert_eq!(got, [want, want], "case {index}");
    }
}

#[test]
fn both_parsers_name_the_same_syntax_faults() {
    let cases = [
        (r#"{"password" 1}"#, JsonCause::ExpectedColon),
        (
            r#"{"password":"a" "port":1}"#,
            JsonCause::ExpectedCommaOrObjectEnd,
        ),
        (
            r#"{"password":"a","port":[1 2]}"#,
            JsonCause::ExpectedCommaOrArrayEnd,
        ),
        (r#"{"password":"a"} x"#, JsonCause::TrailingCharacters),
        (r#"{"password":"a\q"}"#, JsonCause::InvalidEscape),
        ("{\"password\":\"a\u{1}\"}", JsonCause::ControlCharacter),
    ];
    for (text, want) in cases {
        assert_eq!(causes::<Login>(text), [Some(want), Some(want)], "{text}");
    }
}

/// The kind is asserted too: a fault in well-formed JSON is the shape's.
fn fault<T: std::fmt::Debug>(read: Result<T, JsonError>) -> (JsonErrorKind, Option<JsonCause>) {
    let error = read.unwrap_err();
    (error.kind(), error.cause().copied())
}

fn sonic<T: for<'a> Deserialize<'a> + std::fmt::Debug>(
    text: &str,
) -> (JsonErrorKind, Option<JsonCause>) {
    fault(json::from_str::<T>(text))
}

fn legacy<T: for<'a> Deserialize<'a> + std::fmt::Debug>(
    text: &str,
) -> (JsonErrorKind, Option<JsonCause>) {
    fault(json::legacy::from_str::<T>(text))
}

type Numbered = BTreeMap<u8, u8>;

/// Every fixed sentence of `sonic-rs` not covered above, each from the
/// parser itself.
#[test]
fn sonic_rs_sentences_are_known() {
    use JsonErrorKind::{Data, Syntax};
    for (text, got, kind, want) in [
        case(r#"{a:1}"#, sonic::<Login>, Syntax, JsonCause::ExpectedKey),
        case(
            r#"{"a":1,}"#,
            sonic::<Login>,
            Syntax,
            JsonCause::ExpectedKey,
        ),
        case(
            r#"{"1x":0}"#,
            sonic::<Numbered>,
            Data,
            JsonCause::ExpectedKey,
        ),
        case("[1,]", sonic::<Vec<u8>>, Syntax, JsonCause::InvalidValue),
        case("x", sonic::<u8>, Syntax, JsonCause::InvalidValue),
        case(
            "[trux]",
            sonic::<Vec<bool>>,
            Syntax,
            JsonCause::InvalidLiteral,
        ),
        case(
            r#""\ud800abcdef""#,
            sonic::<String>,
            Data,
            JsonCause::InvalidUnicode,
        ),
        case(
            r#""\uZZZZ""#,
            sonic::<String>,
            Data,
            JsonCause::InvalidUnicode,
        ),
        case(
            "[01]",
            sonic::<Vec<u8>>,
            Syntax,
            JsonCause::ExpectedCommaOrArrayEnd,
        ),
        case("[1.x]", sonic::<Vec<f64>>, Syntax, JsonCause::InvalidNumber),
        case("-1", sonic::<u128>, Data, JsonCause::NumberOutOfRange),
        case("1e400", sonic::<f64>, Data, JsonCause::NonFiniteNumber),
        case(
            r#"{"a":0}"#,
            sonic::<Numbered>,
            Data,
            JsonCause::KeyNotANumber,
        ),
    ] {
        assert_eq!(got, (kind, Some(want)), "{text}");
    }

    let keyed = BTreeMap::from([([1_u8, 2], 3_u8)]);
    let error = json::to_vec(&keyed).unwrap_err();
    assert_eq!(error.cause(), Some(&JsonCause::KeyNotAString));
}

/// The same for `serde_json`.
#[test]
fn serde_json_sentences_are_known() {
    use JsonErrorKind::{Data, Syntax};
    for (text, got, kind, want) in [
        case(
            r#"{a:1}"#,
            legacy::<Login>,
            Syntax,
            JsonCause::KeyNotAString,
        ),
        case(
            r#"{"a":1,}"#,
            legacy::<Login>,
            Syntax,
            JsonCause::KeyNotAString,
        ),
        case(
            r#"{"1x":0}"#,
            legacy::<Numbered>,
            Data,
            JsonCause::ExpectedKey,
        ),
        case("[1,]", legacy::<Vec<u8>>, Syntax, JsonCause::InvalidValue),
        case("x", legacy::<u8>, Syntax, JsonCause::InvalidValue),
        case(
            "[trux]",
            legacy::<Vec<bool>>,
            Syntax,
            JsonCause::InvalidLiteral,
        ),
        case(
            r#""\udc00""#,
            legacy::<String>,
            Data,
            JsonCause::InvalidUnicode,
        ),
        case(
            r#""\ud800x""#,
            legacy::<String>,
            Data,
            JsonCause::InvalidUnicode,
        ),
        case("[01]", legacy::<Vec<u8>>, Syntax, JsonCause::InvalidNumber),
        case("1e400", legacy::<f64>, Data, JsonCause::NumberOutOfRange),
        case(
            r#"{"a":0}"#,
            legacy::<Numbered>,
            Data,
            JsonCause::KeyNotANumber,
        ),
    ] {
        assert_eq!(got, (kind, Some(want)), "{text}");
    }

    // Bytes that are not UTF-8: the decode's own report stands.
    let read = |bytes: &[u8]| fault(json::legacy::from_slice::<Login>(bytes)).1;
    assert_eq!(
        read(b"{\"password\":\"\xff\"}"),
        Some(JsonCause::InvalidUnicode)
    );
    assert_eq!(
        read(b"{\"other\":\"\xff\",\"password\":\"a\",}"),
        Some(JsonCause::TrailingComma)
    );
}

type Case = (
    &'static str,
    (JsonErrorKind, Option<JsonCause>),
    JsonErrorKind,
    JsonCause,
);

fn case(
    text: &'static str,
    read: fn(&str) -> (JsonErrorKind, Option<JsonCause>),
    kind: JsonErrorKind,
    want: JsonCause,
) -> Case {
    (text, read(text), kind, want)
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Pair(u8, u8);

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
enum Shape {
    Pair(u8, u8),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind")]
#[allow(dead_code)]
enum Tagged {
    One { size: u8 },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", content = "value")]
#[allow(dead_code)]
enum Adjacent {
    One(u8),
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Flattened {
    #[serde(flatten)]
    rest: Moded,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Moded {
    mode: Mode,
}

/// Every wording of serde's for what a type reads, and every type of value
/// found, through both parsers.
#[test]
fn both_parsers_name_the_types_on_either_side() {
    use ExpectedValue as Want;
    use FoundValue as Got;

    macro_rules! assert_mismatch {
        ($($target:ty, $text:expr, $found:expr, $expected:expr;)+) => {$(
            let want = Some(JsonCause::WrongType {
                found: Some($found),
                expected: Some($expected),
            });
            assert_eq!(
                causes::<$target>($text),
                [want, want],
                "{} from {}",
                stringify!($target),
                $text
            );
        )+};
    }
    assert_mismatch! {
        (), "1", Got::Integer, Want::Null;
        bool, "1", Got::Integer, Want::Boolean;
        i8, r#""a""#, Got::String, Want::Integer;
        i16, r#""a""#, Got::String, Want::Integer;
        i32, r#""a""#, Got::String, Want::Integer;
        i64, r#""a""#, Got::String, Want::Integer;
        isize, r#""a""#, Got::String, Want::Integer;
        u8, r#""a""#, Got::String, Want::Integer;
        u16, r#""a""#, Got::String, Want::Integer;
        u32, r#""a""#, Got::String, Want::Integer;
        u64, r#""a""#, Got::String, Want::Integer;
        usize, r#""a""#, Got::String, Want::Integer;
        NonZeroU8, r#""a""#, Got::String, Want::Integer;
        f32, r#""a""#, Got::String, Want::Float;
        f64, r#""a""#, Got::String, Want::Float;
        char, "1", Got::Integer, Want::Character;
        String, "1.5", Got::Float, Want::String;
        String, "[1]", Got::Array, Want::String;
        String, r#"{"a":1}"#, Got::Object, Want::String;
        String, "null", Got::Null, Want::String;
        String, "true", Got::Boolean, Want::String;
        u8, "1.5", Got::Float, Want::Integer;
        Vec<u8>, "1", Got::Integer, Want::Array;
        (u8, u8), "1", Got::Integer, Want::Array;
        [u8; 3], "1", Got::Integer, Want::Array;
        Pair, r#""a""#, Got::String, Want::Array;
        Shape, r#"{"Pair":1}"#, Got::Integer, Want::Array;
        Numbered, "1", Got::Integer, Want::Object;
        Moded, "1", Got::Integer, Want::Object;
        Tagged, "1", Got::Integer, Want::Object;
        Adjacent, "1", Got::Integer, Want::Object;
        Tagged, r#"{"kind":[1]}"#, Got::Array, Want::Variant;
        Flattened, r#"{"mode":1}"#, Got::Integer, Want::Variant;
    }

    let borrowed = Some(JsonCause::WrongType {
        found: Some(Got::Integer),
        expected: Some(Want::String),
    });
    assert_eq!(fault(json::from_str::<&str>("1")).1, borrowed);
    assert_eq!(fault(json::legacy::from_str::<&str>("1")).1, borrowed);
}

#[test]
fn both_parsers_name_a_repeated_field_and_a_value_with_no_variant() {
    let text = r#"{"password":"a","password":"b"}"#;
    for error in [
        json::from_str::<Login>(text).unwrap_err(),
        json::legacy::from_str::<Login>(text).unwrap_err(),
    ] {
        let Some(JsonCause::RepeatedField(name)) = error.cause() else {
            panic!("expected a repeated field, got {:?}", error.cause());
        };
        assert_eq!(name.as_str(), "password");
    }
    let want = Some(JsonCause::NoMatchingVariant);
    assert_eq!(causes::<EvenOrText>("[1]"), [want, want]);
}

#[test]
fn a_missing_field_is_named() {
    for error in [
        json::from_str::<Login>(r#"{"port":1}"#).unwrap_err(),
        json::legacy::from_str::<Login>(r#"{"port":1}"#).unwrap_err(),
    ] {
        assert_eq!(error.kind(), JsonErrorKind::Data);
        let Some(JsonCause::MissingField(name)) = error.cause() else {
            panic!("expected a missing field, got {:?}", error.cause());
        };
        assert_eq!(name.as_str(), "password");
        assert_eq!(
            error.to_string(),
            "JSON does not match the expected shape at line 1 column 10: missing field `password`"
        );
    }
}

/// A type may word its refusal like one of serde's own, with the refused
/// value in it. Only serde's typed calls name a field, so none of it is kept,
/// not even when the wording is exactly serde's.
#[derive(Debug)]
struct Quoting;

impl<'de> Deserialize<'de> for Quoting {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let message = String::deserialize(deserializer)?;
        Err(serde::de::Error::custom(message))
    }
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Holder {
    quoting: Quoting,
}

fn holder_errors(message: &str) -> [JsonError; 4] {
    let bare = format!(r#""{message}""#);
    let held = format!(r#"{{"quoting":"{message}"}}"#);
    [
        json::from_str::<Quoting>(&bare).unwrap_err(),
        json::legacy::from_str::<Quoting>(&bare).unwrap_err(),
        json::from_str::<Holder>(&held).unwrap_err(),
        json::legacy::from_str::<Holder>(&held).unwrap_err(),
    ]
}

#[test]
fn a_message_that_reads_like_serdes_own_is_not_kept() {
    for message in [
        format!("missing field `password` in {SECRET}"),
        format!("missing field `{SECRET}`"),
        format!("duplicate field `{SECRET}`"),
        format!("unknown field `{SECRET}`, expected `{SECRET}`"),
        format!("unknown variant `{SECRET}`, expected `{SECRET}`"),
        format!("invalid type: string {SECRET}, expected a string"),
        "invalid length 7, expected 3".to_owned(),
        "trailing comma".to_owned(),
    ] {
        for error in holder_errors(&message) {
            assert_eq!(error.kind(), JsonErrorKind::Data, "{message}");
            assert_eq!(error.cause(), Some(&JsonCause::Refused), "{message}");
            assert_clean(&message, &error);
        }
    }
}

/// Both parsers read a position back out of a custom message's text. A type's
/// message never reaches them, so it cannot move the error.
#[test]
fn a_message_cannot_choose_the_position() {
    let [bare, legacy_bare, held, legacy_held] = holder_errors("no at line 9 column 7");
    for error in [bare, legacy_bare] {
        assert_eq!((error.line(), error.column()), (None, None));
    }
    for error in [held, legacy_held] {
        assert_eq!(error.line(), Some(1));
        assert_ne!(error.column(), Some(7));
    }
}

/// Reads two members, dropping any error from the first.
#[derive(Debug)]
struct Forgiving;

impl<'de> Deserialize<'de> for Forgiving {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Members;
        impl<'de> serde::de::Visitor<'de> for Members {
            type Value = Forgiving;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("two members")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Forgiving, A::Error> {
                map.next_key::<String>()?;
                map.next_value::<Mode>().unwrap_err();
                map.next_key::<String>()?;
                map.next_value::<String>()?;
                Ok(Forgiving)
            }
        }
        deserializer.deserialize_map(Members)
    }
}

/// What a type said about a value it then let go is not said about a later
/// one.
#[test]
fn a_dropped_error_leaves_no_cause_behind() {
    let wanted = Some(JsonCause::WrongType {
        found: Some(FoundValue::Integer),
        expected: Some(ExpectedValue::String),
    });
    assert_eq!(
        causes::<Forgiving>(r#"{"mode":"b","name":7}"#),
        [wanted, wanted]
    );
}

#[test]
fn a_long_list_of_accepted_names_is_cut_short() {
    let cause = JsonCause::UnknownVariant {
        accepted: &[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n",
        ],
    };
    assert_eq!(
        cause.to_string(),
        "unknown name for an enum, accepted: `a`, `b`, `c`, `d`, `e`, `f`, `g`, `h`, `i`, `j`, \
         `k`, `l` and 2 more"
    );
    assert_eq!(
        JsonCause::UnknownField { accepted: &[] }.to_string(),
        "unknown field"
    );
}

/// Refuses odd numbers, and says why without the number.
#[derive(Debug)]
struct Even;

impl<'de> Deserialize<'de> for Even {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if u32::deserialize(deserializer)? % 2 == 1 {
            return Err(json::refuse("expected an even number"));
        }
        Ok(Self)
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
enum EvenOrText {
    Even(Even),
    Text(String),
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Nested {
    rows: Vec<Row>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Row {
    #[serde(flatten)]
    counts: std::collections::BTreeMap<String, Option<Even>>,
}

#[test]
fn a_types_fixed_reason_is_kept_at_any_depth() {
    let reason = Some(JsonCause::RefusedBecause("expected an even number"));
    assert_eq!(causes::<Even>("3"), [reason, reason]);
    assert_eq!(causes::<Vec<Even>>("[2,3]"), [reason, reason]);
    assert_eq!(
        causes::<Nested>(r#"{"rows":[{"a":2},{"a":null,"b":3}]}"#),
        [reason, reason]
    );
    let mut streamed = array_items::<Even>(b"[2,3]", Limits::DEFAULT).unwrap();
    assert!(streamed.next().unwrap().is_ok());
    let error = streamed.next().unwrap().unwrap_err();
    assert_eq!(error.cause(), reason.as_ref());
    assert_eq!(
        json::from_str::<Vec<Even>>("[2,3]")
            .unwrap_err()
            .to_string(),
        "JSON does not match the expected shape at line 1 column 5: expected an even number"
    );
}

/// A reason belongs to the error it was given for. An untagged type drops
/// that error and raises its own; a later plain refusal has no reason.
#[test]
fn a_dropped_reason_is_not_given_to_a_later_error() {
    assert_eq!(
        causes::<EvenOrText>("3"),
        [
            Some(JsonCause::NoMatchingVariant),
            Some(JsonCause::NoMatchingVariant)
        ]
    );
    assert_eq!(
        causes::<Checked>(r#""a""#),
        [Some(JsonCause::Refused), Some(JsonCause::Refused)]
    );
}

/// A decode inside a decode reports its own reason, and the outer one keeps
/// what its own type says.
#[test]
fn a_nested_decode_keeps_its_reason_to_itself() {
    #[derive(Debug)]
    struct Wrapped;
    impl<'de> Deserialize<'de> for Wrapped {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let inner = String::deserialize(deserializer)?;
            let error = json::from_str::<Even>(&inner).unwrap_err();
            assert_eq!(
                error.cause(),
                Some(&JsonCause::RefusedBecause("expected an even number"))
            );
            Err(json::refuse("unreadable inner document"))
        }
    }
    let reason = Some(JsonCause::RefusedBecause("unreadable inner document"));
    assert_eq!(causes::<Wrapped>(r#""3""#), [reason, reason]);
}

/// Outside the codec the reason is an ordinary message.
#[test]
fn a_reason_reaches_another_deserializer_as_its_message() {
    let error =
        Even::deserialize(serde::de::value::U32Deserializer::<serde::de::value::Error>::new(3))
            .unwrap_err();
    assert_eq!(error.to_string(), "expected an even number");
}
