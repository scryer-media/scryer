//! One element at a time from a large JSON array.
//!
//! Use [`array_items`] (top-level array) or [`array_items_at`] (an array
//! under a fixed path of object keys, such as `result` in
//! `{"result": [...]}`) when a complete body is in memory but its rows are
//! too many to hold decoded at once, and the caller keeps only some of them
//! or folds them into a summary. A body small enough to decode whole goes
//! through [`from_slice_bounded`](super::from_slice_bounded) instead.
//!
//! Each element is decoded into `T` when the iterator reaches it, borrowing
//! from the body where `T` borrows. What the iterator holds does not grow
//! with the number of elements: the body, the parser's cursor, and the
//! element being decoded. Rows the caller drops are freed before the next
//! is read.
//!
//! [`Limits`] apply as for a whole decode: the size before anything is read,
//! nesting depth counted from the document root (the objects on the path and
//! the array itself are levels), [`Limits::max_items`] to the array's
//! elements and to every container inside them, and [`Limits::max_nodes`]
//! across all elements read.
//!
//! Path rules, all [`JsonErrorKind::Data`](super::JsonErrorKind::Data) with
//! a [`StreamShape`] before any element is read:
//! - a value on the path that is not an object: [`StreamShape::NotAnObject`];
//! - an object without the next key: [`StreamShape::MissingKey`];
//! - an object holding the next key twice: [`StreamShape::RepeatedKey`],
//!   the same refusal a derived struct gives a repeated field;
//! - the value found is not an array: [`StreamShape::NotAnArray`].
//!
//! Keys are compared after unescaping, as a struct decode compares them.
//! Members beside the path are checked for well-formedness and skipped.
//!
//! Faults:
//! - A broken or truncated element ends the iteration with that element's
//!   error. A `T` that does not fit an element is
//!   [`JsonErrorKind::Data`](super::JsonErrorKind::Data) for that element,
//!   and the iteration ends there too: the iterator is fused after any error.
//! - Text after a top-level array's closing bracket is found only once every
//!   element has been read, and is reported as the last item. With a path,
//!   the whole document outside the array is checked before the first
//!   element.
//!
//! Cost: every element is scanned twice, once by the parser's validating
//! skipper to find its end and once by the decode. With a path, the array
//! is scanned once more while the object holding it is checked for a
//! repeated key.

use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::IgnoredAny;
use sonic_rs::LazyValue;

use super::depth::Budget;
use super::error::StreamShape;
use super::{JsonError, Limits, SONIC_MAX_DEPTH, check_size, decode_within};

/// Iterate the elements of the top-level array in `body`, decoding each
/// into `T`.
///
/// Fails before the first element for a body past [`Limits::max_bytes`],
/// invalid UTF-8 anywhere, or a body that is not an array.
pub fn array_items<'a, T: Deserialize<'a>>(
    body: &'a [u8],
    limits: Limits,
) -> Result<ArrayItems<'a, T>, JsonError> {
    array_items_at(body, &[], limits)
}

/// Iterate the elements of the array found by following `path`, one object
/// key per step from the document root, decoding each into `T`. An empty
/// `path` is the top-level array, as [`array_items`].
///
/// Fails before the first element for a body past [`Limits::max_bytes`],
/// invalid UTF-8 anywhere, a path more levels deep than
/// [`Limits::max_depth`], broken JSON outside the array, or a path that does
/// not lead to an array (see the module docs).
pub fn array_items_at<'a, T: Deserialize<'a>>(
    body: &'a [u8],
    path: &[&str],
    limits: Limits,
) -> Result<ArrayItems<'a, T>, JsonError> {
    check_size(body.len(), limits)?;
    let text = std::str::from_utf8(body).map_err(JsonError::invalid_utf8)?;
    let level = path.len().saturating_add(1);
    let budget = limits.budget(SONIC_MAX_DEPTH, level);
    if level > budget.max_depth() {
        return Err(JsonError::too_deep(budget.max_depth(), None, None));
    }
    let (start, end) = locate(text, path)?;
    let array = slice(text, start, end)?;
    let open = first_byte(text, start, end);
    if open.map(|(_, byte)| byte) != Some(b'[') {
        return Err(not_well_formed_or(text, path.is_empty(), || {
            JsonError::stream_shape_at(
                StreamShape::NotAnArray,
                text,
                open.map_or(start, |(at, _)| at),
            )
        }));
    }
    let after_open = open.map_or(start, |(at, _)| at + 1);
    Ok(ArrayItems {
        text,
        base: start,
        elements: sonic_rs::to_array_iter(array),
        budget,
        held: 0,
        last_end: after_open,
        check_trailing: path.is_empty(),
        done: false,
        target: PhantomData,
    })
}

/// The elements of one JSON array, decoded one at a time. See the module
/// docs.
pub struct ArrayItems<'a, T> {
    text: &'a str,
    /// Byte offset of the array in `text`.
    base: usize,
    elements: sonic_rs::ArrayJsonIter<'a>,
    budget: Budget,
    held: usize,
    /// Byte offset just past the last element read, or past `[`.
    last_end: usize,
    /// Whether the array is the whole document, so text after it is
    /// checked once the elements run out.
    check_trailing: bool,
    done: bool,
    target: PhantomData<fn() -> T>,
}

