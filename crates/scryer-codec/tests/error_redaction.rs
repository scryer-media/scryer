//! No error holds any part of the input: not in `Display`, not in `Debug`,
//! not anywhere in its source chain. And each says what was wrong without it.

use std::error::Error;
use std::io;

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

/// Documents no `Login` can be read from, each with the secret where a
/// parser would quote it.
fn refused_logins() -> Vec<String> {
    vec![
        // Beside a syntax fault, before it and after it.
        format!(r#"{{"password":"{SECRET}"x}}"#),
        format!(r#"{{"port":x,"password":"{SECRET}"}}"#),
        format!(r#"{{"password":x{SECRET}}}"#),
        format!("{{\"password\":\"{SECRET}\n\"}}"),
        format!(r#"{{"password":"{SECRET}\q"}}"#),
        format!(r#"{{"{SECRET}" 1}}"#),
        // Inside a value of the wrong type.
        format!(r#"{{"password":"a","port":"{SECRET}"}}"#),
        format!(r#"{{"password":"a","mode":"{SECRET}"}}"#),
        format!(r#"{{"password":"a","mode":{{"{SECRET}":1}}}}"#),
        format!(r#"{{"password":["{SECRET}"]}}"#),
        format!(r#"{{"password":"a","checked":"{SECRET}"}}"#),
        format!(r#""{SECRET}""#),
        // Cut off inside it and after it.
        format!(r#"{{"password":"{SECRET}"#),
        format!(r#"{{"password":"{SECRET}","#),
    ]
}

#[test]
fn a_json_decode_error_holds_no_input() {
    for text in refused_logins() {
        let bytes = text.as_bytes();
        let limits = Limits::DEFAULT.with_max_bytes(4096);
        let errors: [(&str, JsonError); 8] = [
            ("str", json::from_str::<Login>(&text).unwrap_err()),
            ("slice", json::from_slice::<Login>(bytes).unwrap_err()),
            (
                "bounded str",
                json::from_str_bounded::<Login>(&text, limits).unwrap_err(),
            ),
            (
                "bounded slice",
                json::from_slice_bounded::<Login>(bytes, limits).unwrap_err(),
            ),
            (
                "legacy str",
                json::legacy::from_str::<Login>(&text).unwrap_err(),
            ),
            (
                "legacy slice",
                json::legacy::from_slice::<Login>(bytes).unwrap_err(),
            ),
            (
                "legacy bounded str",
                json::legacy::from_str_bounded::<Login>(&text, limits).unwrap_err(),
            ),
            (
                "legacy bounded slice",
                json::legacy::from_slice_bounded::<Login>(bytes, limits).unwrap_err(),
            ),
        ];
        for (entry, error) in errors {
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
    // Refused before the first element, with the secret on the path.
    for text in [
        format!(r#"{{"{SECRET}":1}}"#),
        format!(r#"{{"{SECRET}":x}}"#),
        format!(r#"{{"result":"{SECRET}"}}"#),
        format!(r#"{{"result":"{SECRET}"#),
        format!(r#"["{SECRET}"]"#),
    ] {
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

#[test]
fn an_xml_error_names_the_fault_and_holds_no_input() {
    let cases = [
        (format!("<a></{SECRET}>"), XmlCause::MismatchedEndTag),
        (format!("<{SECRET}></a>"), XmlCause::MismatchedEndTag),
        (format!("</{SECRET}>"), XmlCause::UnmatchedEndTag),
        (format!("<a>&{SECRET};</a>"), XmlCause::UnknownEntity),
        (
            format!("<a>&#{SECRET};</a>"),
            XmlCause::InvalidCharacterReference,
        ),
        (format!("<a>&{SECRET}"), XmlCause::UnclosedReference),
        (format!(r#"<a b="&{SECRET};"/>"#), XmlCause::UnknownEntity),
        (
            format!(r#"<a b="&{SECRET}"/>"#),
            XmlCause::UnclosedReference,
        ),
    ];
    for (document, cause) in cases {
        let error = first_xml_error(&document);
        assert_eq!(error.cause(), Some(&cause), "{document}");
        assert_clean(&document, &error);
    }
    for document in [
        format!(r#"<a b="{SECRET}"#),
        format!("<a b={SECRET}/>"),
        format!("<a {SECRET}/>"),
        format!(r#"<a {SECRET}="1" {SECRET}="2"/>"#),
        format!("<!--{SECRET}"),
        format!("<![CDATA[{SECRET}"),
    ] {
        assert_clean(&document, &first_xml_error(&document));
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
        json::from_str::<T>(text).unwrap_err().cause().cloned(),
        json::legacy::from_str::<T>(text)
            .unwrap_err()
            .cause()
            .cloned(),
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
        assert_eq!(got, [want.clone(), want], "case {index}");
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
        assert_eq!(
            causes::<Login>(text),
            [Some(want.clone()), Some(want)],
            "{text}"
        );
    }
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
