//! Lenient readers for loose third-party JSON.

use std::borrow::Cow;

use scryer_codec::json::lenient::{
    Array, Entries, Fields, Flag, FlagRule, Float, FloatRule, Fraction, Id, IntegerOrString,
    IntegerRule, Leftovers, List, NonFinite, NumberText, NumericText, Object, OptionalObject,
    OwnedScalar, Scalar, Sent, SentField, Shaped, Signed, Str, StringOrNumber, Text, TextRule,
    Unsigned, UnsignedOrString, only_key, present, sent_scalar,
};
use scryer_codec::json::{self, JsonErrorKind};
use serde::Deserialize;

fn scalar(text: &str) -> Scalar<'_> {
    json::from_str(text).unwrap()
}

#[test]
fn scalars_borrow_strings_and_normalise_integers() {
    let text = r#""borrowed""#;
    match scalar(text) {
        Scalar::Str(Cow::Borrowed(value)) => assert_eq!(value, "borrowed"),
        other => panic!("expected a borrowed string, got {other:?}"),
    }
    assert_eq!(scalar(r#""a\nb""#), Scalar::Str(Cow::Owned("a\nb".into())));
    assert_eq!(scalar("null"), Scalar::Null);
    assert_eq!(scalar("true"), Scalar::Bool(true));
    assert_eq!(scalar("7"), Scalar::Int(7));
    assert_eq!(scalar("-7"), Scalar::Int(-7));
    assert_eq!(scalar("9223372036854775807"), Scalar::Int(i64::MAX));
    assert_eq!(
        scalar("9223372036854775808"),
        Scalar::UInt(9_223_372_036_854_775_808)
    );
    assert_eq!(scalar("1.5"), Scalar::Float(1.5));
    assert_eq!(scalar("[1,[2]]"), Scalar::Composite);
    assert_eq!(scalar(r#"{"a":{"b":1}}"#), Scalar::Composite);
    assert!(scalar("null").is_null());
    assert_eq!(
        scalar(r#""x""#).into_owned(),
        Scalar::Str(Cow::Owned("x".into()))
    );
}

#[test]
fn broken_json_still_fails_a_lenient_read() {
    let error = json::from_str::<Scalar<'_>>("[1,").unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::UnexpectedEnd);
    // Out of range for any number type: refused by the parser itself.
    assert!(json::from_str::<Scalar<'_>>("1e400").is_err());
}

#[test]
fn integer_rules() {
    let read = |text: &str, rule: IntegerRule| scalar(text).integer(rule);
    type Case = (
        &'static str,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
    );
    let cases: &[Case] = &[
        // text, NUMBER, NUMBER_OR_TEXT, TRUNCATED_NUMBER_OR_TEXT, TRUNCATED
        ("7", Some(7), Some(7), Some(7), Some(7)),
        ("-7", Some(-7), Some(-7), Some(-7), Some(-7)),
        ("7.9", None, None, Some(7), Some(7)),
        ("-7.9", None, None, Some(-7), Some(-7)),
        ("1e30", None, None, Some(i64::MAX), Some(i64::MAX)),
        (
            "18446744073709551615",
            None,
            None,
            Some(i64::MAX),
            Some(i64::MAX),
        ),
        (r#""7""#, None, Some(7), Some(7), Some(7)),
        (r#"" 7 ""#, None, Some(7), Some(7), Some(7)),
        (r#""7.9""#, None, None, None, Some(7)),
        (r#""1e3""#, None, None, None, Some(1000)),
        (
            r#""99999999999999999999""#,
            None,
            None,
            None,
            Some(i64::MAX),
        ),
        (r#""inf""#, None, None, None, None),
        (r#""x""#, None, None, None, None),
        (r#""""#, None, None, None, None),
        ("true", None, None, None, None),
        ("null", None, None, None, None),
        ("[7]", None, None, None, None),
    ];
    for (text, number, number_or_text, truncated_number, truncated) in cases {
        assert_eq!(read(text, IntegerRule::NUMBER), *number, "NUMBER {text}");
        assert_eq!(
            read(text, IntegerRule::NUMBER_OR_TEXT),
            *number_or_text,
            "NUMBER_OR_TEXT {text}"
        );
        assert_eq!(
            read(text, IntegerRule::TRUNCATED_NUMBER_OR_TEXT),
            *truncated_number,
            "TRUNCATED_NUMBER_OR_TEXT {text}"
        );
        assert_eq!(
            read(text, IntegerRule::TRUNCATED),
            *truncated,
            "TRUNCATED {text}"
        );
    }
    let exact = IntegerRule {
        text: NumericText::Exact,
        number_fraction: Fraction::Refuse,
        text_fraction: Fraction::Refuse,
    };
    assert_eq!(read(r#""7""#, exact), Some(7));
    assert_eq!(read(r#"" 7""#, exact), None);
}

#[test]
fn unsigned_rules() {
    let read = |text: &str, rule: IntegerRule| scalar(text).unsigned(rule);
    assert_eq!(read("7", IntegerRule::NUMBER), Some(7));
    assert_eq!(
        read("18446744073709551615", IntegerRule::NUMBER),
        Some(u64::MAX)
    );
    assert_eq!(read("-1", IntegerRule::NUMBER), None);
    assert_eq!(read("1.5", IntegerRule::NUMBER), None);
    assert_eq!(read(r#""7""#, IntegerRule::NUMBER), None);
    assert_eq!(read(r#"" 7 ""#, IntegerRule::NUMBER_OR_TEXT), Some(7));
    assert_eq!(read(r#""-1""#, IntegerRule::NUMBER_OR_TEXT), None);
    assert_eq!(read("1.5", IntegerRule::NUMBER_OR_TEXT), None);
    assert_eq!(read("-1", IntegerRule::TRUNCATED), Some(0));
    assert_eq!(read("2.9", IntegerRule::TRUNCATED), Some(2));
    assert_eq!(read(r#""2.9""#, IntegerRule::TRUNCATED), Some(2));
    assert_eq!(read(r#""-2.9""#, IntegerRule::TRUNCATED), Some(0));
}

#[test]
fn float_rules() {
    let read = |text: &str, rule: FloatRule| scalar(text).float(rule);
    assert_eq!(read("1.5", FloatRule::NUMBER), Some(1.5));
    assert_eq!(read("7", FloatRule::NUMBER), Some(7.0));
    assert_eq!(
        read("18446744073709551615", FloatRule::NUMBER),
        Some(u64::MAX as f64)
    );
    assert_eq!(read(r#""1.5""#, FloatRule::NUMBER), None);
    assert_eq!(read(r#"" 1.5 ""#, FloatRule::NUMBER_OR_TEXT), Some(1.5));
    assert_eq!(
        read(r#""inf""#, FloatRule::NUMBER_OR_TEXT),
        Some(f64::INFINITY)
    );
    assert!(read(r#""NaN""#, FloatRule::NUMBER_OR_TEXT).is_some_and(f64::is_nan));
    assert_eq!(read(r#""inf""#, FloatRule::FINITE_NUMBER_OR_TEXT), None);
    assert_eq!(read(r#""NaN""#, FloatRule::FINITE_NUMBER_OR_TEXT), None);
    assert_eq!(
        read(r#""2.5""#, FloatRule::FINITE_NUMBER_OR_TEXT),
        Some(2.5)
    );
    assert_eq!(read(r#""x""#, FloatRule::NUMBER_OR_TEXT), None);
    assert_eq!(read("true", FloatRule::NUMBER_OR_TEXT), None);
    let exact = FloatRule {
        text: NumericText::Exact,
        non_finite: NonFinite::Keep,
    };
    assert_eq!(read(r#"" 1.5""#, exact), None);
}

#[test]
fn flag_rules() {
    let read = |text: &str, rule: FlagRule| scalar(text).flag(rule);
    type Case = (&'static str, Option<bool>, Option<bool>, Option<bool>);
    let cases: &[Case] = &[
        // text, Bool, BoolOrWord, BoolIntOrWord
        ("true", Some(true), Some(true), Some(true)),
        ("false", Some(false), Some(false), Some(false)),
        (r#"" YES ""#, None, Some(true), Some(true)),
        (r#""True""#, None, Some(true), Some(true)),
        (r#""1""#, None, Some(true), Some(true)),
        (r#""no""#, None, Some(false), Some(false)),
        (r#""0""#, None, Some(false), Some(false)),
        (r#""on""#, None, None, None),
        ("1", None, None, Some(true)),
        ("0", None, None, Some(false)),
        ("-3", None, None, Some(true)),
        ("18446744073709551615", None, None, None),
        ("1.0", None, None, None),
        ("null", None, None, None),
    ];
    for (text, bool_only, word, int_or_word) in cases {
        assert_eq!(read(text, FlagRule::Bool), *bool_only, "Bool {text}");
        assert_eq!(read(text, FlagRule::BoolOrWord), *word, "BoolOrWord {text}");
        assert_eq!(
            read(text, FlagRule::BoolIntOrWord),
            *int_or_word,
            "BoolIntOrWord {text}"
        );
    }
}

#[test]
fn text_rules() {
    let read = |text: &str, rule: TextRule| scalar(text).text(rule).map(Cow::into_owned);
    let json_rule = TextRule::StringOrNumber(NumberText::Json);
    let debug_rule = TextRule::StringOrNumber(NumberText::Debug);
    assert_eq!(read(r#"" a ""#, TextRule::String), Some(" a ".into()));
    assert_eq!(read("7", TextRule::String), None);
    assert_eq!(read("7", json_rule), Some("7".into()));
    assert_eq!(
        read("18446744073709551615", json_rule),
        Some("18446744073709551615".into())
    );
    assert_eq!(read("1.0", json_rule), Some("1.0".into()));
    assert_eq!(read("1e20", json_rule), Some("1e+20".into()));
    assert_eq!(read("1e20", debug_rule), Some("1e20".into()));
    assert_eq!(read("2.5", debug_rule), Some("2.5".into()));
    assert_eq!(read("true", json_rule), None);
    assert_eq!(read("null", json_rule), None);
    assert_eq!(scalar("1e20").number_text(), Some("1e+20".into()));
    assert_eq!(scalar(r#""7""#).number_text(), None);
    // A borrowed string stays borrowed through `text`.
    let value = scalar(r#""kept""#);
    assert!(matches!(
        value.text(TextRule::String),
        Some(Cow::Borrowed("kept"))
    ));
}

#[test]
fn shortcut_accessors() {
    assert_eq!(scalar("true").as_bool(), Some(true));
    assert_eq!(scalar("-2").as_i64(), Some(-2));
    assert_eq!(scalar("-2").as_u64(), None);
    assert_eq!(scalar("2").as_f64(), Some(2.0));
    assert_eq!(scalar(r#""s""#).as_str(), Some("s"));
    assert_eq!(scalar("1").as_str(), None);
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
struct Owned {
    text: Text,
    id: Id,
    unsigned: Unsigned,
    signed: Signed,
    float: Float,
    flag: Flag,
    int_or_string: IntegerOrString,
    unsigned_or_string: UnsignedOrString,
    either: StringOrNumber,
    scalar: OwnedScalar,
}

#[test]
fn owned_fields_read_their_rule_and_drop_other_shapes() {
    let good: Owned = json::from_str(
        r#"{"text":"t","id":12,"unsigned":3,"signed":-3,"float":2,"flag":true,
            "int_or_string":" 9 ","unsigned_or_string":"10","either":1.5,"scalar":"s"}"#,
    )
    .unwrap();
    assert_eq!(good.text.as_deref(), Some("t"));
    assert_eq!(good.id.as_deref(), Some("12"));
    assert_eq!(good.unsigned.get(), Some(3));
    assert_eq!(good.signed.get(), Some(-3));
    assert_eq!(good.float.get(), Some(2.0));
    assert_eq!(good.flag.get(), Some(true));
    assert_eq!(good.int_or_string.get(), Some(9));
    assert_eq!(good.unsigned_or_string.get(), Some(10));
    assert_eq!(good.either, StringOrNumber::Number("1.5".into()));
    assert_eq!(good.either.as_text(), Some("1.5"));
    assert_eq!(good.either.as_str(), None);
    assert_eq!(
        good.scalar,
        OwnedScalar(Scalar::Str(Cow::Owned("s".into())))
    );

    let wrong: Owned = json::from_str(
        r#"{"text":1,"id":[1],"unsigned":-1,"signed":"3","float":"2","flag":"true",
            "int_or_string":"1.5","unsigned_or_string":1.5,"either":null,"scalar":{}}"#,
    )
    .unwrap();
    assert_eq!(
        wrong,
        Owned {
            either: StringOrNumber::Other,
            scalar: OwnedScalar(Scalar::Composite),
            ..Owned::default()
        }
    );
    assert_eq!(json::from_str::<Owned>("{}").unwrap(), Owned::default());
    assert_eq!(StringOrNumber::default(), StringOrNumber::Absent);
    let id: Id = json::from_str("1e20").unwrap();
    assert_eq!(id.into_inner(), Some("1e20".to_owned()));
    let either: StringOrNumber = json::from_str(r#""x""#).unwrap();
    assert_eq!(either.as_str(), Some("x"));
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
struct Inner {
    id: Signed,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
struct Shapes {
    object: Object<Inner>,
    optional: OptionalObject<Inner>,
    array: Array<Signed>,
    list: List<Signed>,
    entries: Entries<Signed>,
}

#[test]
fn nested_shapes() {
    let sent: Shapes = json::from_str(
        r#"{"object":{"id":1},"optional":{"id":2},"array":[3,"x"],"list":[4],
            "entries":{"b":1,"a":2}}"#,
    )
    .unwrap();
    assert_eq!(
        sent.object,
        Object(Inner {
            id: Signed(Some(1))
        })
    );
    assert_eq!(
        sent.optional.into_inner(),
        Some(Inner {
            id: Signed(Some(2))
        })
    );
    assert_eq!(
        sent.array,
        Array::Items(vec![Signed(Some(3)), Signed(None)])
    );
    assert_eq!(sent.list.into_inner(), vec![Signed(Some(4))]);
    assert_eq!(
        sent.entries.into_inner(),
        vec![
            ("b".to_owned(), Signed(Some(1))),
            ("a".to_owned(), Signed(Some(2)))
        ]
    );

    let other: Shapes = json::from_str(
        r#"{"object":[1],"optional":null,"array":{"a":1},"list":"x","entries":[1]}"#,
    )
    .unwrap();
    assert_eq!(other.object.into_inner(), Inner::default());
    assert_eq!(other.optional, OptionalObject(None));
    assert_eq!(other.array, Array::Other);
    assert_eq!(other.list, List(vec![]));
    assert_eq!(other.entries, Entries(vec![]));

    let absent: Shapes = json::from_str("{}").unwrap();
    assert_eq!(absent.array, Array::Absent);
    assert_eq!(absent.array.into_items(), None);
    assert_eq!(Array::Items(vec![1]).into_items(), Some(vec![1]));
}

#[test]
fn entries_keep_the_first_place_and_the_last_value() {
    let entries: Entries<Signed> = json::from_str(r#"{"a":1,"b":2,"a":3}"#).unwrap();
    assert_eq!(
        entries.into_inner(),
        vec![
            ("a".to_owned(), Signed(Some(3))),
            ("b".to_owned(), Signed(Some(2)))
        ]
    );
    // Past the scan threshold the index takes over with the same result.
    let mut text = String::from("{");
    for index in 0..40 {
        text.push_str(&format!("\"k{index}\":{index},"));
    }
    text.push_str("\"k3\":-3,\"k39\":-39}");
    let entries: Entries<Signed> = json::from_str(&text).unwrap();
    let entries = entries.into_inner();
    assert_eq!(entries.len(), 40);
    assert_eq!(entries[3], ("k3".to_owned(), Signed(Some(-3))));
    assert_eq!(entries[39], ("k39".to_owned(), Signed(Some(-39))));
    assert_eq!(entries[4], ("k4".to_owned(), Signed(Some(4))));
}

#[test]
fn fields_read_a_settings_object() {
    let text = r#"{"host":"h","port":"8080","tls":"yes","nested":{"a":1},"host":"last"}"#;
    let fields = Fields::parse(text).unwrap();
    assert_eq!(fields.str("host"), Some("last"));
    assert_eq!(
        fields
            .get("port")
            .and_then(|port| port.integer(IntegerRule::NUMBER_OR_TEXT)),
        Some(8080)
    );
    assert_eq!(
        fields
            .get("tls")
            .and_then(|tls| tls.flag(FlagRule::BoolOrWord)),
        Some(true)
    );
    assert_eq!(fields.get("nested"), Some(&Scalar::Composite));
    assert_eq!(fields.get("missing"), None);
    assert_eq!(Fields::parse("[1]").unwrap(), Fields::NotObject);
    assert_eq!(Fields::parse("null").unwrap(), Fields::NotObject);
    assert_eq!(
        Fields::parse("[1").unwrap_err().kind(),
        JsonErrorKind::UnexpectedEnd
    );
}

#[derive(Debug, Default, PartialEq)]
struct Record<'a> {
    id: Option<Scalar<'a>>,
    name: Option<Str<'a>>,
    extra: SentField<'a>,
    rest: Leftovers<'a>,
}

scryer_codec::lenient_record!(Record {
    "id" => id,
    "name" => name,
    "extra" => extra via present,
} rest => rest);

#[derive(Debug, Default, PartialEq)]
struct Plain<'a> {
    id: Option<Scalar<'a>>,
}

scryer_codec::lenient_record!(Plain { "id" => id });

#[test]
fn records_keep_the_last_value_and_the_leftovers() {
    let record: Record<'_> = json::from_str(
        r#"{"id":1,"name":"n","id":"two","b":[1,{"c":null}],"a":true,"extra":null}"#,
    )
    .unwrap();
    assert_eq!(record.id, Some(Scalar::Str(Cow::Borrowed("two"))));
    assert_eq!(record.name, Some(Str(Cow::Borrowed("n"))));
    assert_eq!(record.extra, Some(Sent::Null));
    assert_eq!(sent_scalar(&record.extra), None);
    assert_eq!(record.rest.len(), 2);
    let kept: Vec<&str> = record.rest.iter().map(|(key, _)| key).collect();
    assert_eq!(kept, vec!["a", "b"]);
    assert_eq!(
        record.rest.get("a"),
        Some(&Sent::Scalar(Scalar::Bool(true)))
    );
    assert_eq!(
        record.rest.get("b"),
        Some(&Sent::Tree(Box::new(serde_json::json!([1, {"c": null}]))))
    );
    assert_eq!(
        record.rest.get("b").and_then(Sent::scalar),
        Some(&Scalar::Composite)
    );

    // Leftovers compare as the object does, whatever order the keys came in.
    let reordered: Record<'_> =
        json::from_str(r#"{"a":true,"extra":null,"b":[1,{"c":null}],"name":"n","id":"two"}"#)
            .unwrap();
    assert_eq!(reordered, record);
    assert_eq!(reordered.rest.clone().into_owned(), record.rest);

    let missing: Record<'_> = json::from_str("{}").unwrap();
    assert_eq!(missing, Record::default());
    assert!(missing.rest.is_empty());

    let plain: Plain<'_> = json::from_str(r#"{"x":[1,2],"id":3}"#).unwrap();
    assert_eq!(plain.id, Some(Scalar::Int(3)));
    // A key the record reads by name must still be well-formed JSON.
    assert!(json::from_str::<Plain<'_>>(r#"{"id":3,"x":[1,}"#).is_err());
}

scryer_codec::lenient_object! {
    #[derive(Debug, PartialEq)]
    struct Exact (exact) {
        id: Signed = "Id",
        name: Text = "Name",
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct Folded (folded) {
        id: Signed = "Id",
    }
}

#[test]
fn lenient_objects() {
    let exact: Exact = json::from_str(r#"{"Id":1,"id":5,"Id":2,"Name":"n","x":[1]}"#).unwrap();
    assert_eq!(
        exact,
        Exact {
            id: Signed(Some(2)),
            name: Text(Some("n".into())),
        }
    );
    let folded: Folded = json::from_str(r#"{"ID":7,"id":8}"#).unwrap();
    assert_eq!(folded.id.get(), Some(&Signed(Some(7))));
    assert_eq!(folded.id.exact(), None);
    let folded: Folded = json::from_str(r#"{"ID":7,"Id":1,"Id":2}"#).unwrap();
    assert_eq!(folded.id.get(), Some(&Signed(Some(2))));
    assert_eq!(folded.id.into_value(), Some(Signed(Some(2))));
}

#[derive(Debug)]
struct Wrapper(Option<Signed>);

impl<'de> Deserialize<'de> for Wrapper {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        only_key(deserializer, "value").map(Wrapper)
    }
}

#[test]
fn one_key_wrappers() {
    let wrapper: Wrapper = json::from_str(r#"{"other":[1],"value":1,"value":2}"#).unwrap();
    assert_eq!(wrapper.0, Some(Signed(Some(2))));
    let wrapper: Wrapper = json::from_str(r#"{"other":1}"#).unwrap();
    assert_eq!(wrapper.0, None);
}

#[derive(Debug, Deserialize)]
struct WithShaped<'a> {
    #[serde(borrow)]
    value: Shaped<'a, Inner>,
}

#[test]
fn shaped_keeps_any_other_value_as_sent() {
    let object: WithShaped<'_> = json::from_str(r#"{"value":{"id":1}}"#).unwrap();
    assert_eq!(
        object.value.object(),
        Some(&Inner {
            id: Signed(Some(1))
        })
    );
    let other: WithShaped<'_> = json::from_str(r#"{"value":"text"}"#).unwrap();
    assert_eq!(
        other.value,
        Shaped::Other(Sent::Scalar(Scalar::Str(Cow::Borrowed("text"))))
    );
    let owned = other.value.into_owned(|inner| inner.id);
    assert_eq!(
        owned,
        Shaped::Other(Sent::Scalar(Scalar::Str(Cow::Owned("text".into()))))
    );
}

#[test]
fn edge_values_each_reader_takes() {
    // Ids keep a float's fraction and a string's leading zeros.
    assert_eq!(
        json::from_str::<Id>("1.0").unwrap().into_inner(),
        Some("1.0".into())
    );
    assert_eq!(
        json::from_str::<Id>("-42").unwrap().into_inner(),
        Some("-42".into())
    );
    assert_eq!(
        json::from_str::<Id>(r#""0042""#).unwrap().into_inner(),
        Some("0042".into())
    );
    assert_eq!(json::from_str::<Id>("true").unwrap().into_inner(), None);
    // Strict integers refuse a float, and a signed one refuses past i64.
    assert_eq!(json::from_str::<Unsigned>("3.0").unwrap().get(), None);
    assert_eq!(
        json::from_str::<Unsigned>("18446744073709551615")
            .unwrap()
            .get(),
        Some(u64::MAX)
    );
    assert_eq!(
        json::from_str::<Signed>("18446744073709551615")
            .unwrap()
            .get(),
        None
    );
    assert_eq!(json::from_str::<Float>("3").unwrap().get(), Some(3.0));
    // Loose integers truncate a number and refuse a word or a flag.
    let loose = |text: &str| json::from_str::<IntegerOrString>(text).unwrap().get();
    assert_eq!(loose("-4"), Some(-4));
    assert_eq!(loose(r#"" 12 ""#), Some(12));
    assert_eq!(loose("2.9"), Some(2));
    assert_eq!(loose("18446744073709551615"), Some(i64::MAX));
    assert_eq!(loose(r#""x""#), None);
    assert_eq!(loose("false"), None);
    let loose = |text: &str| json::from_str::<UnsignedOrString>(text).unwrap().get();
    assert_eq!(loose("3"), Some(3));
    assert_eq!(loose(r#""3""#), Some(3));
    assert_eq!(loose("-3"), None);
    assert_eq!(loose("3.0"), None);
    // A string-or-number keeps which it was.
    let either = |text: &str| json::from_str::<StringOrNumber>(text).unwrap();
    assert_eq!(either(r#"" 7 ""#).as_str(), Some(" 7 "));
    assert_eq!(either("7").as_str(), None);
    assert_eq!(either("7").as_text(), Some("7"));
    assert_eq!(either("true"), StringOrNumber::Other);
}

#[test]
fn settings_documents_read_by_rule() {
    let fields = Fields::parse(
        r#"{"base_url":"https://example.invalid","nested":{"a":[1,2]},"count":"7","n":3,
            "neg":-3,"frac":3.0,"big":18446744073709551615,"padded":" 9 ","flag":true}"#,
    )
    .unwrap();
    assert_eq!(fields.str("base_url"), Some("https://example.invalid"));
    assert_eq!(fields.str("count"), Some("7"));
    assert_eq!(fields.str("n"), None);
    assert_eq!(fields.get("n"), Some(&Scalar::Int(3)));
    assert_eq!(fields.get("flag"), Some(&Scalar::Bool(true)));
    // A count read from a number or a trimmed numeric string, never a
    // negative, a float, a flag or a nested value.
    let count = |key: &str| {
        fields
            .get(key)
            .and_then(|value| value.unsigned(IntegerRule::NUMBER_OR_TEXT))
    };
    assert_eq!(count("count"), Some(7));
    assert_eq!(count("n"), Some(3));
    assert_eq!(count("padded"), Some(9));
    assert_eq!(count("big"), Some(u64::MAX));
    assert_eq!(count("neg"), None);
    assert_eq!(count("frac"), None);
    assert_eq!(count("flag"), None);
    assert_eq!(count("nested"), None);
    assert_eq!(count("missing"), None);
    for text in ["\"text\"", "12", "true", "1.5"] {
        assert_eq!(Fields::parse(text).unwrap(), Fields::NotObject, "{text}");
    }
    assert!(Fields::parse("not json").is_err());
    assert!(Fields::parse(r#"{"base_url":"#).is_err());
}

#[test]
fn download_client_numbers_read_as_text_or_number() {
    let integer = |text: &str| scalar(text).integer(IntegerRule::NUMBER_OR_TEXT);
    assert_eq!(integer("12"), Some(12));
    assert_eq!(integer(r#"" 12 ""#), Some(12));
    assert_eq!(integer("12.5"), None);
    assert_eq!(integer(r#""12.5""#), None);
    assert_eq!(integer("18446744073709551615"), None);
    let float = |text: &str| scalar(text).float(FloatRule::NUMBER_OR_TEXT);
    assert_eq!(float("12"), Some(12.0));
    assert_eq!(float(r#"" 1.5 ""#), Some(1.5));
    assert_eq!(float(r#""x""#), None);
    assert_eq!(float("null"), None);
}
