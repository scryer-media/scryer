//! The one place Scryer decodes and encodes JSON and XML, and checks text
//! for UTF-8.
//!
//! - [`json`]: `sonic-rs`, typed and single pass, borrowing from the input
//!   where the target type borrows. Size is checked before parsing and
//!   nesting depth is bounded during the same traversal.
//!   [`json::legacy`] tolerates invalid UTF-8 in skipped fields, and holds
//!   the `serde_json` path, for the two documented exceptions only.
//! - [`xml`]: `quick-xml` readers in the one configuration the project uses,
//!   with a bounded reader and helpers that return `Cow<str>` borrowed from
//!   the input when nothing needs unescaping.
//! - [`text`]: UTF-8 checks that never copy valid input.
//!
//! Errors are typed: [`json::JsonError`] and [`xml::XmlError`] carry a closed
//! kind enum plus the position the parser reported. Callers branch on the
//! kind, never on message text.
//!
//! # `sonic-rs` behaviour callers must know
//!
//! - `-0.0` decodes as `+0.0`. A caller that must keep the sign of a negative
//!   zero cannot use this codec for that field.
//! - Invalid UTF-8 anywhere in the input is rejected, including inside values
//!   the target type skips. `serde_json` only rejects it inside strings it
//!   decodes. Input that must tolerate invalid UTF-8 in skipped fields (legacy
//!   WASM plugin replies) goes through [`json::legacy`].
//! - SIMD: on x86-64 it uses SSE2 in every build and AVX2 only when the build
//!   enables the `avx2` target feature; it does not detect CPU features at
//!   run time. On aarch64 it uses NEON. Other targets, `wasm32-wasip2`
//!   included, use its portable fallback. This crate never changes build
//!   target features.
//! - The parser has its own nesting cap of 254 levels. The codec's depth
//!   bound (see [`json::Limits`]) is held at 253 or below so the codec, not
//!   the parser, reports nesting as `TooDeep`.

// The codec is the one place that calls the sonic-rs, serde_json and
// quick-xml entry points that clippy.toml bans everywhere else. It does not
// touch the filesystem, so this allow hides no disk call.
#![allow(clippy::disallowed_methods)]

pub mod base64;
pub mod json;
pub mod text;
pub mod xml;
