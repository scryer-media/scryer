//! UTF-8 checks that never copy valid input.
//!
//! Replaces `String::from_utf8_lossy(..).to_string()` and
//! `String::from_utf8_lossy(&vec).into_owned()`, which copy even when the
//! bytes are already valid.
//!
//! - Need a `&str` view of a body: [`utf8`].
//! - Own the bytes and need a `String`: [`utf8_owned`] (strict) or
//!   [`utf8_owned_lossy`] (replacement characters, copies only when the
//!   input is invalid).
//! - Need a view that tolerates invalid bytes: [`utf8_lossy`].

use std::borrow::Cow;
use std::str::Utf8Error;
use std::string::FromUtf8Error;

/// View `bytes` as text. Never copies. The error gives the offset of the
/// first invalid byte (`valid_up_to`).
pub fn utf8(bytes: &[u8]) -> Result<&str, Utf8Error> {
    std::str::from_utf8(bytes)
}

/// Turn owned bytes into a `String`, reusing the allocation. Never copies.
/// On error the bytes are returned intact (`FromUtf8Error::into_bytes`).
pub fn utf8_owned(bytes: Vec<u8>) -> Result<String, FromUtf8Error> {
    String::from_utf8(bytes)
}

/// Turn owned bytes into a `String`, reusing the allocation when they are
/// valid UTF-8. Only invalid input is copied, with each invalid sequence
/// replaced by U+FFFD.
pub fn utf8_owned_lossy(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    }
}

/// View `bytes` as text, borrowed when valid; invalid sequences become
/// U+FFFD in an owned copy.
pub fn utf8_lossy(bytes: &[u8]) -> Cow<'_, str> {
    String::from_utf8_lossy(bytes)
}
