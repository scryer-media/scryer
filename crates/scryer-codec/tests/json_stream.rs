//! One element at a time from a top-level array or one under a path.

use scryer_codec::json::{
    self, CountLimit, JsonError, JsonErrorKind, Limits, StreamShape, array_items, array_items_at,
};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
struct Row<'a> {
    id: u64,
    #[serde(default)]
    name: &'a str,
}

fn ids(
    items: impl Iterator<Item = Result<Row<'static>, JsonError>>,
) -> Vec<Result<u64, JsonErrorKind>> {
    items
        .map(|item| item.map(|row| row.id).map_err(|error| error.kind()))
        .collect()
}

fn leak(text: &str) -> &'static [u8] {
    Box::leak(text.as_bytes().to_vec().into_boxed_slice())
}

fn top(text: &str) -> Vec<Result<u64, JsonErrorKind>> {
    ids(array_items(leak(text), Limits::DEFAULT).unwrap())
}

fn at(text: &str, path: &[&str]) -> Vec<Result<u64, JsonErrorKind>> {
    ids(array_items_at(leak(text), path, Limits::DEFAULT).unwrap())
}

fn refused(text: &str, path: &[&str]) -> JsonError {
    match array_items_at::<Row<'_>>(leak(text), path, Limits::DEFAULT) {
        Ok(_) => panic!("expected a refusal before the first element"),
        Err(error) => error,
    }
}

