//! Error classification, item-count limits and writer errors.

use std::collections::BTreeMap;
use std::io;

use scryer_codec::json::{self, CountLimit, JsonError, JsonErrorKind, Limits};
use serde::{Deserialize, Serialize};

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct Record {
    id: u64,
    name: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
enum Choice {
    Unit,
    Newtype(u8),
    Struct { x: u8 },
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct Pair(u8, u8);

#[derive(Debug, Deserialize, PartialEq)]
struct OnlyId {
    id: u64,
}

#[derive(Serialize)]
struct Out {
    id: u32,
}

fn kind<T: for<'a> Deserialize<'a> + std::fmt::Debug>(text: &str) -> JsonErrorKind {
    json::from_str::<T>(text)
        .expect_err("decode should fail")
        .kind()
}

fn legacy_kind<T: for<'a> Deserialize<'a> + std::fmt::Debug>(text: &str) -> JsonErrorKind {
    json::legacy::from_str::<T>(text)
        .expect_err("decode should fail")
        .kind()
}

/// Well-formed input of the wrong shape, including the cases the parsers
/// themselves report as syntax errors.
#[test]
fn well_formed_input_of_the_wrong_shape_is_data() {
    use JsonErrorKind::Data;
    let cases: [(JsonErrorKind, JsonErrorKind); 16] = [
        (kind::<Record>(r#"{"id":"x","name":"a"}"#), Data),
        (kind::<Record>(r#"{"id":1}"#), Data),
        (kind::<Record>(r#"{"id":1,"id":2,"name":"a"}"#), Data),
        (kind::<Record>(r#""x""#), Data),
        (kind::<Record>("null"), Data),
        // A struct handed an array one element too long.
        (kind::<Record>(r#"[1,"a",3]"#), Data),
        (kind::<Choice>(r#""Other""#), Data),
        // An enum handed a number.
        (kind::<Choice>("5"), Data),
        // An enum handed an object with two variants.
        (kind::<Choice>(r#"{"Newtype":1,"Struct":{"x":1}}"#), Data),
        (kind::<Choice>(r#"{"Newtype":"x"}"#), Data),
        (kind::<Choice>(r#"{"Unit":1}"#), Data),
        (kind::<Choice>(r#"{"Struct":{}}"#), Data),
        // A tuple and a fixed array handed too many elements.
        (kind::<Pair>("[1,2,3]"), Data),
        (kind::<[u8; 2]>("[1,2,3]"), Data),
        (kind::<Pair>("[1]"), Data),
        // A map key that is not the key type.
        (kind::<BTreeMap<u8, u8>>(r#"{"x":1}"#), Data),
    ];
    for (index, (got, want)) in cases.into_iter().enumerate() {
        assert_eq!(got, want, "case {index}");
    }
}

#[test]
fn scalars_of_the_wrong_type_or_range_are_data() {
    use JsonErrorKind::Data;
    assert_eq!(kind::<Vec<u8>>(r#"[1,"x"]"#), Data);
    assert_eq!(kind::<Vec<u8>>(r#"{"a":1}"#), Data);
    assert_eq!(kind::<BTreeMap<String, u8>>(r#"{"a":"x"}"#), Data);
    assert_eq!(kind::<BTreeMap<String, u8>>("[1]"), Data);
    assert_eq!(kind::<u8>("256"), Data);
    assert_eq!(kind::<i8>("-129"), Data);
    assert_eq!(kind::<u64>("-1"), Data);
    assert_eq!(kind::<u64>("18446744073709551616"), Data);
    assert_eq!(kind::<u64>("1.5"), Data);
    // Out of range for the float type: written correctly, so well-formed.
    assert_eq!(kind::<f32>("1e40"), Data);
    assert_eq!(kind::<f64>("1e400"), Data);
    assert_eq!(kind::<bool>("1"), Data);
    assert_eq!(kind::<String>("1"), Data);
    assert_eq!(kind::<char>(r#""ab""#), Data);
    assert_eq!(kind::<()>("1"), Data);
    assert_eq!(kind::<Option<u8>>(r#""x""#), Data);
}

#[test]
fn broken_input_is_syntax_or_unexpected_end_whatever_the_target() {
    use JsonErrorKind::{Syntax, UnexpectedEnd};
    assert_eq!(kind::<Record>(r#"{"id":1,"name":"a"} x"#), Syntax);
    assert_eq!(kind::<Record>(r#"{"id":1,"name":"a","z":[1,,2]}"#), Syntax);
    // The decode fails on the type first; the input is broken later on.
    assert_eq!(
        kind::<Record>(r#"{"id":"x","name":"a","z":[1,,2]}"#),
        Syntax
    );
    assert_eq!(kind::<u8>("01"), Syntax);
    assert_eq!(kind::<OnlyId>(r#"{"id":1,}"#), Syntax);
    assert_eq!(kind::<Record>(r#"{"id":1,"na"#), UnexpectedEnd);
    assert_eq!(kind::<Vec<u8>>("[1,2"), UnexpectedEnd);
    // Out of range first, truncated after.
    assert_eq!(kind::<Vec<u8>>("[256,"), UnexpectedEnd);
    assert_eq!(kind::<Record>(""), UnexpectedEnd);
}

#[test]
fn a_broken_document_reports_its_first_fault() {
    let text = "{\"id\":\"x\",\n\"name\":\"a\",\n\"z\":[1,,2]}";
    let error = json::from_str::<Record>(text).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::Syntax);
    assert_eq!(error.line(), Some(3));
}

#[test]
fn a_wrong_shape_keeps_the_position_the_decode_stopped_at() {
    let text = "{\"name\":\"a\",\n\"id\":\"x\"}";
    let error = json::from_str::<Record>(text).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::Data);
    assert_eq!(error.line(), Some(2));
}

#[test]
fn the_legacy_path_classifies_the_same_way() {
    use JsonErrorKind::{Data, Syntax, UnexpectedEnd};
    assert_eq!(legacy_kind::<Record>(r#"[1,"a",3]"#), Data);
    assert_eq!(legacy_kind::<Choice>("5"), Data);
    assert_eq!(legacy_kind::<BTreeMap<u8, u8>>(r#"{"x":1}"#), Data);
    assert_eq!(legacy_kind::<u8>("256"), Data);
    assert_eq!(
        legacy_kind::<Record>(r#"{"id":"x","name":"a","z":[1,,2]}"#),
        Syntax
    );
    assert_eq!(legacy_kind::<OnlyId>(r#"{"id":1} x"#), Syntax);
    assert_eq!(legacy_kind::<Vec<u8>>("[256,"), UnexpectedEnd);
}

fn items(max_items: usize) -> Limits {
    Limits::DEFAULT.with_max_items(max_items)
}

fn too_many(error: &JsonError) -> (JsonErrorKind, Option<usize>, Option<CountLimit>) {
    (error.kind(), error.limit(), error.count_limit())
}

#[test]
fn default_item_limits() {
    assert_eq!(Limits::DEFAULT.max_items, 16_777_216);
    assert_eq!(Limits::DEFAULT.max_nodes, 67_108_864);
}

#[test]
fn an_array_past_the_item_limit_is_too_many() {
    let ok: Vec<u8> = json::from_str_bounded("[1,2,3]", items(3)).unwrap();
    assert_eq!(ok, vec![1, 2, 3]);
    let error = json::from_str_bounded::<Vec<u8>>("[1,2,3,4]", items(3)).unwrap_err();
    assert_eq!(
        too_many(&error),
        (
            JsonErrorKind::TooMany,
            Some(3),
            Some(CountLimit::PerContainer)
        )
    );
    // The bound wins over a fault later in the input.
    let error = json::from_str_bounded::<Vec<u8>>("[1,2,3,4,", items(3)).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooMany);
}

#[test]
fn an_object_past_the_item_limit_is_too_many() {
    let error =
        json::from_str_bounded::<BTreeMap<String, u8>>(r#"{"a":1,"b":2,"c":3,"d":4}"#, items(3))
            .unwrap_err();
    assert_eq!(
        too_many(&error),
        (
            JsonErrorKind::TooMany,
            Some(3),
            Some(CountLimit::PerContainer)
        )
    );
    // Members a struct does not read still count: each key is read.
    let error =
        json::from_str_bounded::<OnlyId>(r#"{"a":1,"b":2,"c":3,"id":4}"#, items(3)).unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooMany);
}

#[test]
fn the_contents_of_skipped_values_are_not_counted() {
    let limits = Limits::DEFAULT.with_max_items(3).with_max_nodes(3);
    let decoded: OnlyId =
        json::from_str_bounded(r#"{"skip":[1,2,3,4,5,6,7,8],"id":1}"#, limits).unwrap();
    assert_eq!(decoded, OnlyId { id: 1 });
}

#[test]
fn the_document_total_counts_every_container() {
    // Two outer elements and four inner ones: six items.
    let text = "[[1,2],[3,4]]";
    let ok: Vec<Vec<u8>> = json::from_str_bounded(text, Limits::DEFAULT.with_max_nodes(6)).unwrap();
    assert_eq!(ok, vec![vec![1, 2], vec![3, 4]]);
    let error = json::from_str_bounded::<Vec<Vec<u8>>>(text, Limits::DEFAULT.with_max_nodes(5))
        .unwrap_err();
    assert_eq!(
        too_many(&error),
        (JsonErrorKind::TooMany, Some(5), Some(CountLimit::Total))
    );
}

#[test]
fn the_legacy_path_counts_items_too() {
    let error = json::legacy::from_str_bounded::<Vec<u8>>("[1,2,3,4]", items(3)).unwrap_err();
    assert_eq!(
        too_many(&error),
        (
            JsonErrorKind::TooMany,
            Some(3),
            Some(CountLimit::PerContainer)
        )
    );
}

/// A writer that fails every write with `kind`.
struct Failing(io::ErrorKind);

impl io::Write for Failing {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(self.0, "closed"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_writer_failure_keeps_the_writers_error() {
    for result in [
        json::to_writer(Failing(io::ErrorKind::BrokenPipe), &Out { id: 1 }),
        json::to_writer_pretty(Failing(io::ErrorKind::BrokenPipe), &Out { id: 1 }),
    ] {
        let error = result.unwrap_err();
        assert_eq!(error.kind(), JsonErrorKind::Io);
        assert_eq!(error.io_error_kind(), Some(io::ErrorKind::BrokenPipe));
        assert_eq!(
            error.io_error().map(ToString::to_string),
            Some("closed".to_owned())
        );
        let io_error = io::Error::from(error);
        assert_eq!(io_error.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(io_error.to_string(), "closed");
    }
}

#[test]
fn a_decode_error_becomes_invalid_data() {
    let error = json::from_str::<u8>("x").unwrap_err();
    assert_eq!(error.io_error_kind(), None);
    assert!(error.io_error().is_none());
    let io_error = io::Error::from(error);
    assert_eq!(io_error.kind(), io::ErrorKind::InvalidData);
    let inner = io_error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<JsonError>())
        .map(JsonError::kind);
    assert_eq!(inner, Some(JsonErrorKind::Syntax));
}

#[test]
fn an_interrupted_write_is_retried() {
    struct InterruptedOnce {
        interrupted: bool,
        out: Vec<u8>,
    }
    impl io::Write for InterruptedOnce {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            self.out.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut writer = InterruptedOnce {
        interrupted: false,
        out: Vec::new(),
    };
    json::to_writer(&mut writer, &Out { id: 7 }).unwrap();
    assert_eq!(writer.out, br#"{"id":7}"#.to_vec());
}