impl<'a, T: Deserialize<'a>> ArrayItems<'a, T> {
    fn element(&mut self, element: LazyValue<'a>) -> Result<T, JsonError> {
        let (start, end) = span(self.text, element.as_raw_str())?;
        let raw = slice(self.text, start, end)?;
        self.last_end = end;
        self.held = self.held.saturating_add(1);
        self.budget
            .count_item(self.held)
            .map_err(|error| error.with_offset(Some(start)))?;
        decode_within(raw, &self.budget).map_err(|error| error.shifted(self.text, start))
    }

    /// Text after the array's closing bracket, when the array is the whole
    /// document.
    fn trailing(&self) -> Result<(), JsonError> {
        if !self.check_trailing {
            return Ok(());
        }
        let bytes = self.text.as_bytes();
        let close = skip_space(bytes, self.last_end);
        match bytes.get(close) {
            Some(b']') => {}
            _ => {
                return Err(first_fault(self.text)
                    .unwrap_or_else(|| JsonError::syntax_at(self.text, close)));
            }
        }
        let rest = skip_space(bytes, close + 1);
        if rest < bytes.len() {
            return Err(JsonError::syntax_at(self.text, rest));
        }
        Ok(())
    }
}

impl<'a, T: Deserialize<'a>> Iterator for ArrayItems<'a, T> {
    type Item = Result<T, JsonError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let result = match self.elements.next() {
            Some(Ok(element)) => self.element(element),
            // The lazy iterator reports a truncated document as a syntax
            // error; the whole-document check reports the first fault with
            // its true kind. Failure path only.
            Some(Err(error)) => Err(first_fault(self.text)
                .unwrap_or_else(|| JsonError::from_sonic(error).shifted(self.text, self.base))),
            None => {
                self.done = true;
                return self.trailing().err().map(Err);
            }
        };
        if result.is_err() {
            self.done = true;
        }
        Some(result)
    }
}

impl<'a, T: Deserialize<'a>> std::iter::FusedIterator for ArrayItems<'a, T> {}

/// Byte range in `text` of the value `path` leads to. Checks the whole
/// document outside that value.
fn locate(text: &str, path: &[&str]) -> Result<(usize, usize), JsonError> {
    let (mut start, mut end) = (0, text.len());
    for (step, key) in path.iter().enumerate() {
        let root = step == 0;
        let open = first_byte(text, start, end);
        if open.map(|(_, byte)| byte) != Some(b'{') {
            return Err(not_well_formed_or(text, root, || {
                JsonError::stream_shape_at(
                    StreamShape::NotAnObject,
                    text,
                    open.map_or(start, |(at, _)| at),
                )
            }));
        }
        let object = slice(text, start, end)?;
        let mut last_end = open.map_or(start, |(at, _)| at + 1);
        let mut found = None;
        let mut repeated = None;
        for member in sonic_rs::to_object_iter(object) {
            let (name, value) = member.map_err(|error| {
                first_fault(text)
                    .unwrap_or_else(|| JsonError::from_sonic(error).shifted(text, start))
            })?;
            let (value_start, value_end) = span(text, value.as_raw_str())?;
            last_end = value_end;
            if name == *key {
                if found.is_some() {
                    repeated.get_or_insert(value_start);
                } else {
                    found = Some((value_start, value_end));
                }
            }
        }
        if root {
            document_end(text, last_end, b'}')?;
        }
        if let Some(at) = repeated {
            return Err(JsonError::stream_shape_at(
                StreamShape::RepeatedKey,
                text,
                at,
            ));
        }
        (start, end) = found.ok_or_else(|| {
            JsonError::stream_shape_at(
                StreamShape::MissingKey,
                text,
                open.map_or(start, |(at, _)| at),
            )
        })?;
    }
    Ok((start, end))
}

/// Check that only whitespace follows the root container closed by `close`
/// after byte `from`.
fn document_end(text: &str, from: usize, close: u8) -> Result<(), JsonError> {
    let bytes = text.as_bytes();
    let at = skip_space(bytes, from);
    if bytes.get(at) != Some(&close) {
        return Err(first_fault(text).unwrap_or_else(|| JsonError::syntax_at(text, at)));
    }
    let rest = skip_space(bytes, at + 1);
    if rest < bytes.len() {
        return Err(JsonError::syntax_at(text, rest));
    }
    Ok(())
}

/// The first fault in the whole document, if it is not well-formed.
fn first_fault(text: &str) -> Option<JsonError> {
    sonic_rs::from_str::<IgnoredAny>(text)
        .err()
        .map(JsonError::from_sonic)
}

/// For a value of the wrong kind: the document's first fault when the value
/// is the unchecked root and the document is broken, else `shape()`.
fn not_well_formed_or(text: &str, root: bool, shape: impl FnOnce() -> JsonError) -> JsonError {
    if root && let Err(broken) = sonic_rs::from_str::<IgnoredAny>(text) {
        return JsonError::from_sonic(broken);
    }
    shape()
}

/// The first non-whitespace byte in `text[start..end]`, with its offset.
fn first_byte(text: &str, start: usize, end: usize) -> Option<(usize, u8)> {
    let bytes = text.as_bytes();
    let at = skip_space(bytes, start);
    (at < end)
        .then(|| bytes.get(at).map(|byte| (at, *byte)))
        .flatten()
}

fn skip_space(bytes: &[u8], from: usize) -> usize {
    bytes
        .get(from..)
        .and_then(|rest| {
            rest.iter()
                .position(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
        })
        .map_or(bytes.len(), |skipped| from + skipped)
}

/// Byte range of `part` inside `text`. The parser hands out views of the
/// input it was given; a view that is not one is reported as broken input
/// rather than trusted.
fn span(text: &str, part: &str) -> Result<(usize, usize), JsonError> {
    let start = (part.as_ptr() as usize).checked_sub(text.as_ptr() as usize);
    match start {
        Some(start) if start.saturating_add(part.len()) <= text.len() => {
            Ok((start, start + part.len()))
        }
        _ => Err(JsonError::syntax_at(text, 0)),
    }
}

fn slice(text: &str, start: usize, end: usize) -> Result<&str, JsonError> {
    text.get(start..end)
        .ok_or_else(|| JsonError::syntax_at(text, start))
}