#[test]
fn a_top_level_array_yields_each_element() {
    assert_eq!(
        top(r#"[{"id":1,"name":"a"}, {"id":2}, {"id":3}]"#),
        vec![Ok(1), Ok(2), Ok(3)]
    );
    assert_eq!(top("[]"), vec![]);
    assert_eq!(top(" [ \n ] \n"), vec![]);
}

#[test]
fn elements_borrow_from_the_body() {
    let body = leak(r#"[{"id":1,"name":"first"},{"id":2,"name":"second"}]"#);
    let range = body.as_ptr_range();
    let names: Vec<&str> = array_items::<Row<'_>>(body, Limits::DEFAULT)
        .unwrap()
        .map(|row| row.unwrap().name)
        .collect();
    assert_eq!(names, vec!["first", "second"]);
    for name in names {
        assert!(range.contains(&name.as_ptr()));
    }
}

#[test]
fn an_array_under_a_path_yields_each_element() {
    let text = r#"{"ok":true,"result":[{"id":1},{"id":2}],"after":{"x":[1,2]}}"#;
    assert_eq!(at(text, &["result"]), vec![Ok(1), Ok(2)]);
    let text = r#"{"data":{"page":1,"items":[{"id":5}]},"extra":null}"#;
    assert_eq!(at(text, &["data", "items"]), vec![Ok(5)]);
    assert_eq!(at(r#"{"result":[]}"#, &["result"]), vec![]);
    // Keys compare after unescaping, as a struct decode compares them.
    assert_eq!(
        at(r#"{"res\u0075lt":[{"id":9}]}"#, &["result"]),
        vec![Ok(9)]
    );
}

#[test]
fn a_path_that_leads_nowhere_is_refused_with_its_shape() {
    let shape = |text: &str, path: &[&str]| {
        let error = refused(text, path);
        (error.kind(), error.stream_shape())
    };
    use JsonErrorKind::Data;
    assert_eq!(
        shape(r#"{"result":[1],"result":[2]}"#, &["result"]),
        (Data, Some(StreamShape::RepeatedKey))
    );
    assert_eq!(
        shape(r#"{"other":[1]}"#, &["result"]),
        (Data, Some(StreamShape::MissingKey))
    );
    assert_eq!(
        shape(r#"{"result":5}"#, &["result", "items"]),
        (Data, Some(StreamShape::NotAnObject))
    );
    assert_eq!(
        shape("[1]", &["result"]),
        (Data, Some(StreamShape::NotAnObject))
    );
    assert_eq!(
        shape(r#"{"result":{"id":1}}"#, &["result"]),
        (Data, Some(StreamShape::NotAnArray))
    );
    assert_eq!(
        shape(r#"{"result":1}"#, &[]),
        (Data, Some(StreamShape::NotAnArray))
    );
}

#[test]
fn the_repeated_key_is_located() {
    let error = refused("{\"result\":[1],\n\"result\":[2]}", &["result"]);
    assert_eq!(error.line(), Some(2));
    assert_eq!(error.column(), Some(10));
    assert_eq!(error.offset(), Some(24));
}

#[test]
fn broken_json_outside_the_array_is_refused_first() {
    let kind = |text: &str, path: &[&str]| {
        let error = refused(text, path);
        (error.kind(), error.stream_shape())
    };
    assert_eq!(
        kind(r#"{"result":[1],"#, &["result"]),
        (JsonErrorKind::UnexpectedEnd, None)
    );
    assert_eq!(
        kind(r#"{"result":[1]} x"#, &["result"]),
        (JsonErrorKind::Syntax, None)
    );
    assert_eq!(
        kind(r#"{"result":[1]}{}"#, &["result"]),
        (JsonErrorKind::Syntax, None)
    );
    // Broken, not merely the wrong shape.
    assert_eq!(kind("x", &["result"]), (JsonErrorKind::Syntax, None));
    assert_eq!(kind("x", &[]), (JsonErrorKind::Syntax, None));
}

#[test]
fn text_after_a_top_level_array_is_the_last_item() {
    assert_eq!(
        top(r#"[{"id":1},{"id":2}] x"#),
        vec![Ok(1), Ok(2), Err(JsonErrorKind::Syntax)]
    );
    assert_eq!(top("[] []"), vec![Err(JsonErrorKind::Syntax)]);
}

#[test]
fn a_truncated_element_ends_the_iteration() {
    assert_eq!(
        top(r#"[{"id":1},{"id":"#),
        vec![Ok(1), Err(JsonErrorKind::UnexpectedEnd)]
    );
    assert_eq!(
        top(r#"[{"id":1}"#),
        vec![Ok(1), Err(JsonErrorKind::UnexpectedEnd)]
    );
}

#[test]
fn an_element_of_the_wrong_shape_ends_the_iteration() {
    assert_eq!(
        top(r#"[{"id":1},{"id":"x"},{"id":3}]"#),
        vec![Ok(1), Err(JsonErrorKind::Data)]
    );
}

#[test]
fn element_errors_are_located_in_the_body() {
    let body = leak("[\n{\"id\":1},\n{\"id\":\"x\"}\n]");
    let error = array_items::<Row<'_>>(body, Limits::DEFAULT)
        .unwrap()
        .find_map(Result::err)
        .unwrap();
    assert_eq!(error.kind(), JsonErrorKind::Data);
    assert_eq!(error.line(), Some(3));
}

#[test]
fn item_limits_apply_to_the_array_and_its_elements() {
    let body = leak(r#"[{"id":1},{"id":2},{"id":3}]"#);
    let kinds = |limits: Limits| -> Vec<Result<u64, (JsonErrorKind, Option<CountLimit>)>> {
        array_items::<Row<'_>>(body, limits)
            .unwrap()
            .map(|item| {
                item.map(|row| row.id)
                    .map_err(|error| (error.kind(), error.count_limit()))
            })
            .collect()
    };
    assert_eq!(
        kinds(Limits::DEFAULT.with_max_items(2)),
        vec![
            Ok(1),
            Ok(2),
            Err((JsonErrorKind::TooMany, Some(CountLimit::PerContainer)))
        ]
    );
    // Each element is one item and its member another: the second element's
    // member is the fourth item.
    assert_eq!(
        kinds(Limits::DEFAULT.with_max_nodes(3)),
        vec![
            Ok(1),
            Err((JsonErrorKind::TooMany, Some(CountLimit::Total)))
        ]
    );
}

#[test]
fn depth_counts_from_the_document_root() {
    let body = leak(r#"{"a":{"b":[{"id":1}]}}"#);
    // Two objects on the path and the array: elements open a fourth level.
    let ok: Vec<u64> =
        array_items_at::<Row<'_>>(body, &["a", "b"], Limits::DEFAULT.with_max_depth(4))
            .unwrap()
            .map(|row| row.unwrap().id)
            .collect();
    assert_eq!(ok, vec![1]);
    let error = array_items_at::<Row<'_>>(body, &["a", "b"], Limits::DEFAULT.with_max_depth(3))
        .unwrap()
        .next()
        .unwrap()
        .unwrap_err();
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
    let scalars: Vec<u64> = array_items_at::<u64>(
        leak(r#"{"a":{"b":[1,2]}}"#),
        &["a", "b"],
        Limits::DEFAULT.with_max_depth(3),
    )
    .unwrap()
    .map(Result::unwrap)
    .collect();
    assert_eq!(scalars, vec![1, 2]);
    let error = match array_items_at::<u64>(body, &["a", "b"], Limits::DEFAULT.with_max_depth(2)) {
        Ok(_) => panic!("the path is deeper than the limit"),
        Err(error) => error,
    };
    assert_eq!(error.kind(), JsonErrorKind::TooDeep);
}

#[test]
fn size_and_encoding_are_checked_before_anything_is_read() {
    let error = match array_items::<u64>(b"[1,2,3]", Limits::DEFAULT.with_max_bytes(4)) {
        Ok(_) => panic!("past the size limit"),
        Err(error) => error,
    };
    assert_eq!(error.kind(), JsonErrorKind::TooLarge);
    let error = match array_items::<u64>(b"[1,\"\xff\"]", Limits::DEFAULT) {
        Ok(_) => panic!("invalid UTF-8"),
        Err(error) => error,
    };
    assert_eq!(error.kind(), JsonErrorKind::InvalidUtf8);
    assert_eq!(error.offset(), Some(4));
}

#[test]
fn the_same_rows_as_a_whole_decode() {
    let text = r#"[{"id":1,"name":"a"},{"id":2,"name":"b"},{"id":3,"name":"c"}]"#;
    let whole: Vec<Row<'_>> = json::from_str(text).unwrap();
    let streamed: Vec<Row<'_>> = array_items(text.as_bytes(), Limits::DEFAULT)
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(streamed, whole);
    assert_eq!(
        streamed,
        vec![
            Row { id: 1, name: "a" },
            Row { id: 2, name: "b" },
            Row { id: 3, name: "c" },
        ]
    );
}
